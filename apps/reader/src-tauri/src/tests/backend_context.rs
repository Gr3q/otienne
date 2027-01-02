use std::sync::Arc;

use calmcolumn_local_auth::LocalAuthProvider;
use calmcolumn_reader_core::{
    AppStorage, AuthCoordinator, AuthProvider, BackendErrorCategory, SqliteAppStorage,
};
use tokio::sync::Mutex;

use crate::{AuthState, validated_backend_context};

#[test]
fn validated_backend_context_maps_missing_session_to_session_expired() {
    let root = tempfile::tempdir().expect("temp dir");
    let storage: Arc<dyn AppStorage> = Arc::new(SqliteAppStorage::new(root.path().to_path_buf()));
    let provider: Box<dyn AuthProvider> =
        Box::new(LocalAuthProvider::new(root.path().join("local-auth.db")));
    let coordinator = AuthCoordinator::new(vec![provider], storage).expect("coordinator");
    let state: AuthState = Arc::new(Mutex::new(coordinator));

    let error = tauri::async_runtime::block_on(validated_backend_context(&state))
        .expect_err("missing session");

    assert_eq!(error.category, BackendErrorCategory::SessionExpired);
}
