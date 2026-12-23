import { describe, expect, it } from "vitest";
import { initialState, reducer } from "./reducer";

describe("reducer toasts", () => {
  it("adds a toast with a fresh id", () => {
    const a = reducer(initialState, { type: "toast/show", kind: "info", message: "one" });
    const b = reducer(a, { type: "toast/show", kind: "error", message: "two" });
    expect(b.toasts.map((t) => [t.id, t.message])).toEqual([[1, "one"], [2, "two"]]);
  });

  it("dismisses only the chosen toast", () => {
    let s = reducer(initialState, { type: "toast/show", kind: "info", message: "one" });
    s = reducer(s, { type: "toast/show", kind: "info", message: "two" });
    s = reducer(s, { type: "toast/dismiss", id: 1 });
    expect(s.toasts.map((t) => t.message)).toEqual(["two"]);
  });

  it("never reuses an id after a dismiss", () => {
    let s = reducer(initialState, { type: "toast/show", kind: "info", message: "one" });
    s = reducer(s, { type: "toast/dismiss", id: 1 });
    s = reducer(s, { type: "toast/show", kind: "info", message: "two" });
    expect(s.toasts[0].id).toBe(2);
  });
});
