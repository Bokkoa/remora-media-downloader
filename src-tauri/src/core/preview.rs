//! The preview of an inspected media link (data-model.md, `MediaPreview`).
//!
//! Only the data types exist so far, because the `Downloader` port returns them. Rules and
//! tests for them come with the first user story (task T033).

use crate::core::metadata::MetadataSet;

/// One downloadable quality.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QualityOption {
    /// Identifier the adapter produced; the only value accepted back in a request.
    pub id: String,
    /// Label for the UI, for example "1080p".
    pub label: String,
    /// Approximate size, when known.
    pub approx_size_bytes: Option<u64>,
    /// True for the best quality.
    pub is_best: bool,
}

/// One subtitle language available for the media.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubtitleLanguage {
    /// Language code.
    pub code: String,
    /// Display name.
    pub name: String,
    /// True for automatically generated subtitles.
    pub is_auto_generated: bool,
}

/// One entry of a playlist listing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaylistItem {
    /// One-based position in the playlist.
    pub index: u32,
    /// Title, as far as the flat listing gives it.
    pub title: String,
}

/// What is known about a playlist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaylistInfo {
    /// Number of items.
    pub item_count: u32,
    /// The items.
    pub items: Vec<PlaylistItem>,
    /// True when the link also names a single video.
    pub single_video_available: bool,
}

/// Whether a link names one video or a playlist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKind {
    /// One video.
    Single,
    /// A playlist.
    Playlist,
}

/// The result of inspecting a link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaPreview {
    /// Single video or playlist.
    pub kind: MediaKind,
    /// Title.
    pub title: String,
    /// Thumbnail link, when present.
    pub thumbnail_url: Option<String>,
    /// Duration in seconds, when known.
    pub duration_seconds: Option<u64>,
    /// Channel or uploader, when known.
    pub uploader: Option<String>,
    /// The site the media comes from.
    pub site: String,
    /// Available qualities, best first. Empty means nothing is downloadable.
    pub qualities: Vec<QualityOption>,
    /// Available subtitle languages.
    pub subtitle_languages: Vec<SubtitleLanguage>,
    /// The media's original metadata.
    pub metadata: MetadataSet,
    /// Playlist details, present only for a playlist.
    pub playlist: Option<PlaylistInfo>,
}
