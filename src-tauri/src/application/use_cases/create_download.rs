use std::sync::Arc;

use crate::application::dto::{CreateDownloadInput, DownloadDto};
use crate::domain::entities::Download;
use crate::domain::errors::DomainResult;
use crate::domain::repositories::DownloadRepository;

pub struct CreateDownloadUseCase {
    repository: Arc<dyn DownloadRepository>,
}

impl CreateDownloadUseCase {
    pub fn new(repository: Arc<dyn DownloadRepository>) -> Self {
        Self { repository }
    }

    pub fn execute(&self, input: CreateDownloadInput) -> DomainResult<DownloadDto> {
        let download = Download::new(input.url)?;
        self.repository.save(download).map(Into::into)
    }
}
