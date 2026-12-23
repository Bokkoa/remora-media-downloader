//! Build script: registers the app's commands so Tauri can enforce capabilities on them.
//!
//! The list must match `specs/001-media-inspection/contracts/ipc.md` and
//! `capabilities/main.json` (constitution section 3, least privilege).

/// The 13 commands the UI may call. Nothing else is callable.
const COMMANDS: &[&str] = &[
    "inspect_link",
    "cancel_inspect",
    "start_download",
    "cancel_download",
    "stop_stalled",
    "get_active_job",
    "list_records",
    "get_record_metadata",
    "edit_record_metadata",
    "remove_record",
    "get_settings",
    "set_destination",
    "quit_app",
];

fn main() {
    let attributes = tauri_build::Attributes::new()
        .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS));
    if let Err(error) = tauri_build::try_build(attributes) {
        eprintln!("tauri build failed: {error:#}");
        std::process::exit(1);
    }
}
