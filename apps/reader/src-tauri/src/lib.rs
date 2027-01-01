use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::Mutex as StdMutex;
use std::time::Duration;

use otium_freshrss_adapter::FreshRssBackendAdapter;
use otium_freshrss_auth::FreshRssAuthProvider;
use otium_greader_adapter::GreaderBackendAdapter;
use otium_greader_auth::GreaderAuthProvider;
use otium_greader_runtime::GReaderRuntime;
use otium_local_adapter::LocalBackendAdapter;
use otium_local_auth::LocalAuthProvider;
use otium_reader_core::{
    AccountRef, AccountSelection, AppStorage, ArticlePage, AttemptId, AuthCoordinator, AuthError,
    AuthErrorCategory, AuthProvider, AuthSnapshot, AuthStep, BackendCoordinator, BackendError,
    BackendErrorCategory, BackendScope, Connection, ConnectionDraft, ConnectionId,
    CredentialValues, FeedBackend, FeedQuery, FeedView, OptionId, RedirectResult, RefreshOutcome,
    Session, SignOutOutcome, Source, SqliteAppStorage, UserPreferences,
};
use serde::{Deserialize, Serialize};
use tauri::{Manager, RunEvent, State, WindowEvent};
use tauri_plugin_deep_link::DeepLinkExt;
use tauri_plugin_opener::OpenerExt;
use tokio::sync::broadcast;
use tokio::sync::{Mutex, MutexGuard as AsyncMutexGuard};

#[cfg(target_os = "android")]
mod android;
mod secret_store;

type AuthState = Arc<Mutex<AuthCoordinator>>;
type BackendState = Arc<BackendCoordinator>;

#[derive(Clone)]
struct RedirectCallbacks {
    sender: broadcast::Sender<String>,
    startup_callback: Arc<StdMutex<Option<String>>>,
    deadline: Arc<StdMutex<Option<tokio::time::Instant>>>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct PendingRedirectRecord {
    attempt_id: String,
    connection: Connection,
    option_id: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PendingRedirectInfo {
    attempt_id: String,
    connection: Connection,
    option_id: String,
    callback_url: String,
}

fn pending_redirect_path(app: &tauri::AppHandle) -> Result<PathBuf, AuthError> {
    app.path()
        .app_data_dir()
        .map(|directory| directory.join("pending-redirect.json"))
        .map_err(|_| AuthError::new(AuthErrorCategory::Internal))
}

fn write_pending_redirect(
    app: &tauri::AppHandle,
    record: &PendingRedirectRecord,
) -> Result<(), AuthError> {
    let path = pending_redirect_path(app)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| AuthError::new(AuthErrorCategory::Internal))?;
    }
    let bytes =
        serde_json::to_vec(record).map_err(|_| AuthError::new(AuthErrorCategory::Internal))?;
    fs::write(path, bytes).map_err(|_| AuthError::new(AuthErrorCategory::Internal))
}

fn read_pending_redirect(
    app: &tauri::AppHandle,
) -> Result<Option<PendingRedirectRecord>, AuthError> {
    let path = pending_redirect_path(app)?;
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(AuthError::new(AuthErrorCategory::Internal)),
    };
    if let Ok(record) = serde_json::from_slice(&bytes) {
        Ok(Some(record))
    } else {
        let _ = fs::remove_file(path);
        Ok(None)
    }
}

fn remove_pending_redirect(
    app: &tauri::AppHandle,
    attempt_id: Option<&str>,
) -> Result<(), AuthError> {
    let path = pending_redirect_path(app)?;
    if let Some(attempt_id) = attempt_id
        && let Some(record) = read_pending_redirect(app)?
        && record.attempt_id != attempt_id
    {
        return Ok(());
    }
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(AuthError::new(AuthErrorCategory::Internal)),
    }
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
    connection_id: String,
    option_id: String,
) -> Result<AuthStep, AuthError> {
    let mut coordinator = lock_auth(state.inner()).await;
    let step = coordinator
        .begin_auth(
            &ConnectionId(connection_id.clone()),
            &OptionId(option_id.clone()),
        )
        .await?;
    if let AuthStep::RedirectRequired { attempt_id, .. } = &step
        && let Some(connection) = coordinator.connection(&ConnectionId(connection_id))
    {
        write_pending_redirect(
            &app,
            &PendingRedirectRecord {
                attempt_id: attempt_id.0.clone(),
                connection,
                option_id,
            },
        )?;
    }
    Ok(step)
}

#[tauri::command]
async fn auth_pending_redirect(
    app: tauri::AppHandle,
    state: State<'_, AuthState>,
    callbacks: State<'_, RedirectCallbacks>,
) -> Result<Option<PendingRedirectInfo>, AuthError> {
    let callback = callbacks
        .startup_callback
        .lock()
        .ok()
        .and_then(|guard| guard.clone());
    let Some(callback) = callback else {
        return Ok(None);
    };
    let Some(record) = read_pending_redirect(&app)? else {
        if let Ok(mut guard) = callbacks.startup_callback.lock() {
            *guard = None;
        }
        return Ok(None);
    };
    let step = lock_auth(state.inner())
        .await
        .restore_redirect_attempt(&AttemptId(record.attempt_id.clone()), &record.connection)
        .await?;
    if let Ok(mut guard) = callbacks.startup_callback.lock() {
        *guard = None;
    }
    if matches!(step, Some(AuthStep::RedirectRequired { .. })) {
        Ok(Some(PendingRedirectInfo {
            attempt_id: record.attempt_id,
            connection: record.connection,
            option_id: record.option_id,
            callback_url: callback,
        }))
    } else {
        let _ = remove_pending_redirect(&app, Some(&record.attempt_id));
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
    let attempt_id = AttemptId(attempt_id);
    let deadline = callbacks
        .deadline
        .lock()
        .ok()
        .and_then(|slot| *slot)
        .unwrap_or_else(|| tokio::time::Instant::now() + Duration::from_mins(5));
    loop {
        let step = lock_auth(state.inner())
            .await
            .submit_redirect_result(&attempt_id, result)
            .await;
        match step {
            Ok(AuthStep::RedirectRequired {
                attempt_id: pending,
                ..
            }) if pending == attempt_id => {
                result = wait_for_auth_callback(callbacks.inner(), deadline).await;
            }
            other => {
                let _ = remove_pending_redirect(&app, Some(&attempt_id.0));
                if let Ok(mut slot) = callbacks.deadline.lock() {
                    *slot = None;
                }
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
    attempt_id: String,
) -> Result<AuthStep, AuthError> {
    let step = lock_auth(state.inner())
        .await
        .cancel_auth(&AttemptId(attempt_id.clone()))
        .await;
    let _ = remove_pending_redirect(&app, Some(&attempt_id));
    step
}

#[tauri::command]
async fn auth_redirect_handoff(app: tauri::AppHandle, url: String) -> RedirectResult {
    let Ok(parsed) = tauri::Url::parse(&url) else {
        return RedirectResult::Failed {
            category: AuthErrorCategory::Unsupported,
        };
    };
    if !matches!(parsed.scheme(), "http" | "https") {
        return RedirectResult::Failed {
            category: AuthErrorCategory::Unsupported,
        };
    }
    let callbacks = app.state::<RedirectCallbacks>().inner().clone();
    let deadline = tokio::time::Instant::now() + Duration::from_mins(5);
    if let Ok(mut slot) = callbacks.deadline.lock() {
        *slot = Some(deadline);
    }
    if app
        .opener()
        .open_url(parsed.as_str(), None::<&str>)
        .is_err()
    {
        return RedirectResult::Failed {
            category: AuthErrorCategory::Unreachable,
        };
    }
    wait_for_auth_callback(&callbacks, deadline).await
}

async fn wait_for_auth_callback(
    callbacks: &RedirectCallbacks,
    deadline: tokio::time::Instant,
) -> RedirectResult {
    let mut receiver = callbacks.sender.subscribe();
    loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            return RedirectResult::Failed {
                category: AuthErrorCategory::MfaTimeout,
            };
        }
        match tokio::time::timeout(remaining, receiver.recv()).await {
            Ok(Ok(url)) => {
                if is_auth_callback(&url) {
                    return RedirectResult::Callback { url };
                }
            }
            Ok(Err(broadcast::error::RecvError::Lagged(_))) => {}
            Ok(Err(broadcast::error::RecvError::Closed)) => {
                return RedirectResult::Failed {
                    category: AuthErrorCategory::Internal,
                };
            }
            Err(_) => {
                return RedirectResult::Failed {
                    category: AuthErrorCategory::MfaTimeout,
                };
            }
        }
    }
}

fn is_auth_callback(raw: &str) -> bool {
    tauri::Url::parse(raw).is_ok_and(|url| {
        url.scheme() == "dev.otium.reader"
            && url.host_str() == Some("auth")
            && url.path() == "/callback"
    })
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

async fn active_backend_context(
    state: &AuthState,
) -> Result<otium_reader_core::ActiveBackendContext, BackendError> {
    let coordinator = lock_auth(state).await;
    require_active_session(&coordinator)?;
    coordinator
        .active_backend_context()
        .map_err(|error| map_auth_error(&error))
}

async fn validated_backend_context(
    state: &AuthState,
) -> Result<otium_reader_core::ActiveBackendContext, BackendError> {
    let mut coordinator = lock_auth(state).await;
    require_active_session(&coordinator)?;
    let context = coordinator
        .active_backend_context()
        .map_err(|error| map_auth_error(&error))?;
    let session = coordinator
        .validate_session(&context.session)
        .await
        .map_err(|error| map_auth_error(&error))?;
    Ok(otium_reader_core::ActiveBackendContext { session, ..context })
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

/// # Panics
///
/// Panics when Tauri cannot initialize or run the application.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let (redirect_sender, _) = broadcast::channel(16);
    let redirect_callbacks = RedirectCallbacks {
        sender: redirect_sender,
        startup_callback: Arc::new(StdMutex::new(None)),
        deadline: Arc::new(StdMutex::new(None)),
    };
    #[cfg(desktop)]
    let builder =
        tauri::Builder::default().plugin(tauri_plugin_single_instance::init(|_, _, _| {}));
    #[cfg(not(desktop))]
    let builder = tauri::Builder::default();
    let app = builder
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_opener::init())
        .manage(redirect_callbacks.clone())
        .setup(move |app| {
            let startup_callback = app
                .deep_link()
                .get_current()
                .ok()
                .flatten()
                .and_then(|urls| {
                    urls.into_iter()
                        .find_map(|url| is_auth_callback(url.as_str()).then(|| url.to_string()))
                })
                .or_else(|| {
                    std::env::args()
                        .skip(1)
                        .find(|argument| is_auth_callback(argument))
                });
            if let Ok(mut slot) = redirect_callbacks.startup_callback.lock() {
                *slot = startup_callback;
            }
            let sender = redirect_callbacks.sender;
            app.deep_link().on_open_url(move |event| {
                for url in event.urls() {
                    let _ = sender.send(url.to_string());
                }
            });
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            if let Err(error) = app.deep_link().register_all() {
                eprintln!("Could not register deep link scheme: {error}");
            }
            let data_directory = app.path().app_data_dir().map_err(std::io::Error::other)?;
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
            auth_submit_credentials,
            auth_submit_redirect_result,
            auth_cancel,
            auth_redirect_handoff,
            auth_select_account,
            auth_validate_session,
            auth_sign_out,
            auth_forget_account,
            preferences_get,
            preferences_set_preference,
            feed_list_sources,
            feed_list,
            feed_ensure_initial_snapshot,
            feed_refresh,
        ])
        .build(tauri::generate_context!())
        .expect("error while building Otium");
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn validated_backend_context_maps_missing_session_to_session_expired() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let root = std::env::temp_dir().join(format!("otium-reader-context-test-{unique}"));
        let storage: Arc<dyn AppStorage> = Arc::new(SqliteAppStorage::new(root.clone()));
        let provider: Box<dyn AuthProvider> =
            Box::new(LocalAuthProvider::new(root.join("local-auth.db")));
        let coordinator = AuthCoordinator::new(vec![provider], storage).expect("coordinator");
        let state: AuthState = Arc::new(Mutex::new(coordinator));

        let error = tauri::async_runtime::block_on(validated_backend_context(&state))
            .expect_err("missing session");

        assert_eq!(error.category, BackendErrorCategory::SessionExpired);
        let _ = fs::remove_dir_all(root);
    }
}
