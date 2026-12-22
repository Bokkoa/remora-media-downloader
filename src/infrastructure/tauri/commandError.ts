/** Shape of errors serialized by the Rust presentation layer. */
export interface CommandError {
  code: string;
  message: string;
}

export function toError(err: unknown): Error {
  if (err && typeof err === "object" && "message" in err) {
    return new Error(String((err as CommandError).message));
  }
  return new Error(String(err));
}
