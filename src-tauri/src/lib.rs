//! Remora backend.
//!
//! Layers (constitution section 2): `core` holds the rules and imports neither Tauri nor
//! yt-dlp, `adapters` is the only code that knows the external tools, and `ipc` is the
//! Tauri glue. This file is the composition root.

pub mod adapters;
pub mod core;
pub mod ipc;

/// Starts the application.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let result = tauri::Builder::default()
        // The single-instance plugin must be registered first. Forwarding a second launch's
        // Remora link to the running window is added in task T095.
        .plugin(tauri_plugin_single_instance::init(|_app, _args, _cwd| {}))
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_dialog::init())
        .run(tauri::generate_context!());
    if let Err(error) = result {
        eprintln!("Remora failed to start: {error}");
        std::process::exit(1);
    }
}
