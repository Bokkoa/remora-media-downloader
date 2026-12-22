export type DownloadStatus = "pending" | "inProgress" | "completed" | "failed";

export interface Download {
  id: string;
  url: string;
  status: DownloadStatus;
}
