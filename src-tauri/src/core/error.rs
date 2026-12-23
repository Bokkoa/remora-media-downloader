//! Errors produced by the core.
//!
//! This is the middle layer of the three error enums (constitution section 5): adapter
//! errors become `CoreError`, and `CoreError` becomes the serializable `IpcError`.
//! Each variant carries `detail`, technical text that is redacted before it reaches the UI.

use thiserror::Error;

/// Every way a core operation can fail.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CoreError {
    /// The text is not a usable link.
    #[error("the link is not valid")]
    InvalidLink {
        /// Technical detail for the expandable panel.
        detail: String,
    },
    /// The link is well formed but no support exists for that site.
    #[error("this link is not supported")]
    UnsupportedLink {
        /// Technical detail for the expandable panel.
        detail: String,
    },
    /// The media is private, deleted or blocked.
    #[error("the media is unavailable")]
    MediaUnavailable {
        /// Technical detail for the expandable panel.
        detail: String,
    },
    /// No connection, or a lookup timed out.
    #[error("the connection failed")]
    Network {
        /// Technical detail for the expandable panel.
        detail: String,
    },
    /// A download is already running.
    #[error("a download is already running")]
    Busy,
    /// The request names an unknown quality, format or field.
    #[error("the request is not valid")]
    InvalidRequest {
        /// Technical detail for the expandable panel.
        detail: String,
    },
    /// The destination folder is missing or not writable.
    #[error("the destination folder cannot be used")]
    DestinationUnwritable {
        /// Technical detail for the expandable panel.
        detail: String,
    },
    /// A record or its file does not exist.
    #[error("not found")]
    NotFound {
        /// Technical detail for the expandable panel.
        detail: String,
    },
    /// A bundled tool is missing or cannot start.
    #[error("a bundled tool is missing")]
    ToolMissing {
        /// Technical detail for the expandable panel.
        detail: String,
    },
    /// A bundled tool failed in a way not matched by another variant.
    #[error("a bundled tool failed")]
    ToolFailed {
        /// Technical detail for the expandable panel.
        detail: String,
    },
    /// The user stopped a stalled download.
    #[error("the download stalled")]
    Stalled,
    /// The job was cancelled. Never returned by a command; announced by an event.
    #[error("cancelled")]
    Cancelled,
    /// A disk error.
    #[error("a file operation failed")]
    Io {
        /// Technical detail for the expandable panel.
        detail: String,
    },
    /// A bug.
    #[error("internal error")]
    Internal {
        /// Technical detail for the expandable panel.
        detail: String,
    },
}

impl From<std::io::Error> for CoreError {
    fn from(error: std::io::Error) -> Self {
        Self::Io {
            detail: error.to_string(),
        }
    }
}
