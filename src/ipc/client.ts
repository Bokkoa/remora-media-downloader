import { invoke } from "@tauri-apps/api/core";
import { toIpcError } from "./errors";

/** Typed `invoke` wrapper: any failure becomes an `IpcError`. Command wrappers are added per story. */
export async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    throw toIpcError(error);
  }
}
