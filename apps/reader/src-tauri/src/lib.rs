/// Starts the Otienne application.
///
/// # Errors
///
/// Returns an error when Tauri cannot initialise or run the app.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() -> tauri::Result<()> {
    tauri::Builder::default().run(tauri::generate_context!())
}
