import { useState, type FormEvent } from "react";

export function DownloadForm({ onSubmit }: { onSubmit: (url: string) => void }) {
  const [url, setUrl] = useState("");

  const handleSubmit = (e: FormEvent) => {
    e.preventDefault();
    onSubmit(url);
    setUrl("");
  };

  return (
    <form className="row" onSubmit={handleSubmit}>
      <input
        value={url}
        onChange={(e) => setUrl(e.currentTarget.value)}
        placeholder="Paste a media URL..."
      />
      <button type="submit">Add</button>
    </form>
  );
}
