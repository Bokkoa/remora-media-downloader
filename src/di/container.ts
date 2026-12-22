import { CreateDownload } from "@/application/useCases/CreateDownload";
import { ListDownloads } from "@/application/useCases/ListDownloads";
import { TauriDownloadRepository } from "@/infrastructure/tauri/TauriDownloadRepository";

/** Composition root: the only place that knows concrete implementations. */
const downloadRepository = new TauriDownloadRepository();

export const container = {
  createDownload: new CreateDownload(downloadRepository),
  listDownloads: new ListDownloads(downloadRepository),
} as const;

export type Container = typeof container;
