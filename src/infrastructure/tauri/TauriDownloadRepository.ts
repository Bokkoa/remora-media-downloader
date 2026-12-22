import { invoke } from "@tauri-apps/api/core";
import type { Download } from "@/domain/entities/Download";
import type { DownloadRepository } from "@/domain/repositories/DownloadRepository";
import { toError } from "./commandError";

export class TauriDownloadRepository implements DownloadRepository {
  async create(url: string): Promise<Download> {
    try {
      return await invoke<Download>("create_download", { input: { url } });
    } catch (e) {
      throw toError(e);
    }
  }

  async list(): Promise<Download[]> {
    try {
      return await invoke<Download[]>("list_downloads");
    } catch (e) {
      throw toError(e);
    }
  }
}
