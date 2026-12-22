use std::sync::Arc;

use crate::application::dto::DownloadDto;
use crate::domain::errors::DomainResult;
use crate::domain::repositories::DownloadRepository;

pub struct ListDownloadsUseCase {
    repository: Arc<dyn DownloadRepository>,
}

impl ListDownloadsUseCase {
    pub fn new(repository: Arc<dyn DownloadRepository>) -> Self {
        Self { repository }
    }

    pub fn execute(&self) -> DomainResult<Vec<DownloadDto>> {
        Ok(self
            .repository
            .find_all()?
            .into_iter()
            .map(Into::into)
            .collect())
    }
}
