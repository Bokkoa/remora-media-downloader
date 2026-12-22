use std::sync::RwLock;

use crate::domain::entities::Download;
use crate::domain::errors::{DomainError, DomainResult};
use crate::domain::repositories::DownloadRepository;

#[derive(Default)]
pub struct InMemoryDownloadRepository {
    items: RwLock<Vec<Download>>,
}

impl InMemoryDownloadRepository {
    pub fn new() -> Self {
        Self::default()
    }
}

impl DownloadRepository for InMemoryDownloadRepository {
    fn save(&self, download: Download) -> DomainResult<Download> {
        let mut items = self
            .items
            .write()
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        items.push(download.clone());
        Ok(download)
    }

    fn find_all(&self) -> DomainResult<Vec<Download>> {
        let items = self
            .items
            .read()
            .map_err(|e| DomainError::Repository(e.to_string()))?;
        Ok(items.clone())
    }
}
