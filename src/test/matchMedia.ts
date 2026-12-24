// A controllable window.matchMedia for tests (jsdom has none).
// Tests call setMedia(query, matches) to change a query; registered listeners fire on change.

type Listener = (event: MediaQueryListEvent) => void;

const matches = new Map<string, boolean>();
const listeners = new Map<string, Set<Listener>>();

/** Sets whether `query` matches and notifies its listeners if the value changed. */
export function setMedia(query: string, value: boolean): void {
  const before = matches.get(query) ?? false;
  matches.set(query, value);
  if (before === value) return;
  for (const listener of listeners.get(query) ?? []) {
    listener({ matches: value, media: query } as MediaQueryListEvent);
  }
}

/** Forgets every query and listener. Called before each test. */
export function resetMedia(): void {
  matches.clear();
  listeners.clear();
}

function matchMediaStub(query: string): MediaQueryList {
  const set = listeners.get(query) ?? new Set<Listener>();
  listeners.set(query, set);
  return {
    get matches() {
      return matches.get(query) ?? false;
    },
    media: query,
    onchange: null,
    addEventListener: (_type: string, listener: Listener) => set.add(listener),
    removeEventListener: (_type: string, listener: Listener) => set.delete(listener),
    addListener: (listener: Listener) => set.add(listener),
    removeListener: (listener: Listener) => set.delete(listener),
    dispatchEvent: () => false,
  } as MediaQueryList;
}

/** Installs the stub on window. */
export function installMatchMedia(): void {
  Object.defineProperty(window, "matchMedia", { configurable: true, writable: true, value: matchMediaStub });
}
