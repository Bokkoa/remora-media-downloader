import type { ReactNode } from "react";

/** Names of the inline icons. Hand-written SVG, no icon library (plan R5). */
export type IconName =
  | "download"
  | "history"
  | "settings"
  | "collapse"
  | "expand"
  | "sun"
  | "moon"
  | "info"
  | "empty-box";

const PATHS: Record<IconName, ReactNode> = {
  download: <path d="M12 3v12m0 0-4-4m4 4 4-4M4 19h16" />,
  history: <path d="M4 12a8 8 0 1 0 3-6.2M4 4v4h4M12 8v4l3 2" />,
  settings: (
    <>
      <circle cx="12" cy="12" r="3" />
      <path d="M12 2v3m0 14v3M2 12h3m14 0h3M5 5l2 2m10 10 2 2M19 5l-2 2M7 17l-2 2" />
    </>
  ),
  collapse: <path d="M15 5l-7 7 7 7M20 4v16" />,
  expand: <path d="M9 5l7 7-7 7M4 4v16" />,
  sun: (
    <>
      <circle cx="12" cy="12" r="4" />
      <path d="M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5M17.5 17.5 19 19M19 5l-1.5 1.5M6.5 17.5 5 19" />
    </>
  ),
  moon: <path d="M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5Z" />,
  info: (
    <>
      <circle cx="12" cy="12" r="9" />
      <path d="M12 11v6M12 7.5v.01" />
    </>
  ),
  "empty-box": <path d="M3 8l9-5 9 5v8l-9 5-9-5V8Zm0 0 9 5 9-5M12 13v8" />,
};

/** A decorative icon: hidden from assistive technology, always paired with text. */
export function Icon({ name, size = 20 }: { name: IconName; size?: number }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      focusable="false"
    >
      {PATHS[name]}
    </svg>
  );
}
