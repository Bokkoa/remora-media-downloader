import { useState } from "react";

/** Details expander with a copy button (FR-023). Details are already redacted by Rust. */
export function ErrorDetails({ details }: { details?: string }) {
  const [copied, setCopied] = useState(false);
  if (!details) return null;

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(details);
      setCopied(true);
    } catch {
      setCopied(false);
    }
  };

  return (
    <details className="mt-2 text-sm">
      <summary className="cursor-pointer">Details</summary>
      <pre className="mt-2 max-h-40 overflow-auto whitespace-pre-wrap rounded bg-base-200 p-2">{details}</pre>
      <button type="button" className="btn btn-sm mt-2" onClick={copy}>
        {copied ? "Copied" : "Copy details"}
      </button>
    </details>
  );
}
