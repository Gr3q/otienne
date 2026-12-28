use otienne_greader_auth::GreaderAuthProvider;
use otienne_greader_runtime::GReaderRuntime;
use otienne_reader_core::{
    AttemptId, AuthError, AuthProvider, AuthStep, Connection, ConnectionDraft, ConnectionId,
    CredentialValues, OptionId, RedirectResult, Session, SignOutOutcome,
};
use tauri::{Manager, State};
use tokio::sync::{Mutex, MutexGuard as AsyncMutexGuard};

async fn lock_provider(
    state: &Mutex<GreaderAuthProvider>,
) -> AsyncMutexGuard<'_, GreaderAuthProvider> {
    state.lock().await
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
async fn auth_describe_connection(
    state: State<'_, Mutex<GreaderAuthProvider>>,
    backend_kind: String,
    server_address: Option<String>,
) -> Result<Connection, AuthError> {
    lock_provider(state.inner())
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
    state: State<'_, Mutex<GreaderAuthProvider>>,
    connection_id: String,
    option_id: String,
) -> Result<AuthStep, AuthError> {
    lock_provider(state.inner())
        .await
        .begin_auth(&ConnectionId(connection_id), &OptionId(option_id))
        .await
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
async fn auth_submit_credentials(
    state: State<'_, Mutex<GreaderAuthProvider>>,
    attempt_id: String,
    values: CredentialValues,
) -> Result<AuthStep, AuthError> {
    lock_provider(state.inner())
        .await
        .submit_credentials(&AttemptId(attempt_id), &values)
        .await
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
async fn auth_submit_redirect_result(
    state: State<'_, Mutex<GreaderAuthProvider>>,
    attempt_id: String,
    result: RedirectResult,
) -> Result<AuthStep, AuthError> {
    lock_provider(state.inner())
        .await
        .submit_redirect_result(&AttemptId(attempt_id), result)
        .await
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
async fn auth_cancel(
    state: State<'_, Mutex<GreaderAuthProvider>>,
    attempt_id: String,
) -> Result<AuthStep, AuthError> {
    lock_provider(state.inner())
        .await
        .cancel_auth(&AttemptId(attempt_id))
        .await
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
async fn auth_restore_session(
    state: State<'_, Mutex<GreaderAuthProvider>>,
    connection_id: String,
) -> Result<Option<Session>, AuthError> {
    lock_provider(state.inner())
        .await
        .restore_session(&ConnectionId(connection_id))
        .await
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
async fn auth_validate_session(
    state: State<'_, Mutex<GreaderAuthProvider>>,
    session: Session,
) -> Result<Session, AuthError> {
    lock_provider(state.inner())
        .await
        .validate_session(&session)
        .await
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
async fn auth_sign_out(
    state: State<'_, Mutex<GreaderAuthProvider>>,
    session: Session,
) -> Result<SignOutOutcome, AuthError> {
    Ok(lock_provider(state.inner()).await.sign_out(&session).await)
}

/// Starts the Otienne application.
///
/// # Errors
///
/// Returns an error when Tauri cannot initialise or run the app.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() -> tauri::Result<()> {
    tauri::Builder::default()
        .setup(|app| {
            let runtime = GReaderRuntime::new().map_err(std::io::Error::other)?;
            let provider = GreaderAuthProvider::new(runtime);
            app.manage(Mutex::new(provider));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            auth_describe_connection,
            auth_begin,
            auth_submit_credentials,
            auth_submit_redirect_result,
            auth_cancel,
            auth_restore_session,
            auth_validate_session,
            auth_sign_out,
        ])
        .run(tauri::generate_context!())
}
