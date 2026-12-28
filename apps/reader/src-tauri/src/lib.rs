use std::sync::{Mutex, MutexGuard};

use otienne_freshrss_auth::FreshRssAuthProvider;
use otienne_reader_core::{
    AttemptId, AuthError, AuthErrorCategory, AuthProvider, AuthStep, Connection, ConnectionDraft,
    ConnectionId, CredentialValues, OptionId, RedirectResult, Session, SignOutOutcome,
};
use tauri::{Manager, State};

fn lock_provider(
    state: &Mutex<FreshRssAuthProvider>,
) -> Result<MutexGuard<'_, FreshRssAuthProvider>, AuthError> {
    state
        .lock()
        .map_err(|_| AuthError::new(AuthErrorCategory::Internal))
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
fn auth_describe_connection(
    state: State<'_, Mutex<FreshRssAuthProvider>>,
    backend_kind: String,
    server_address: Option<String>,
) -> Result<Connection, AuthError> {
    lock_provider(state.inner())?.describe_connection(ConnectionDraft {
        backend_kind,
        server_address,
    })
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
fn auth_begin(
    state: State<'_, Mutex<FreshRssAuthProvider>>,
    connection_id: String,
    option_id: String,
) -> Result<AuthStep, AuthError> {
    lock_provider(state.inner())?.begin_auth(&ConnectionId(connection_id), &OptionId(option_id))
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
fn auth_submit_credentials(
    state: State<'_, Mutex<FreshRssAuthProvider>>,
    attempt_id: String,
    values: CredentialValues,
) -> Result<AuthStep, AuthError> {
    lock_provider(state.inner())?.submit_credentials(&AttemptId(attempt_id), &values)
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
fn auth_submit_redirect_result(
    state: State<'_, Mutex<FreshRssAuthProvider>>,
    attempt_id: String,
    result: RedirectResult,
) -> Result<AuthStep, AuthError> {
    lock_provider(state.inner())?.submit_redirect_result(&AttemptId(attempt_id), result)
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
fn auth_cancel(
    state: State<'_, Mutex<FreshRssAuthProvider>>,
    attempt_id: String,
) -> Result<AuthStep, AuthError> {
    lock_provider(state.inner())?.cancel_auth(&AttemptId(attempt_id))
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
fn auth_restore_session(
    state: State<'_, Mutex<FreshRssAuthProvider>>,
    connection_id: String,
) -> Result<Option<Session>, AuthError> {
    lock_provider(state.inner())?.restore_session(&ConnectionId(connection_id))
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
fn auth_validate_session(
    state: State<'_, Mutex<FreshRssAuthProvider>>,
    session: Session,
) -> Result<Session, AuthError> {
    lock_provider(state.inner())?.validate_session(&session)
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
fn auth_sign_out(
    state: State<'_, Mutex<FreshRssAuthProvider>>,
    session: Session,
) -> Result<SignOutOutcome, AuthError> {
    Ok(lock_provider(state.inner())?.sign_out(&session))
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
            let provider = FreshRssAuthProvider::new().map_err(std::io::Error::other)?;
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
