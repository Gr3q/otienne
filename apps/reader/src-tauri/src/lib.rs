use otienne_greader_auth::GreaderAuthProvider;
use otienne_greader_runtime::GReaderRuntime;
use otienne_reader_core::{
    AccountRef, AccountSelection, AttemptId, AuthCoordinator, AuthError, AuthSnapshot, AuthStep,
    Connection, ConnectionDraft, ConnectionId, CredentialValues, OptionId, RedirectResult, Session,
    SignOutOutcome,
};
use tauri::{Manager, State};
use tokio::sync::{Mutex, MutexGuard as AsyncMutexGuard};

#[cfg(target_os = "android")]
mod android;

type AuthState = Mutex<AuthCoordinator<GreaderAuthProvider>>;

async fn lock_auth(state: &AuthState) -> AsyncMutexGuard<'_, AuthCoordinator<GreaderAuthProvider>> {
    state.lock().await
}

#[tauri::command]
async fn auth_get_snapshot(state: State<'_, AuthState>) -> Result<AuthSnapshot, AuthError> {
    Ok(lock_auth(state.inner()).await.snapshot())
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
async fn auth_describe_connection(
    state: State<'_, AuthState>,
    backend_kind: String,
    server_address: Option<String>,
) -> Result<Connection, AuthError> {
    lock_auth(state.inner())
        .await
        .describe_connection(ConnectionDraft {
            backend_kind,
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
    Ok(lock_auth(state.inner()).await.sign_out(&session).await)
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
async fn auth_forget_account(
    state: State<'_, AuthState>,
    account: AccountRef,
) -> Result<SignOutOutcome, AuthError> {
    Ok(lock_auth(state.inner())
        .await
        .forget_account(&account)
        .await)
}

/// # Panics
///
/// Panics when Tauri cannot initialize or run the application.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let runtime = GReaderRuntime::new().map_err(std::io::Error::other)?;
            let provider = GreaderAuthProvider::new(runtime);
            app.manage(Mutex::new(AuthCoordinator::new(provider)));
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
        ])
        .run(tauri::generate_context!())
        .expect("error while running Otienne");
}
