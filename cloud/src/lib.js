// Helpers and limits for the sharing service (index.js), kept apart so tests can load them
// (a Worker's main module may only export its handler and Durable Object classes).

export const VERSION = "0.7.16";
export const PROTOCOL = 1;

// Limits, so the service can't be used as free storage. RustDo itself stays far below.
export const LIMITS = {
  body: 8 * 1024 * 1024, // bytes in one request
  changes: 2000, // items in one request
  perMinute: 240, // requests a minute for one list or account
  listeners: 50, // devices listening to one list or account at once (others check every 30 s)
};

// What each kind of store takes: a shared list, or one person's account ("Sync my devices",
// RustDo 0.6.1), which also holds sticky notes, settings and background pictures.
export const STORES = {
  list: { kinds: ["list", "task", "note", "share"], itemBytes: 64 * 1024, items: 5000, bytes: 16 * 1024 * 1024 },
  account: {
    kinds: ["list", "task", "note", "settings", "share", "image"],
    itemBytes: 128 * 1024,
    // A background picture (a JPEG up to 1920 pixels, encrypted).
    imageBytes: 4 * 1024 * 1024,
    items: 20000,
    bytes: 96 * 1024 * 1024,
  },
};
// Contents longer than this are stored in pieces (a stored row is at most 2 MB).
export const PART = 512 * 1024;
export const DAY = 24 * 60 * 60 * 1000;
// A list nobody has synced for this long is removed (every device keeps its own copy).
export const UNUSED = 400 * DAY;

/** "b021 716c…" → "B021716C…" (the hub's normalize_code). */
export function normalizeCode(code) {
  return String(code ?? "").replace(/[^0-9a-zA-Z]/g, "").toUpperCase();
}

/** An id a device made from a secret (a list's or an account's): 32 hex characters. */
export function isListId(id) {
  return /^[0-9A-F]{32}$/.test(id);
}

/** Sealed contents (`{"e2e": n, "n": …, "c": …}`), or none (a deleted item). */
export function isSealed(data) {
  return (
    data === null ||
    data === undefined ||
    (typeof data === "object" &&
      !Array.isArray(data) &&
      Number.isInteger(data.e2e) &&
      typeof data.n === "string" &&
      typeof data.c === "string" &&
      Object.keys(data).length === 3)
  );
}

