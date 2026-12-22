use crate::application::use_cases::{CreateDownloadUseCase, ListDownloadsUseCase};

/// Use cases exposed to Tauri commands via managed state.
pub struct AppState {
    pub create_download: CreateDownloadUseCase,
    pub list_downloads: ListDownloadsUseCase,
}
