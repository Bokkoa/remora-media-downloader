import { useCallback, useEffect, useState } from "react";
import type { Download } from "@/domain/entities/Download";
import { useContainer } from "@/di/ContainerContext";

export function useDownloads() {
  const { createDownload, listDownloads } = useContainer();
  const [downloads, setDownloads] = useState<Download[]>([]);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      setDownloads(await listDownloads.execute());
      setError(null);
    } catch (e) {
      setError((e as Error).message);
    }
  }, [listDownloads]);

  const add = useCallback(
    async (url: string) => {
      try {
        await createDownload.execute(url);
        await refresh();
      } catch (e) {
        setError((e as Error).message);
      }
    },
    [createDownload, refresh],
  );

  useEffect(() => {
    void refresh();
  }, [refresh]);

  return { downloads, error, add };
}
