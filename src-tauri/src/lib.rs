//! Composition root: wires infrastructure into application use cases
//! and exposes them to the frontend through the presentation layer.

mod application;
mod domain;
mod infrastructure;
mod presentation;

use std::sync::Arc;

use application::use_cases::{CreateDownloadUseCase, ListDownloadsUseCase};
use infrastructure::persistence::InMemoryDownloadRepository;
use presentation::{commands, state::AppState};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let download_repository = Arc::new(InMemoryDownloadRepository::new());

    let state = AppState {
        create_download: CreateDownloadUseCase::new(download_repository.clone()),
        list_downloads: ListDownloadsUseCase::new(download_repository),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            commands::download_commands::create_download,
            commands::download_commands::list_downloads,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
