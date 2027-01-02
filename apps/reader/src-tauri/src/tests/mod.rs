use calmcolumn_reader_core::{Connection, ConnectionId};

mod backend_context;
mod pending_redirect;
mod redirect_callbacks;
mod url_filter;

const CALLBACK_URL: &str = "dev.calmcolumn.reader://auth/callback?code=code-1&state=state-1";

fn sample_connection() -> Connection {
    Connection {
        id: ConnectionId("freshrss:https://reader.example".to_string()),
        service_id: "freshrss-extension".to_string(),
        backend_kind: "freshrss".to_string(),
        display_address: "https://reader.example".to_string(),
        auth_options: Vec::new(),
    }
}
