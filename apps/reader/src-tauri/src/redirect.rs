use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex as StdMutex};
use std::time::Duration;

use calmcolumn_reader_core::{AuthError, AuthErrorCategory, Connection, RedirectResult};
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;
use tokio::time::Instant;

const REDIRECT_FILE_NAME: &str = "pending-redirect.json";
const REDIRECT_WAIT_TIMEOUT: Duration = Duration::from_mins(5);
const BROADCAST_CAPACITY: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PendingRedirectRecord {
    pub attempt_id: String,
    pub connection: Connection,
    pub option_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PendingRedirectInfo {
    pub attempt_id: String,
    pub connection: Connection,
    pub option_id: String,
    pub handoff_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callback_url: Option<String>,
}

/// Parses a redirect handoff URL that the system browser may open.
///
/// # Errors
///
/// Returns `Unsupported` when the URL is malformed or does not use HTTP(S).
pub(crate) fn parse_handoff_url(raw: &str) -> Result<tauri::Url, AuthError> {
    let parsed =
        tauri::Url::parse(raw).map_err(|_| AuthError::new(AuthErrorCategory::Unsupported))?;
    if matches!(parsed.scheme(), "http" | "https") {
        Ok(parsed)
    } else {
        Err(AuthError::new(AuthErrorCategory::Unsupported))
    }
}

#[must_use]
pub(crate) fn pending_redirect_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join(REDIRECT_FILE_NAME)
}

/// Persists pending redirect metadata in the app data directory.
///
/// # Errors
///
/// Returns an internal auth error when the file cannot be written.
pub(crate) fn write_pending_redirect(
    path: &Path,
    record: &PendingRedirectRecord,
) -> Result<(), AuthError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| AuthError::new(AuthErrorCategory::Internal))?;
    }
    let bytes =
        serde_json::to_vec(record).map_err(|_| AuthError::new(AuthErrorCategory::Internal))?;
    fs::write(path, bytes).map_err(|_| AuthError::new(AuthErrorCategory::Internal))
}

/// Reads pending redirect metadata, deleting corrupt files.
///
/// # Errors
///
/// Returns an internal auth error when the file cannot be read.
pub(crate) fn read_pending_redirect(
    path: &Path,
) -> Result<Option<PendingRedirectRecord>, AuthError> {
    let bytes = match fs::read(path) {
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

/// Removes pending redirect metadata, optionally only when the attempt matches.
///
/// # Errors
///
/// Returns an internal auth error when the file cannot be removed.
pub(crate) fn remove_pending_redirect(
    path: &Path,
    attempt_id: Option<&str>,
) -> Result<(), AuthError> {
    if let Some(attempt_id) = attempt_id
        && let Some(record) = read_pending_redirect(path)?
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

#[must_use]
pub(crate) fn is_auth_callback(raw: &str) -> bool {
    tauri::Url::parse(raw).is_ok_and(|url| {
        url.scheme() == "dev.calmcolumn.reader"
            && url.host_str() == Some("auth")
            && url.path() == "/callback"
    })
}

#[derive(Clone)]
pub(crate) struct RedirectCallbacks {
    inner: Arc<RedirectCallbacksInner>,
}

struct RedirectCallbacksInner {
    wakeups: broadcast::Sender<()>,
    state: StdMutex<RedirectState>,
}

#[derive(Default)]
struct RedirectState {
    generation: u64,
    current_attempt: Option<String>,
    stored_callback: Option<String>,
    active_wait: Option<String>,
    deadline: Option<AttemptDeadline>,
}

struct AttemptDeadline {
    attempt_id: String,
    at: Instant,
}

impl RedirectCallbacks {
    #[must_use]
    pub(crate) fn new() -> Self {
        let (wakeups, _) = broadcast::channel(BROADCAST_CAPACITY);
        Self {
            inner: Arc::new(RedirectCallbacksInner {
                wakeups,
                state: StdMutex::new(RedirectState::default()),
            }),
        }
    }

    #[must_use]
    pub(crate) fn current_generation(&self) -> u64 {
        self.inner.state.lock().map_or(0, |state| state.generation)
    }

    pub(crate) fn store_callback(&self, raw: &str) {
        if !is_auth_callback(raw) {
            return;
        }
        if let Ok(mut state) = self.inner.state.lock() {
            state.stored_callback = Some(raw.to_string());
        }
        let _ = self.inner.wakeups.send(());
    }

    pub(crate) fn take_callback(&self) -> Option<String> {
        self.inner
            .state
            .lock()
            .ok()
            .and_then(|mut state| state.stored_callback.take())
    }

    pub(crate) fn begin_attempt(&self, attempt_id: &str) {
        if let Ok(mut state) = self.inner.state.lock() {
            state.current_attempt = Some(attempt_id.to_string());
        }
    }

    pub(crate) fn is_current_attempt(&self, attempt_id: &str) -> bool {
        self.inner.state.lock().is_ok_and(|state| {
            state.current_attempt.as_deref() == Some(attempt_id)
                && state
                    .active_wait
                    .as_deref()
                    .is_none_or(|active| active == attempt_id)
                && state
                    .deadline
                    .as_ref()
                    .is_none_or(|deadline| deadline.attempt_id == attempt_id)
        })
    }

    pub(crate) fn reset(&self) {
        if let Ok(mut state) = self.inner.state.lock() {
            state.generation = state.generation.wrapping_add(1);
            state.current_attempt = None;
            state.stored_callback = None;
            state.active_wait = None;
            state.deadline = None;
        }
        let _ = self.inner.wakeups.send(());
    }

    pub(crate) fn cancel_attempt(&self, attempt_id: &str) -> bool {
        let changed = if let Ok(mut state) = self.inner.state.lock() {
            let other_attempt = state
                .current_attempt
                .as_deref()
                .is_some_and(|current| current != attempt_id)
                || state
                    .active_wait
                    .as_deref()
                    .is_some_and(|active| active != attempt_id)
                || state
                    .deadline
                    .as_ref()
                    .is_some_and(|deadline| deadline.attempt_id != attempt_id);
            if other_attempt {
                false
            } else {
                state.generation = state.generation.wrapping_add(1);
                state.current_attempt = None;
                state.stored_callback = None;
                state.active_wait = None;
                state.deadline = None;
                true
            }
        } else {
            false
        };
        if changed {
            let _ = self.inner.wakeups.send(());
        }
        changed
    }

    pub(crate) fn ensure_deadline(&self, generation: u64, attempt_id: &str) -> Option<Instant> {
        let Ok(mut state) = self.inner.state.lock() else {
            return None;
        };
        if state.generation != generation || state.current_attempt.as_deref() != Some(attempt_id) {
            return None;
        }
        if state
            .active_wait
            .as_deref()
            .is_some_and(|active| active != attempt_id)
        {
            return None;
        }
        if let Some(deadline) = &state.deadline {
            if deadline.attempt_id != attempt_id {
                return None;
            }
            return Some(deadline.at);
        }
        let at = Instant::now() + REDIRECT_WAIT_TIMEOUT;
        state.deadline = Some(AttemptDeadline {
            attempt_id: attempt_id.to_string(),
            at,
        });
        Some(at)
    }

    pub(crate) fn finish_attempt(&self, generation: u64, attempt_id: &str) {
        let Ok(mut state) = self.inner.state.lock() else {
            return;
        };
        if state.generation != generation || state.current_attempt.as_deref() != Some(attempt_id) {
            return;
        }
        if state.active_wait.as_deref() == Some(attempt_id) {
            state.active_wait = None;
        }
        if state
            .deadline
            .as_ref()
            .is_some_and(|deadline| deadline.attempt_id == attempt_id)
        {
            state.deadline = None;
        }
        if state.active_wait.is_none() && state.deadline.is_none() {
            state.current_attempt = None;
            state.stored_callback = None;
        }
    }

    pub(crate) async fn wait_for_callback(
        &self,
        generation: u64,
        attempt_id: &str,
        deadline: Instant,
    ) -> RedirectResult {
        let mut receiver = self.inner.wakeups.subscribe();
        let replaced_wait = if let Ok(mut state) = self.inner.state.lock() {
            if state.generation != generation
                || state.current_attempt.as_deref() != Some(attempt_id)
            {
                return RedirectResult::Cancelled;
            }
            let previous = state.active_wait.replace(attempt_id.to_string());
            previous.is_some_and(|previous| previous != attempt_id)
        } else {
            return RedirectResult::Failed {
                category: AuthErrorCategory::Internal,
            };
        };
        if replaced_wait {
            let _ = self.inner.wakeups.send(());
        }
        loop {
            let remaining = {
                let Ok(mut state) = self.inner.state.lock() else {
                    return RedirectResult::Failed {
                        category: AuthErrorCategory::Internal,
                    };
                };
                if state.generation != generation
                    || state.current_attempt.as_deref() != Some(attempt_id)
                    || state.active_wait.as_deref() != Some(attempt_id)
                {
                    return RedirectResult::Cancelled;
                }
                if let Some(url) = state.stored_callback.take() {
                    return RedirectResult::Callback { url };
                }
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    state.active_wait = None;
                    return RedirectResult::Failed {
                        category: AuthErrorCategory::MfaTimeout,
                    };
                }
                remaining
            };
            match tokio::time::timeout(remaining, receiver.recv()).await {
                Ok(Ok(()) | Err(broadcast::error::RecvError::Lagged(_))) => {}
                Ok(Err(broadcast::error::RecvError::Closed)) => {
                    return RedirectResult::Failed {
                        category: AuthErrorCategory::Internal,
                    };
                }
                Err(_) => {
                    if let Ok(mut state) = self.inner.state.lock()
                        && state.generation == generation
                        && state.active_wait.as_deref() == Some(attempt_id)
                    {
                        state.active_wait = None;
                    }
                    return RedirectResult::Failed {
                        category: AuthErrorCategory::MfaTimeout,
                    };
                }
            }
        }
    }
}
