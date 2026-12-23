import { beforeEach, describe, expect, it, vi } from "vitest";

// A plain function, not vi.fn(): vitest's call tracking reports rejected results as unhandled errors.
let impl: (command: string, args?: unknown) => Promise<unknown> = () => Promise.resolve(undefined);
const calls: unknown[][] = [];
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (...args: unknown[]) => {
    calls.push(args);
    return impl(args[0] as string, args[1]);
  },
}));

import { call } from "./client";
import { placementFor, toIpcError } from "./errors";

/** Returns what `promise` rejected with (plain objects as rejections confuse `.rejects`). */
async function failure(promise: Promise<unknown>): Promise<unknown> {
  try {
    await promise;
  } catch (error) {
    return error;
  }
  throw new Error("expected the promise to reject");
}

describe("call", () => {
  beforeEach(() => {
    calls.length = 0;
  });

  it("returns the value from invoke", async () => {
    impl = () => Promise.resolve({ destination: "C:\\x" });
    await expect(call("get_settings")).resolves.toEqual({ destination: "C:\\x" });
    expect(calls).toEqual([["get_settings", undefined]]);
  });

  it("passes an IpcError through unchanged", async () => {
    const err = { code: "busy", message: "A download is running.", retryable: false };
    impl = () => Promise.reject(err);
    expect(await failure(call("start_download"))).toEqual(err);
  });

  it("wraps a string failure as an internal error", async () => {
    impl = () => Promise.reject("boom");
    expect(await failure(call("x"))).toMatchObject({ code: "internal", details: "boom", retryable: false });
  });

  it("wraps an unknown object as an internal error", () => {
    expect(toIpcError({ code: "weird" }).code).toBe("internal");
  });
});

describe("placementFor", () => {
  it("maps codes to the documented places", () => {
    expect(placementFor("invalid_link")).toBe("input");
    expect(placementFor("media_unavailable")).toBe("toast");
    expect(placementFor("network")).toBe("preview");
    expect(placementFor("tool_failed")).toBe("generic");
  });
});
