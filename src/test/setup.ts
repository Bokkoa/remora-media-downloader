// Shared test setup. Tests mock the IPC client instead of Tauri.
// Hooks (beforeEach) are not used here: vitest 5 cannot find its runner from this file.
// Tests that use matchMedia or localStorage reset them in their own beforeEach
// (see resetMedia in ./matchMedia).
import { installMatchMedia } from "./matchMedia";

installMatchMedia();
