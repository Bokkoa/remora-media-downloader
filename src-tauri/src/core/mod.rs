//! The core: Remora's rules and state.
//!
//! Nothing in here imports Tauri or knows yt-dlp's options (constitution section 2).
//! The only door to the external tools is the [`downloader::Downloader`] port.

pub mod downloader;
pub mod error;
pub mod job;
pub mod metadata;
pub mod preview;
pub mod redact;
pub mod window_place;
