//! The error type the UI receives: the top layer of the three error enums.
//!
//! Wire shape and codes are defined in `specs/001-media-inspection/contracts/ipc.md`.

use crate::core::error::CoreError;
use crate::core::redact::redact;
use serde::Serialize;

/// Stable machine-readable error codes. The UI chooses where to show an error from this.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    /// Not a usable link.
    InvalidLink,
    /// Link valid, site not supported.
    UnsupportedLink,
    /// Private, deleted or blocked media.
    MediaUnavailable,
    /// No connection or timeout.
    Network,
    /// A download is already running.
    Busy,
    /// Unknown quality, format or field.
    InvalidRequest,
    /// Folder missing or not writable.
    DestinationUnwritable,
    /// Record or file missing.
    NotFound,
    /// Bundled tool absent or cannot start.
    ToolMissing,
    /// Tool failed for another reason.
    ToolFailed,
    /// Disk error.
    Io,
    /// A bug.
    Internal,
    /// The user stopped a stalled download.
    Stalled,
}

/// A failure as the UI sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IpcError {
    /// Which kind of failure.
    pub code: ErrorCode,
    /// Plain-language text for the user.
    pub message: String,
    /// Redacted technical text for the expandable panel.
    pub details: Option<String>,
    /// True when trying again can help.
    pub retryable: bool,
}

impl IpcError {
    /// Builds the error from a core error, redacting technical details with `home` masked.
    pub fn from_core(error: &CoreError, home: Option<&str>) -> Self {
        let (code, message, retryable) = describe(error);
        let details = detail_of(error).map(|text| redact(text, home));
        Self {
            code,
            message: message.to_owned(),
            details,
            retryable,
        }
    }
}

impl From<CoreError> for IpcError {
    fn from(error: CoreError) -> Self {
        let home = std::env::var("USERPROFILE").ok();
        Self::from_core(&error, home.as_deref())
    }
}

/// Code, user message and retry flag for each core error.
fn describe(error: &CoreError) -> (ErrorCode, &'static str, bool) {
    match error {
        CoreError::InvalidLink { .. } => {
            (ErrorCode::InvalidLink, "This is not a valid link.", false)
        }
        CoreError::UnsupportedLink { .. } => (
            ErrorCode::UnsupportedLink,
            "Remora cannot download from this site.",
            false,
        ),
        CoreError::MediaUnavailable { .. } => (
            ErrorCode::MediaUnavailable,
            "This video is unavailable.",
            false,
        ),
        CoreError::Network { .. } => (
            ErrorCode::Network,
            "The connection failed. Check your internet and try again.",
            true,
        ),
        CoreError::Busy => (
            ErrorCode::Busy,
            "A download is already running. Wait for it to finish or cancel it.",
            false,
        ),
        CoreError::InvalidRequest { .. } => (
            ErrorCode::InvalidRequest,
            "These download choices are not valid.",
            false,
        ),
        CoreError::DestinationUnwritable { .. } => (
            ErrorCode::DestinationUnwritable,
            "The destination folder cannot be used. Choose another folder.",
            false,
        ),
        CoreError::NotFound { .. } => (ErrorCode::NotFound, "The file was not found.", false),
        CoreError::ToolMissing { .. } => (
            ErrorCode::ToolMissing,
            "A tool Remora needs is missing or was blocked.",
            false,
        ),
        CoreError::ToolFailed { .. } => (ErrorCode::ToolFailed, "The download tool failed.", true),
        CoreError::Stalled => (
            ErrorCode::Stalled,
            "The download stalled and was stopped.",
            true,
        ),
        // A command never returns Cancelled (an event announces it), so this is a bug.
        CoreError::Cancelled => (ErrorCode::Internal, "The operation was cancelled.", false),
        CoreError::Io { .. } => (ErrorCode::Io, "A file operation failed.", true),
        CoreError::Internal { .. } => (ErrorCode::Internal, "Something went wrong.", false),
    }
}

/// The technical detail a core error carries, if any.
fn detail_of(error: &CoreError) -> Option<&str> {
    match error {
        CoreError::InvalidLink { detail }
        | CoreError::UnsupportedLink { detail }
        | CoreError::MediaUnavailable { detail }
        | CoreError::Network { detail }
        | CoreError::InvalidRequest { detail }
        | CoreError::DestinationUnwritable { detail }
        | CoreError::NotFound { detail }
        | CoreError::ToolMissing { detail }
        | CoreError::ToolFailed { detail }
        | CoreError::Io { detail }
        | CoreError::Internal { detail } => Some(detail),
        CoreError::Busy | CoreError::Stalled | CoreError::Cancelled => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_with_snake_case_code_and_camel_case_fields() {
        let error = IpcError::from_core(&CoreError::Busy, None);
        let json = serde_json::to_value(&error).expect("serializes");
        assert_eq!(json["code"], "busy");
        assert_eq!(json["retryable"], false);
        assert!(json["details"].is_null());
        assert!(json["message"].is_string());
    }

    #[test]
    fn details_are_redacted_before_they_leave_rust() {
        let core = CoreError::Network {
            detail: "GET https://host.example/v?token=secret failed in C:\\Users\\Someone\\x"
                .to_owned(),
        };
        let error = IpcError::from_core(&core, Some("C:\\Users\\Someone"));
        let details = error.details.expect("has details");
        assert!(!details.contains("secret"));
        assert!(!details.contains("Someone"));
        assert!(details.contains("<redacted>"));
    }

    #[test]
    fn retryable_matches_the_contract() {
        let retry = |e: CoreError| IpcError::from_core(&e, None).retryable;
        assert!(retry(CoreError::Network {
            detail: String::new()
        }));
        assert!(retry(CoreError::Stalled));
        assert!(retry(CoreError::ToolFailed {
            detail: String::new()
        }));
        assert!(retry(CoreError::Io {
            detail: String::new()
        }));
        assert!(!retry(CoreError::Busy));
        assert!(!retry(CoreError::InvalidLink {
            detail: String::new()
        }));
        assert!(!retry(CoreError::MediaUnavailable {
            detail: String::new()
        }));
    }

    #[test]
    fn every_core_error_maps_to_the_documented_code() {
        let code = |e: CoreError| IpcError::from_core(&e, None).code;
        let d = || String::new();
        assert_eq!(
            code(CoreError::InvalidLink { detail: d() }),
            ErrorCode::InvalidLink
        );
        assert_eq!(
            code(CoreError::UnsupportedLink { detail: d() }),
            ErrorCode::UnsupportedLink
        );
        assert_eq!(
            code(CoreError::MediaUnavailable { detail: d() }),
            ErrorCode::MediaUnavailable
        );
        assert_eq!(code(CoreError::Network { detail: d() }), ErrorCode::Network);
        assert_eq!(code(CoreError::Busy), ErrorCode::Busy);
        assert_eq!(
            code(CoreError::InvalidRequest { detail: d() }),
            ErrorCode::InvalidRequest
        );
        assert_eq!(
            code(CoreError::DestinationUnwritable { detail: d() }),
            ErrorCode::DestinationUnwritable
        );
        assert_eq!(
            code(CoreError::NotFound { detail: d() }),
            ErrorCode::NotFound
        );
        assert_eq!(
            code(CoreError::ToolMissing { detail: d() }),
            ErrorCode::ToolMissing
        );
        assert_eq!(
            code(CoreError::ToolFailed { detail: d() }),
            ErrorCode::ToolFailed
        );
        assert_eq!(code(CoreError::Stalled), ErrorCode::Stalled);
        assert_eq!(code(CoreError::Io { detail: d() }), ErrorCode::Io);
        assert_eq!(
            code(CoreError::Internal { detail: d() }),
            ErrorCode::Internal
        );
        assert_eq!(code(CoreError::Cancelled), ErrorCode::Internal);
    }
}
