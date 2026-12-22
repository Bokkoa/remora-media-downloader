import type { Download } from "@/domain/entities/Download";

export function DownloadList({ items }: { items: Download[] }) {
  if (items.length === 0) return <p className="muted">No downloads yet.</p>;

  return (
    <ul className="list">
      {items.map((d) => (
        <li key={d.id}>
          <span className="url">{d.url}</span>
          <span className="status">{d.status}</span>
        </li>
      ))}
    </ul>
  );
}
