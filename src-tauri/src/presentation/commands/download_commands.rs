use tauri::State;

use crate::application::dto::{CreateDownloadInput, DownloadDto};
use crate::presentation::error::CommandResult;
use crate::presentation::state::AppState;

#[tauri::command]
pub fn create_download(
    state: State<'_, AppState>,
    input: CreateDownloadInput,
) -> CommandResult<DownloadDto> {
    Ok(state.create_download.execute(input)?)
}

#[tauri::command]
pub fn list_downloads(state: State<'_, AppState>) -> CommandResult<Vec<DownloadDto>> {
    Ok(state.list_downloads.execute()?)
}
