//! The one port of the core: everything that talks to the external tools.
//!
//! The constitution (section 2) allows a single port. It covers looking up a link,
//! downloading, and reading, rewriting and converting files, because one adapter owns both
//! bundled tools (yt-dlp and ffmpeg). Splitting it later would be an amendment.

use crate::core::error::CoreError;
use crate::core::metadata::MetadataChange;
use crate::core::preview::MediaPreview;
use std::future::Future;
use std::path::{Path, PathBuf};
use tokio::sync::{mpsc, oneshot};

/// Video with its sound, or audio only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadMode {
    /// A video file.
    Video,
    /// An audio file.
    Audio,
}

/// What the core asks the adapter to download. The adapter writes only inside `job_dir`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadRequest {
    /// The normalized link.
    pub link: String,
    /// True to download only the single video of a link that also names a playlist.
    pub single_video_only: bool,
    /// Video or audio.
    pub mode: DownloadMode,
    /// Quality identifier from the preview (video mode).
    pub quality_id: Option<String>,
    /// Format identifier from the format catalog (audio mode).
    pub format_id: Option<String>,
    /// Subtitle language codes to embed (video mode).
    pub subtitle_languages: Vec<String>,
    /// The job folder the adapter must write into.
    pub job_dir: PathBuf,
}

/// Progress of the item being downloaded.
#[derive(Debug, Clone, PartialEq)]
pub struct ProgressInfo {
    /// Percent done, absent while the tool is post-processing.
    pub percent: Option<f32>,
    /// Speed as text, when known.
    pub speed: Option<String>,
    /// Time left as text, when known.
    pub eta: Option<String>,
}

/// What an adapter reports while a download runs.
#[derive(Debug, Clone, PartialEq)]
pub enum DownloadEvent {
    /// The tool started; says how many items it will download.
    Started {
        /// Number of items.
        item_count: u32,
    },
    /// Progress of the current item.
    Progress {
        /// Zero-based item index.
        item_index: u32,
        /// Item title, when known.
        item_title: Option<String>,
        /// The progress numbers.
        info: ProgressInfo,
    },
    /// An item's file is ready inside the job folder.
    ItemReady {
        /// Zero-based item index.
        item_index: u32,
        /// Item title.
        title: String,
        /// The file, inside the job folder.
        file: PathBuf,
    },
    /// An item failed; the tool may continue with the next one.
    ItemFailed {
        /// Zero-based item index.
        item_index: u32,
        /// Item title.
        title: String,
        /// Why it failed.
        error: CoreError,
    },
    /// The tool exited successfully.
    Finished,
    /// The tool failed as a whole.
    Failed(CoreError),
}

/// Lets the core ask the adapter to stop a download. Dropping it does not cancel.
#[derive(Debug)]
pub struct CancelHandle {
    sender: oneshot::Sender<()>,
}

impl CancelHandle {
    /// Creates a handle and the receiver the adapter listens on.
    pub fn new() -> (Self, oneshot::Receiver<()>) {
        let (sender, receiver) = oneshot::channel();
        (Self { sender }, receiver)
    }

    /// Asks the adapter to stop. The adapter kills the tool and then ends its event stream.
    pub fn cancel(self) {
        // The adapter may already be done; nothing is lost if nobody is listening.
        let _ = self.sender.send(());
    }
}

/// A running download: its events and a way to cancel it.
#[derive(Debug)]
pub struct DownloadHandle {
    /// Events in order. The stream ends after `Finished`, `Failed`, or after a cancel.
    pub events: mpsc::Receiver<DownloadEvent>,
    /// Cancels the download.
    pub cancel: CancelHandle,
}

/// The single port to yt-dlp and ffmpeg.
pub trait Downloader: Send + Sync {
    /// Looks a link up without downloading anything.
    fn inspect(&self, link: &str) -> impl Future<Output = Result<MediaPreview, CoreError>> + Send;

    /// Starts a download and returns at once with its event stream.
    fn download(
        &self,
        request: DownloadRequest,
    ) -> impl Future<Output = Result<DownloadHandle, CoreError>> + Send;

    /// Reads the current metadata tags of a file.
    fn read_metadata(
        &self,
        file: &Path,
    ) -> impl Future<Output = Result<Vec<MetadataChange>, CoreError>> + Send;

    /// Writes `input` to `output` with the changed tags, without re-encoding.
    fn rewrite_metadata(
        &self,
        input: &Path,
        output: &Path,
        changes: &[MetadataChange],
    ) -> impl Future<Output = Result<(), CoreError>> + Send;

    /// Converts `input` to the catalog format `format_id`, writing `output`.
    fn convert(
        &self,
        input: &Path,
        output: &Path,
        format_id: &str,
    ) -> impl Future<Output = Result<(), CoreError>> + Send;
}
