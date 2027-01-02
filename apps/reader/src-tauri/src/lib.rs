use std::sync::Arc;

use calmcolumn_greader_auth::GreaderAuthProvider;
use calmcolumn_greader_runtime::GReaderRuntime;
use calmcolumn_local_auth::LocalAuthProvider;
use calmcolumn_reader_core::{
    AccountRef, AccountSelection, AppStorage, AttemptId, AuthCoordinator, AuthError, AuthProvider,
    AuthSnapshot, AuthStep, Connection, ConnectionDraft, ConnectionId, CredentialValues, OptionId,
    RedirectResult, Session, SignOutOutcome, SqliteAppStorage, UserPreferences,
};
use tauri::{Manager, RunEvent, State, WindowEvent};
use tokio::sync::{Mutex, MutexGuard as AsyncMutexGuard};

#[cfg(target_os = "android")]
mod android;
mod secret_store;

type AuthState = Arc<Mutex<AuthCoordinator>>;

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
    let app = tauri::Builder::default()
        .setup(|app| {
            let data_directory = app.path().app_data_dir().map_err(std::io::Error::other)?;
            let local_auth = LocalAuthProvider::new(data_directory.join("local").join("auth.db"));
            let storage: Arc<dyn AppStorage> = Arc::new(SqliteAppStorage::new(data_directory));
            let runtime = GReaderRuntime::new().map_err(std::io::Error::other)?;
            let secrets = secret_store::open();
            let provider = GreaderAuthProvider::new(runtime, secrets);
            let providers: Vec<Box<dyn AuthProvider>> =
                vec![Box::new(provider), Box::new(local_auth)];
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
            auth_select_account,
            auth_validate_session,
            auth_sign_out,
            auth_forget_account,
            preferences_get,
            preferences_set_preference,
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
