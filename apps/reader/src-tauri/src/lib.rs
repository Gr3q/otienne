use std::path::{Path, PathBuf};
use std::sync::Arc;

use calmcolumn_freshrss_adapter::FreshRssBackendAdapter;
use calmcolumn_freshrss_auth::FreshRssAuthProvider;
use calmcolumn_greader_adapter::GreaderBackendAdapter;
use calmcolumn_greader_auth::GreaderAuthProvider;
use calmcolumn_greader_runtime::GReaderRuntime;
use calmcolumn_local_adapter::LocalBackendAdapter;
use calmcolumn_local_auth::LocalAuthProvider;
use calmcolumn_reader_core::{
    AccountRef, AccountSelection, ActiveBackendContext, AppStorage, ArticlePage, AttemptId,
    AuthCoordinator, AuthError, AuthErrorCategory, AuthProvider, AuthSnapshot, AuthStep,
    BackendCoordinator, BackendError, BackendErrorCategory, BackendScope, Connection,
    ConnectionDraft, ConnectionId, CredentialValues, FeedBackend, FeedQuery, FeedView, OptionId,
    RedirectResult, RefreshOutcome, Session, SignOutOutcome, Source, SqliteAppStorage,
    UserPreferences,
};
use local_network::{
    local_network_get_status, local_network_open_settings, local_network_request_permission,
};
use tauri::{Emitter, Manager, RunEvent, State, WindowEvent};
use tauri_plugin_deep_link::DeepLinkExt;
use tauri_plugin_opener::OpenerExt;
use tokio::sync::{Mutex, MutexGuard as AsyncMutexGuard};

#[cfg(target_os = "android")]
mod android;
mod local_network;
mod redirect;
mod secret_store;

#[cfg(test)]
mod tests;

use redirect::{
    CallbackArrival, PendingRedirectInfo, PendingRedirectRecord, RedirectCallbacks,
    RedirectFailureInfo, cancelled_redirect_path, clear_cancelled_redirect, is_auth_callback,
    parse_handoff_url, pending_redirect_path, read_cancelled_redirect, read_pending_redirect,
    remove_pending_redirect, write_cancelled_redirect, write_pending_redirect,
};

const REDIRECT_FAILURE_EVENT: &str = "auth://redirect-failure";

type AuthState = Arc<Mutex<AuthCoordinator>>;
type BackendState = Arc<BackendCoordinator>;

#[derive(Clone)]
struct RedirectPaths {
    pending: PathBuf,
    cancelled: PathBuf,
}

impl RedirectPaths {
    fn for_data_directory(directory: &Path) -> Self {
        Self {
            pending: pending_redirect_path(directory),
            cancelled: cancelled_redirect_path(directory),
        }
    }
}

fn redirect_paths(app: &tauri::AppHandle) -> Result<(PathBuf, PathBuf), AuthError> {
    app.try_state::<RedirectPaths>()
        .map(|paths| (paths.pending.clone(), paths.cancelled.clone()))
        .ok_or_else(|| AuthError::new(AuthErrorCategory::Internal))
}

fn process_incoming_callback(
    callbacks: &RedirectCallbacks,
    paths: &RedirectPaths,
    raw: &str,
) -> CallbackArrival {
    if !is_auth_callback(raw) {
        return CallbackArrival::Ignored;
    }
    let pending = read_pending_redirect(&paths.pending)
        .ok()
        .flatten()
        .is_some();
    let cancelled = read_cancelled_redirect(&paths.cancelled)
        .ok()
        .flatten()
        .is_some();

    callbacks.receive_callback(raw, pending, cancelled)
}

fn startup_auth_callback(app: &tauri::AppHandle) -> Option<String> {
    let deep_link = app
        .deep_link()
        .get_current()
        .ok()
        .flatten()
        .and_then(|urls| {
            urls.into_iter()
                .find_map(|url| is_auth_callback(url.as_str()).then(|| url.to_string()))
        });

    deep_link.or_else(|| {
        std::env::args()
            .skip(1)
            .find(|argument| is_auth_callback(argument))
    })
}

fn register_deep_link_handler(
    app: &tauri::AppHandle,
    redirect_callbacks: &RedirectCallbacks,
    redirect_paths: &RedirectPaths,
    startup_callback: Option<String>,
) {
    if let Some(callback) = startup_callback {
        let _ = process_incoming_callback(redirect_callbacks, redirect_paths, &callback);
    }
    // `on_open_url` runs on the Android UI thread from `onNewIntent`. Never call
    // blocking mobile-plugin APIs there: hand the URLs to an async task that owns
    // callback processing and failure-event emits.
    let open_callbacks = redirect_callbacks.clone();
    let open_paths = redirect_paths.clone();
    let open_app = app.clone();
    let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel::<Vec<String>>();
    tauri::async_runtime::spawn(async move {
        while let Some(urls) = receiver.recv().await {
            for url in urls {
                if process_incoming_callback(&open_callbacks, &open_paths, &url)
                    == CallbackArrival::ExternalFailure
                {
                    let _ = open_app.emit(REDIRECT_FAILURE_EVENT, ());
                }
            }
        }
    });
    app.deep_link().on_open_url(move |event| {
        let urls = event
            .urls()
            .into_iter()
            .map(|url| url.to_string())
            .collect();
        let _ = sender.send(urls);
    });
}

async fn lock_auth(state: &AuthState) -> AsyncMutexGuard<'_, AuthCoordinator> {
    state.lock().await
}

#[tauri::command]
async fn auth_get_snapshot(state: State<'_, AuthState>) -> Result<AuthSnapshot, AuthError> {
    let mut coordinator = lock_auth(state.inner()).await;
    coordinator.retry_pending_secret_cleanups().await;
    Ok(coordinator.snapshot())
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
async fn auth_describe_connection(
    state: State<'_, AuthState>,
    service_id: String,
    server_address: Option<String>,
) -> Result<Connection, AuthError> {
    lock_auth(state.inner())
        .await
        .describe_connection(ConnectionDraft {
            service_id,
            server_address,
        })
        .await
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
async fn auth_begin(
    app: tauri::AppHandle,
    state: State<'_, AuthState>,
    callbacks: State<'_, RedirectCallbacks>,
    connection_id: String,
    option_id: String,
) -> Result<AuthStep, AuthError> {
    let (path, cancelled_path) = redirect_paths(&app)?;
    let previous = read_pending_redirect(&path)?;
    callbacks.reset();
    let mut coordinator = lock_auth(state.inner()).await;
    if let Some(record) = &previous {
        coordinator
            .discard_pending_redirect(&AttemptId(record.attempt_id.clone()), &record.connection)
            .await?;
    }
    let step = match coordinator
        .begin_auth(
            &ConnectionId(connection_id.clone()),
            &OptionId(option_id.clone()),
        )
        .await
    {
        Ok(step) => step,
        Err(error) => {
            if let Some(record) = &previous {
                let _ = remove_pending_redirect(&path, Some(&record.attempt_id));
            }
            return Err(error);
        }
    };
    if let AuthStep::RedirectRequired { attempt_id, .. } = &step
        && let Some(connection) = coordinator.connection(&ConnectionId(connection_id))
    {
        callbacks.begin_attempt(&attempt_id.0);
        if let Err(error) = write_pending_redirect(
            &path,
            &PendingRedirectRecord {
                attempt_id: attempt_id.0.clone(),
                connection,
                option_id,
            },
        ) {
            callbacks.reset();
            return Err(error);
        }
        if let Err(error) = clear_cancelled_redirect(&cancelled_path) {
            let _ = remove_pending_redirect(&path, Some(&attempt_id.0));
            callbacks.reset();
            return Err(error);
        }
    } else if let Some(record) = &previous {
        let _ = remove_pending_redirect(&path, Some(&record.attempt_id));
    }
    Ok(step)
}

#[tauri::command]
async fn auth_pending_redirect(
    app: tauri::AppHandle,
    state: State<'_, AuthState>,
    callbacks: State<'_, RedirectCallbacks>,
) -> Result<Option<PendingRedirectInfo>, AuthError> {
    let (path, cancelled_path) = redirect_paths(&app)?;
    let Some(record) = read_pending_redirect(&path)? else {
        let leftover_callback = callbacks.take_callback().is_some();
        let cancelled = read_cancelled_redirect(&cancelled_path)?.is_some();
        if cancelled {
            callbacks.clear_external_failure();
        } else if leftover_callback {
            callbacks.record_external_failure(RedirectFailureInfo::missing_attempt());
        }
        return Ok(None);
    };
    let step = lock_auth(state.inner())
        .await
        .restore_redirect_attempt(&AttemptId(record.attempt_id.clone()), &record.connection)
        .await?;
    if let Some(AuthStep::RedirectRequired { handoff, .. }) = step {
        callbacks.begin_attempt(&record.attempt_id);
        let callback_url = callbacks.take_callback();
        Ok(Some(PendingRedirectInfo {
            attempt_id: record.attempt_id,
            connection: record.connection,
            option_id: record.option_id,
            handoff_url: handoff.url,
            callback_url,
        }))
    } else {
        let _ = remove_pending_redirect(&path, Some(&record.attempt_id));
        let _ = callbacks.take_callback();
        callbacks.record_external_failure(RedirectFailureInfo::pending_attempt(&record));
        Ok(None)
    }
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
async fn auth_submit_credentials(
    state: State<'_, AuthState>,
    attempt_id: String,
    values: CredentialValues,
) -> Result<AuthStep, AuthError> {
    lock_auth(state.inner())
        .await
        .submit_credentials(&AttemptId(attempt_id), &values)
        .await
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
async fn auth_submit_redirect_result(
    app: tauri::AppHandle,
    state: State<'_, AuthState>,
    callbacks: State<'_, RedirectCallbacks>,
    attempt_id: String,
    mut result: RedirectResult,
) -> Result<AuthStep, AuthError> {
    let attempt = AttemptId(attempt_id);
    let (path, _) = redirect_paths(&app)?;
    let callbacks = callbacks.inner().clone();
    let generation = callbacks.current_generation();
    let Some(deadline) = callbacks.ensure_deadline(generation, &attempt.0) else {
        return Ok(AuthStep::Cancelled {
            attempt_id: attempt,
        });
    };
    loop {
        let step = lock_auth(state.inner())
            .await
            .submit_redirect_result(&attempt, result)
            .await;
        match step {
            Ok(AuthStep::RedirectRequired {
                attempt_id: pending,
                ..
            }) if pending == attempt => {
                let next = callbacks
                    .wait_for_callback(generation, &attempt.0, deadline)
                    .await;
                if matches!(next, RedirectResult::Cancelled) {
                    let _ = remove_pending_redirect(&path, Some(&attempt.0));
                    callbacks.finish_attempt(generation, &attempt.0);
                    return Ok(AuthStep::Cancelled {
                        attempt_id: attempt,
                    });
                }
                result = next;
            }
            other => {
                let _ = remove_pending_redirect(&path, Some(&attempt.0));
                callbacks.finish_attempt(generation, &attempt.0);
                return other;
            }
        }
    }
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
async fn auth_cancel(
    app: tauri::AppHandle,
    state: State<'_, AuthState>,
    callbacks: State<'_, RedirectCallbacks>,
    attempt_id: String,
    user_cancelled: bool,
) -> Result<AuthStep, AuthError> {
    let (path, cancelled_path) = redirect_paths(&app)?;
    let marker_result = if user_cancelled {
        write_cancelled_redirect(&cancelled_path, &attempt_id)
    } else {
        Ok(())
    };
    let pending = read_pending_redirect(&path)?;
    callbacks.cancel_attempt(&attempt_id);
    if user_cancelled {
        callbacks.clear_external_failure();
    }
    let matching = pending.filter(|record| record.attempt_id == attempt_id);
    let step = {
        let mut coordinator = lock_auth(state.inner()).await;
        if let Some(record) = matching {
            coordinator
                .discard_pending_redirect(&AttemptId(attempt_id.clone()), &record.connection)
                .await?;
            AuthStep::Cancelled {
                attempt_id: AttemptId(attempt_id.clone()),
            }
        } else {
            coordinator
                .cancel_auth(&AttemptId(attempt_id.clone()))
                .await?
        }
    };
    let _ = remove_pending_redirect(&path, Some(&attempt_id));
    marker_result?;
    Ok(step)
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
fn auth_take_redirect_failure(
    app: tauri::AppHandle,
    callbacks: State<'_, RedirectCallbacks>,
) -> Result<Option<RedirectFailureInfo>, AuthError> {
    let (_, cancelled_path) = redirect_paths(&app)?;
    if read_cancelled_redirect(&cancelled_path)?.is_some() {
        callbacks.clear_external_failure();
        return Ok(None);
    }
    Ok(callbacks.take_external_failure())
}

#[tauri::command]
async fn auth_redirect_handoff(
    app: tauri::AppHandle,
    callbacks: State<'_, RedirectCallbacks>,
    attempt_id: String,
    url: String,
) -> Result<RedirectResult, AuthError> {
    let Ok(parsed) = parse_handoff_url(&url) else {
        return Ok(RedirectResult::Failed {
            category: AuthErrorCategory::Unsupported,
        });
    };
    let callbacks = callbacks.inner().clone();
    let generation = callbacks.current_generation();
    let Some(deadline) = callbacks.ensure_deadline(generation, &attempt_id) else {
        return Ok(RedirectResult::Cancelled);
    };
    if app
        .opener()
        .open_url(parsed.as_str(), None::<&str>)
        .is_err()
    {
        return Ok(RedirectResult::Failed {
            category: AuthErrorCategory::Unreachable,
        });
    }
    Ok(callbacks
        .wait_for_callback(generation, &attempt_id, deadline)
        .await)
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
fn auth_open_redirect(
    app: tauri::AppHandle,
    callbacks: State<'_, RedirectCallbacks>,
    attempt_id: String,
    url: String,
) -> Result<(), AuthError> {
    let parsed = parse_handoff_url(&url)?;
    if !callbacks.is_current_attempt(&attempt_id) {
        return Err(AuthError::new(AuthErrorCategory::AuthOptionsChanged));
    }
    app.opener()
        .open_url(parsed.as_str(), None::<&str>)
        .map_err(|_| AuthError::new(AuthErrorCategory::Unreachable))
}

#[tauri::command]
async fn auth_wait_redirect(
    callbacks: State<'_, RedirectCallbacks>,
    attempt_id: String,
) -> Result<RedirectResult, AuthError> {
    let callbacks = callbacks.inner().clone();
    let generation = callbacks.current_generation();
    let Some(deadline) = callbacks.ensure_deadline(generation, &attempt_id) else {
        return Ok(RedirectResult::Cancelled);
    };
    Ok(callbacks
        .wait_for_callback(generation, &attempt_id, deadline)
        .await)
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
async fn auth_select_account(
    state: State<'_, AuthState>,
    account: AccountRef,
) -> Result<AccountSelection, AuthError> {
    lock_auth(state.inner())
        .await
        .select_account(&account)
        .await
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
async fn auth_validate_session(
    state: State<'_, AuthState>,
    session: Session,
) -> Result<Session, AuthError> {
    lock_auth(state.inner())
        .await
        .validate_session(&session)
        .await
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
async fn auth_sign_out(
    state: State<'_, AuthState>,
    session: Session,
) -> Result<SignOutOutcome, AuthError> {
    lock_auth(state.inner()).await.sign_out(&session).await
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
async fn auth_forget_account(
    state: State<'_, AuthState>,
    account: AccountRef,
) -> Result<SignOutOutcome, AuthError> {
    lock_auth(state.inner())
        .await
        .forget_account(&account)
        .await
}

fn map_auth_error(error: &AuthError) -> BackendError {
    let category = match error.category {
        AuthErrorCategory::Unreachable => BackendErrorCategory::Unreachable,
        AuthErrorCategory::NetworkFailure => BackendErrorCategory::NetworkFailure,
        AuthErrorCategory::AccountUnavailable | AuthErrorCategory::MissingServiceExtension => {
            BackendErrorCategory::Unavailable
        }
        AuthErrorCategory::SessionExpired | AuthErrorCategory::InvalidCredentials => {
            BackendErrorCategory::SessionExpired
        }
        AuthErrorCategory::Unauthorized | AuthErrorCategory::MissingAuthExtension => {
            BackendErrorCategory::Unauthorized
        }
        AuthErrorCategory::Unsupported | AuthErrorCategory::AuthOptionsChanged => {
            BackendErrorCategory::Unsupported
        }
        AuthErrorCategory::Cancelled | AuthErrorCategory::Denied => BackendErrorCategory::Cancelled,
        AuthErrorCategory::MfaTimeout | AuthErrorCategory::Internal => {
            BackendErrorCategory::Internal
        }
    };
    BackendError::new(category)
}

fn require_active_session(coordinator: &AuthCoordinator) -> Result<(), BackendError> {
    if coordinator.snapshot().active_session.is_none() {
        return Err(BackendError::new(BackendErrorCategory::SessionExpired));
    }
    Ok(())
}

async fn active_backend_context(state: &AuthState) -> Result<ActiveBackendContext, BackendError> {
    let coordinator = lock_auth(state).await;
    require_active_session(&coordinator)?;
    coordinator
        .active_backend_context()
        .map_err(|error| map_auth_error(&error))
}

async fn validated_backend_context(
    state: &AuthState,
) -> Result<ActiveBackendContext, BackendError> {
    let mut coordinator = lock_auth(state).await;
    require_active_session(&coordinator)?;
    let context = coordinator
        .active_backend_context()
        .map_err(|error| map_auth_error(&error))?;
    let session = coordinator
        .validate_session(&context.session)
        .await
        .map_err(|error| map_auth_error(&error))?;
    Ok(ActiveBackendContext { session, ..context })
}

#[tauri::command]
async fn feed_list_sources(
    state: State<'_, AuthState>,
    backends: State<'_, BackendState>,
) -> Result<Vec<Source>, BackendError> {
    let context = active_backend_context(state.inner()).await?;
    backends
        .list_sources(
            &context.backend_kind,
            &BackendScope {
                account: context.account,
                session: context.session,
            },
        )
        .await
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
async fn feed_list(
    state: State<'_, AuthState>,
    backends: State<'_, BackendState>,
    show_read: bool,
    cursor: Option<String>,
    limit: Option<u32>,
) -> Result<ArticlePage, BackendError> {
    let context = active_backend_context(state.inner()).await?;
    backends
        .list_feed(
            &context.backend_kind,
            &BackendScope {
                account: context.account,
                session: context.session,
            },
            &FeedQuery {
                view: FeedView::Feed,
                source_id: None,
                show_read,
                cursor,
                limit,
            },
        )
        .await
}

#[tauri::command]
async fn feed_ensure_initial_snapshot(
    state: State<'_, AuthState>,
    backends: State<'_, BackendState>,
) -> Result<RefreshOutcome, BackendError> {
    let context = validated_backend_context(state.inner()).await?;
    backends
        .ensure_initial_snapshot(
            &context.backend_kind,
            &BackendScope {
                account: context.account,
                session: context.session,
            },
        )
        .await
}

#[tauri::command]
async fn feed_refresh(
    state: State<'_, AuthState>,
    backends: State<'_, BackendState>,
) -> Result<RefreshOutcome, BackendError> {
    let context = validated_backend_context(state.inner()).await?;
    backends
        .refresh(
            &context.backend_kind,
            &BackendScope {
                account: context.account,
                session: context.session,
            },
        )
        .await
}

fn build_state(data_directory: PathBuf) -> Result<(AuthState, BackendState), std::io::Error> {
    let local_auth = LocalAuthProvider::new(data_directory.join("local").join("auth.db"));
    let storage: Arc<dyn AppStorage> = Arc::new(SqliteAppStorage::new(data_directory));
    let runtime = GReaderRuntime::new().map_err(std::io::Error::other)?;
    let secrets = secret_store::open();
    let provider = GreaderAuthProvider::new(runtime.clone(), Arc::clone(&secrets));
    let fresh_rss =
        FreshRssAuthProvider::new(secrets, Arc::clone(&storage)).map_err(std::io::Error::other)?;
    let fresh_rss_sessions = fresh_rss.session_access();
    let providers: Vec<Box<dyn AuthProvider>> = vec![
        Box::new(provider),
        Box::new(fresh_rss),
        Box::new(local_auth),
    ];
    let local_adapter = Arc::new(
        LocalBackendAdapter::new(Arc::clone(&storage), cfg!(debug_assertions))
            .map_err(std::io::Error::other)?,
    );
    let greader_adapter = Arc::new(GreaderBackendAdapter::new(runtime, Arc::clone(&storage)));
    let fresh_rss_adapter = Arc::new(
        FreshRssBackendAdapter::new(fresh_rss_sessions, Arc::clone(&storage))
            .map_err(std::io::Error::other)?,
    );
    let adapters: Vec<Arc<dyn FeedBackend>> =
        vec![local_adapter, greader_adapter, fresh_rss_adapter];
    let backends = Arc::new(BackendCoordinator::new(adapters).map_err(std::io::Error::other)?);
    let mut coordinator =
        AuthCoordinator::new(providers, storage).map_err(std::io::Error::other)?;
    tauri::async_runtime::block_on(coordinator.restore_active_account());
    Ok((Arc::new(Mutex::new(coordinator)), backends))
}

#[tauri::command]
async fn preferences_get(state: State<'_, AuthState>) -> Result<UserPreferences, AuthError> {
    lock_auth(state.inner()).await.load_preferences()
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
async fn preferences_set_preference(
    state: State<'_, AuthState>,
    key: String,
    value: serde_json::Value,
) -> Result<(), AuthError> {
    lock_auth(state.inner()).await.set_preference(&key, &value)
}

/// # Panics
///
/// Panics when Tauri cannot initialize or run the application.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let redirect_callbacks = RedirectCallbacks::new();
    #[cfg(desktop)]
    let builder =
        tauri::Builder::default().plugin(tauri_plugin_single_instance::init(|_, _, _| {}));
    #[cfg(not(desktop))]
    let builder = tauri::Builder::default();
    let app = builder
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(local_network::plugin())
        .manage(redirect_callbacks.clone())
        .setup(move |app| {
            let data_directory = app.path().app_data_dir().map_err(std::io::Error::other)?;
            let redirect_paths = RedirectPaths::for_data_directory(&data_directory);
            app.manage(redirect_paths.clone());
            let app_handle = app.handle().clone();
            register_deep_link_handler(
                &app_handle,
                &redirect_callbacks,
                &redirect_paths,
                startup_auth_callback(&app_handle),
            );
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            if let Err(error) = app.deep_link().register_all() {
                eprintln!("Could not register deep link scheme: {error}");
            }
            let (auth_state, backends) = build_state(data_directory)?;
            app.manage(auth_state);
            app.manage(backends);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            auth_get_snapshot,
            auth_describe_connection,
            auth_begin,
            auth_pending_redirect,
            auth_take_redirect_failure,
            auth_submit_credentials,
            auth_submit_redirect_result,
            auth_cancel,
            auth_redirect_handoff,
            auth_open_redirect,
            auth_wait_redirect,
            auth_select_account,
            auth_validate_session,
            auth_sign_out,
            auth_forget_account,
            local_network_get_status,
            local_network_open_settings,
            local_network_request_permission,
            preferences_get,
            preferences_set_preference,
            feed_list_sources,
            feed_list,
            feed_ensure_initial_snapshot,
            feed_refresh,
        ])
        .build(tauri::generate_context!())
        .expect("error while building CalmColumn");
    app.run(|app_handle, event| {
        let retry_cleanup = matches!(
            event,
            RunEvent::Resumed
                | RunEvent::WindowEvent {
                    event: WindowEvent::Focused(true),
                    ..
                }
        );
        if retry_cleanup {
            let state = app_handle.state::<AuthState>().inner().clone();
            tauri::async_runtime::spawn(async move {
                let mut coordinator = state.lock().await;
                coordinator.retry_pending_secret_cleanups().await;
            });
        }
    });
}
