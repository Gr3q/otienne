use std::sync::Arc;
use std::time::Duration;

use otium_freshrss_auth::FreshRssAuthProvider;
use otium_greader_auth::GreaderAuthProvider;
use otium_greader_runtime::GReaderRuntime;
use otium_local_auth::LocalAuthProvider;
use otium_reader_core::{
    AccountRef, AccountSelection, AppStorage, AttemptId, AuthCoordinator, AuthError,
    AuthErrorCategory, AuthProvider, AuthSnapshot, AuthStep, Connection, ConnectionDraft,
    ConnectionId, CredentialValues, OptionId, RedirectResult, Session, SignOutOutcome,
    SqliteAppStorage, UserPreferences,
};
use tauri::{Manager, RunEvent, State, WindowEvent};
use tauri_plugin_deep_link::DeepLinkExt;
use tauri_plugin_opener::OpenerExt;
use tokio::sync::broadcast;
use tokio::sync::{Mutex, MutexGuard as AsyncMutexGuard};

#[cfg(target_os = "android")]
mod android;
mod secret_store;

type AuthState = Arc<Mutex<AuthCoordinator>>;

#[derive(Clone)]
struct RedirectCallbacks {
    sender: broadcast::Sender<String>,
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
    state: State<'_, AuthState>,
    connection_id: String,
    option_id: String,
) -> Result<AuthStep, AuthError> {
    lock_auth(state.inner())
        .await
        .begin_auth(&ConnectionId(connection_id), &OptionId(option_id))
        .await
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
    state: State<'_, AuthState>,
    attempt_id: String,
    result: RedirectResult,
) -> Result<AuthStep, AuthError> {
    lock_auth(state.inner())
        .await
        .submit_redirect_result(&AttemptId(attempt_id), result)
        .await
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
async fn auth_cancel(
    state: State<'_, AuthState>,
    attempt_id: String,
) -> Result<AuthStep, AuthError> {
    lock_auth(state.inner())
        .await
        .cancel_auth(&AttemptId(attempt_id))
        .await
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
    let mut receiver = callbacks.sender.subscribe();
    if app
        .opener()
        .open_url(parsed.as_str(), None::<&str>)
        .is_err()
    {
        return RedirectResult::Failed {
            category: AuthErrorCategory::Unreachable,
        };
    }
    let deadline = tokio::time::Instant::now() + Duration::from_mins(5);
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
        url.scheme() == "otium" && url.host_str() == Some("auth") && url.path() == "/callback"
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
    let (redirect_sender, _) = broadcast::channel(16);
    let redirect_callbacks = RedirectCallbacks {
        sender: redirect_sender,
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
            let local_auth = LocalAuthProvider::new(data_directory.join("local").join("auth.db"));
            let storage: Arc<dyn AppStorage> = Arc::new(SqliteAppStorage::new(data_directory));
            let runtime = GReaderRuntime::new().map_err(std::io::Error::other)?;
            let secrets = secret_store::open();
            let provider = GreaderAuthProvider::new(runtime, Arc::clone(&secrets));
            let fresh_rss = FreshRssAuthProvider::new(secrets).map_err(std::io::Error::other)?;
            let providers: Vec<Box<dyn AuthProvider>> = vec![
                Box::new(provider),
                Box::new(fresh_rss),
                Box::new(local_auth),
            ];
            let mut coordinator =
                AuthCoordinator::new(providers, storage).map_err(std::io::Error::other)?;
            tauri::async_runtime::block_on(coordinator.restore_active_account());
            app.manage(Arc::new(Mutex::new(coordinator)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            auth_get_snapshot,
            auth_describe_connection,
            auth_begin,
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
