// Helpers and limits for the sharing service (index.js), kept apart so tests can load them
// (a Worker's main module may only export its handler and Durable Object classes).

export const VERSION = "0.6.0";
export const PROTOCOL = 1;

// Limits, so the service can't be used as free storage. RustDo itself stays far below.
export const LIMITS = {
  body: 2 * 1024 * 1024, // bytes in one request
  changes: 2000, // items in one request
  itemBytes: 64 * 1024, // one item's sealed contents
  items: 5000, // items in one list
  listBytes: 16 * 1024 * 1024, // all of a list's contents
  perMinute: 240, // requests a minute for one list
};
export const KINDS = ["list", "task"];
export const DAY = 24 * 60 * 60 * 1000;
// A list nobody has synced for this long is removed (every device keeps its own copy).
export const UNUSED = 400 * DAY;

/** "b021 716c…" → "B021716C…" (the hub's normalize_code). */
export function normalizeCode(code) {
  return String(code ?? "").replace(/[^0-9a-zA-Z]/g, "").toUpperCase();
}

/** A list id made from a secret: 32 hex characters. */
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

