import { DownloadForm } from "@/presentation/components/DownloadForm";
import { DownloadList } from "@/presentation/components/DownloadList";
import { useDownloads } from "@/presentation/hooks/useDownloads";

export function HomePage() {
  const { downloads, error, add } = useDownloads();

  return (
    <main className="container">
      <h1>Media Downloader</h1>
      <DownloadForm onSubmit={add} />
      {error && <p className="error">{error}</p>}
      <DownloadList items={downloads} />
    </main>
  );
}
