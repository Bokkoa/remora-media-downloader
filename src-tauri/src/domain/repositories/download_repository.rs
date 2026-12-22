use crate::domain::entities::Download;
use crate::domain::errors::DomainResult;

/// Port implemented by the infrastructure layer.
pub trait DownloadRepository: Send + Sync {
    fn save(&self, download: Download) -> DomainResult<Download>;
    fn find_all(&self) -> DomainResult<Vec<Download>>;
}
