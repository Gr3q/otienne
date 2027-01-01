use std::future::Future;

use serde::{Deserialize, Serialize};
use tauri::Manager;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LocalNetworkPermissionStatus {
    Granted,
    Requestable,
    Blocked,
    NotRequired,
}

#[cfg(target_os = "android")]
const PLUGIN_IDENTIFIER: &str = "dev.calmcolumn.reader";

pub struct LocalNetworkBridge {
    #[cfg(target_os = "android")]
    handle: tauri::plugin::PluginHandle<tauri::Wry>,
}

// The Android commands await the native plugin; other targets resolve immediately.
#[cfg_attr(not(target_os = "android"), allow(clippy::unused_self))]
impl LocalNetworkBridge {
    fn status(&self) -> impl Future<Output = LocalNetworkPermissionStatus> + '_ {
        #[cfg(target_os = "android")]
        {
            async move {
                match self
                    .handle
                    .run_mobile_plugin_async::<StatusResponse>("status", ())
                    .await
                {
                    Ok(response) => response.status,
                    Err(_) => LocalNetworkPermissionStatus::NotRequired,
                }
            }
        }
        #[cfg(not(target_os = "android"))]
        {
            std::future::ready(LocalNetworkPermissionStatus::NotRequired)
        }
    }

    fn request_permission(&self) -> impl Future<Output = LocalNetworkPermissionStatus> + '_ {
        #[cfg(target_os = "android")]
        {
            async move {
                match self
                    .handle
                    .run_mobile_plugin_async::<StatusResponse>("requestPermission", ())
                    .await
                {
                    Ok(response) => response.status,
                    Err(_) => LocalNetworkPermissionStatus::NotRequired,
                }
            }
        }
        #[cfg(not(target_os = "android"))]
        {
            std::future::ready(LocalNetworkPermissionStatus::NotRequired)
        }
    }

    fn open_settings(&self) -> impl Future<Output = Result<(), String>> + '_ {
        #[cfg(target_os = "android")]
        {
            async move {
                self.handle
                    .run_mobile_plugin_async::<()>("openSettings", ())
                    .await
                    .map_err(|error| error.to_string())
            }
        }
        #[cfg(not(target_os = "android"))]
        {
            std::future::ready(Ok(()))
        }
    }
}

#[cfg(target_os = "android")]
#[derive(Deserialize)]
struct StatusResponse {
    status: LocalNetworkPermissionStatus,
}

pub fn plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri::plugin::Builder::new("local-network")
        .setup(|app, api| {
            #[cfg(target_os = "android")]
            let bridge = LocalNetworkBridge {
                handle: api.register_android_plugin(PLUGIN_IDENTIFIER, "LocalNetworkPlugin")?,
            };
            #[cfg(not(target_os = "android"))]
            let bridge = {
                let _ = api;
                LocalNetworkBridge {}
            };
            app.manage(bridge);
            Ok(())
        })
        .build()
}

#[tauri::command]
pub async fn local_network_get_status(
    state: tauri::State<'_, LocalNetworkBridge>,
) -> Result<LocalNetworkPermissionStatus, String> {
    Ok(state.status().await)
}

#[tauri::command]
pub async fn local_network_request_permission(
    state: tauri::State<'_, LocalNetworkBridge>,
) -> Result<LocalNetworkPermissionStatus, String> {
    Ok(state.request_permission().await)
}

#[tauri::command]
pub async fn local_network_open_settings(
    state: tauri::State<'_, LocalNetworkBridge>,
) -> Result<(), String> {
    state.open_settings().await
}

#[cfg(test)]
mod tests {
    use super::LocalNetworkPermissionStatus;

    #[test]
    fn serializes_status_with_camel_case() {
        assert_eq!(
            serde_json::to_value(LocalNetworkPermissionStatus::Granted).unwrap(),
            "granted"
        );
        assert_eq!(
            serde_json::to_value(LocalNetworkPermissionStatus::Requestable).unwrap(),
            "requestable"
        );
        assert_eq!(
            serde_json::to_value(LocalNetworkPermissionStatus::Blocked).unwrap(),
            "blocked"
        );
        assert_eq!(
            serde_json::to_value(LocalNetworkPermissionStatus::NotRequired).unwrap(),
            "notRequired"
        );
    }
}
