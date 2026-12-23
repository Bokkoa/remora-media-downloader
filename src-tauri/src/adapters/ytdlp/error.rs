//! Errors of the tool adapter: the bottom layer of the three error enums.

use crate::core::error::CoreError;
use thiserror::Error;

/// What kind of failure a tool reported, decided by classifying its exit code and stderr.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureClass {
    /// Private, deleted or blocked media.
    Unavailable,
    /// No connection or a network error.
    Network,
    /// The site is not supported.
    Unsupported,
    /// Anything else.
    Other,
}

/// Every way running yt-dlp or ffmpeg can fail.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ToolError {
    /// The tool file does not exist where the app expected it.
    #[error("tool not found")]
    Missing {
        /// Technical detail for the expandable panel.
        detail: String,
    },
    /// The process could not be started.
    #[error("tool could not start")]
    CannotStart {
        /// Technical detail for the expandable panel.
        detail: String,
    },
    /// The tool exited with an error.
    #[error("tool failed")]
    Failed {
        /// What kind of failure it was.
        class: FailureClass,
        /// Technical detail (usually its stderr).
        detail: String,
    },
    /// The tool's output could not be understood.
    #[error("unreadable tool output")]
    BadOutput {
        /// Technical detail for the expandable panel.
        detail: String,
    },
    /// The tool did not finish in time.
    #[error("tool timed out")]
    TimedOut,
    /// A disk or pipe error while talking to the tool.
    #[error("tool i/o error")]
    Io {
        /// Technical detail for the expandable panel.
        detail: String,
    },
}

impl From<std::io::Error> for ToolError {
    fn from(error: std::io::Error) -> Self {
        Self::Io {
            detail: error.to_string(),
        }
    }
}

impl From<ToolError> for CoreError {
    fn from(error: ToolError) -> Self {
        match error {
            ToolError::Missing { detail } | ToolError::CannotStart { detail } => {
                Self::ToolMissing { detail }
            }
            ToolError::Failed { class, detail } => match class {
                FailureClass::Unavailable => Self::MediaUnavailable { detail },
                FailureClass::Network => Self::Network { detail },
                FailureClass::Unsupported => Self::UnsupportedLink { detail },
                FailureClass::Other => Self::ToolFailed { detail },
            },
            ToolError::BadOutput { detail } => Self::ToolFailed { detail },
            ToolError::TimedOut => Self::Network {
                detail: "the lookup timed out".to_owned(),
            },
            ToolError::Io { detail } => Self::Io { detail },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failure_classes_map_to_core_errors() {
        let detail = || "x".to_owned();
        let map = |class| {
            CoreError::from(ToolError::Failed {
                class,
                detail: detail(),
            })
        };
        assert!(matches!(
            map(FailureClass::Unavailable),
            CoreError::MediaUnavailable { .. }
        ));
        assert!(matches!(
            map(FailureClass::Network),
            CoreError::Network { .. }
        ));
        assert!(matches!(
            map(FailureClass::Unsupported),
            CoreError::UnsupportedLink { .. }
        ));
        assert!(matches!(
            map(FailureClass::Other),
            CoreError::ToolFailed { .. }
        ));
    }

    #[test]
    fn timeout_is_reported_as_a_network_error() {
        assert!(matches!(
            CoreError::from(ToolError::TimedOut),
            CoreError::Network { .. }
        ));
    }

    #[test]
    fn missing_or_unstartable_tool_is_reported_as_missing() {
        let missing = ToolError::Missing {
            detail: "p".to_owned(),
        };
        let cannot = ToolError::CannotStart {
            detail: "p".to_owned(),
        };
        assert!(matches!(
            CoreError::from(missing),
            CoreError::ToolMissing { .. }
        ));
        assert!(matches!(
            CoreError::from(cannot),
            CoreError::ToolMissing { .. }
        ));
    }
}
