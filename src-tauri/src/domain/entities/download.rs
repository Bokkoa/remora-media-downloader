use uuid::Uuid;

use crate::domain::errors::{DomainError, DomainResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadStatus {
    Pending,
    InProgress,
    Completed,
    Failed,
}

#[derive(Debug, Clone)]
pub struct Download {
    pub id: Uuid,
    pub url: String,
    pub status: DownloadStatus,
}

impl Download {
    pub fn new(url: impl Into<String>) -> DomainResult<Self> {
        let url = url.into().trim().to_string();
        if url.is_empty() {
            return Err(DomainError::Validation("url must not be empty".into()));
        }
        Ok(Self {
            id: Uuid::new_v4(),
            url,
            status: DownloadStatus::Pending,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_url() {
        assert!(Download::new("   ").is_err());
    }

    #[test]
    fn new_download_is_pending() {
        let d = Download::new("https://example.com/video").unwrap();
        assert_eq!(d.status, DownloadStatus::Pending);
    }
}
