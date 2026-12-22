import type { Download } from "@/domain/entities/Download";
import type { DownloadRepository } from "@/domain/repositories/DownloadRepository";

export class ListDownloads {
  constructor(private readonly repository: DownloadRepository) {}

  execute(): Promise<Download[]> {
    return this.repository.list();
  }
}
