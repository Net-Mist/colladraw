use std::path::PathBuf;

use axum::extract::FromRef;

#[derive(Clone)]
pub struct AppState {
    // for the file_storage service
    pub upload_dir: PathBuf,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            upload_dir: PathBuf::from("uploads"),
        }
    }
}

impl FromRef<AppState> for PathBuf {
    fn from_ref(app_state: &AppState) -> PathBuf {
        app_state.upload_dir.clone()
    }
}
