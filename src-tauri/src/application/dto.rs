use serde::{Deserialize, Serialize};

use crate::domain::entities::{Download, DownloadStatus};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDownloadInput {
    pub url: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadDto {
    pub id: String,
    pub url: String,
    pub status: &'static str,
}

impl From<Download> for DownloadDto {
    fn from(d: Download) -> Self {
        Self {
            id: d.id.to_string(),
            url: d.url,
            status: match d.status {
                DownloadStatus::Pending => "pending",
                DownloadStatus::InProgress => "inProgress",
                DownloadStatus::Completed => "completed",
                DownloadStatus::Failed => "failed",
            },
        }
    }
}
