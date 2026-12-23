import type { ErrorCode, IpcError } from "./types";

/** Where the UI shows an error (contracts/ipc.md, Errors table). */
export type ErrorPlacement = "input" | "toast" | "preview" | "inline" | "generic";

const PLACEMENT: Record<ErrorCode, ErrorPlacement> = {
  invalid_link: "input",
  unsupported_link: "input",
  media_unavailable: "toast",
  network: "preview",
  busy: "inline",
  invalid_request: "generic",
  destination_unwritable: "inline",
  not_found: "inline",
  stalled: "inline",
  tool_missing: "generic",
  tool_failed: "generic",
  io: "generic",
  internal: "generic",
};

export function placementFor(code: ErrorCode): ErrorPlacement {
  return PLACEMENT[code];
}

const CODES = Object.keys(PLACEMENT);

/** True when `value` has the shape of an IpcError sent by Rust. */
export function isIpcError(value: unknown): value is IpcError {
  if (typeof value !== "object" || value === null) return false;
  const v = value as Record<string, unknown>;
  return (
    typeof v.code === "string" &&
    CODES.includes(v.code) &&
    typeof v.message === "string" &&
    typeof v.retryable === "boolean"
  );
}

/** Turns anything thrown by `invoke` into an IpcError. */
export function toIpcError(value: unknown): IpcError {
  if (isIpcError(value)) return value;
  const details = value instanceof Error ? value.message : typeof value === "string" ? value : undefined;
  return { code: "internal", message: "Something went wrong.", details, retryable: false };
}
