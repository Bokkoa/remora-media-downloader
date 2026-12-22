import type { Download } from "@/domain/entities/Download";
import type { DownloadRepository } from "@/domain/repositories/DownloadRepository";

export class CreateDownload {
  constructor(private readonly repository: DownloadRepository) {}

  execute(url: string): Promise<Download> {
    const trimmed = url.trim();
    if (!trimmed) return Promise.reject(new Error("URL is required"));
    return this.repository.create(trimmed);
  }
}
