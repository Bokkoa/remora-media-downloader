import type { Download } from "@/domain/entities/Download";

/** Port implemented by the infrastructure layer. */
export interface DownloadRepository {
  create(url: string): Promise<Download>;
  list(): Promise<Download[]>;
}
