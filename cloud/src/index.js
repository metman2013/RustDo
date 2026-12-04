// RustDo sharing service (hub.rustdo.app): the RustDo Hub's shared-list sync on
// Cloudflare Workers, for lists shared end-to-end encrypted (RustDo 0.6).
//
// Each shared list is a Durable Object, named by the list id a device made from the
// list's secret (see src/e2e.rs in the app). The service never sees the secret and only
// stores sealed contents: it refuses anything readable. It runs the same merge as the
// self-hosted hub (hub/src/store.rs): the newest change of each item wins, and a device
// gets what changed since the revision it has.

import { DurableObject } from "cloudflare:workers";
import { DAY, KINDS, LIMITS, PROTOCOL, UNUSED, VERSION, isListId, isSealed, normalizeCode } from "./lib.js";

const CORS = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Methods": "GET, POST, OPTIONS",
  "Access-Control-Allow-Headers": "Content-Type",
  "Access-Control-Max-Age": "86400",
};

function json(status, value) {
  return new Response(JSON.stringify(value), {
    status,
    headers: { "Content-Type": "application/json", ...CORS },
  });
}

function error(status, message) {
  return json(status, { error: message });
}

async function readJson(request) {
  const length = Number(request.headers.get("Content-Length") || 0);
  if (length > LIMITS.body) throw new Error("too big");
  const text = await request.text();
  if (text.length > LIMITS.body) throw new Error("too big");
  return JSON.parse(text);
}

const STATUS_PAGE = `<!doctype html><meta charset="utf-8"><meta name="viewport" content="width=device-width">
<title>RustDo sharing</title>
<body style="font-family:system-ui,sans-serif;max-width:36rem;margin:3rem auto;padding:0 1rem;line-height:1.5">
<h1>RustDo sharing</h1>
<p>This service keeps RustDo's shared lists in sync. Lists are encrypted on your devices before they're sent:
the service can't read their names or tasks, only see that something changed.</p>
<p><a href="https://rustdo.app">RustDo</a> · version ${VERSION}</p>`;

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    const path = url.pathname;
    if (request.method === "OPTIONS") return new Response(null, { status: 204, headers: CORS });
    if (request.method === "GET" && path === "/") {
      return new Response(STATUS_PAGE, { headers: { "Content-Type": "text/html; charset=utf-8" } });
    }
    if (request.method === "GET" && path === "/api/hello") {
      return json(200, { app: "rustdo-hub", version: VERSION, protocol: PROTOCOL, accounts: false, e2e: true, service: true });
    }
    if (request.method !== "POST") return error(404, "not found");
    if (path === "/api/account/new" || path === "/api/account/sync") {
      return error(404, "Sync my devices isn't on RustDo sharing yet: use your own RustDo Hub for it.");
    }
    if (path !== "/api/share" && path !== "/api/sync") return error(404, "not found");
    // Per address (Cloudflare's rate limiter, see wrangler.toml): a family's devices stay
    // well below; someone making lists or guessing codes by the thousand doesn't.
    if (env.BY_ADDRESS) {
      const ip = request.headers.get("CF-Connecting-IP") || "unknown";
      const { success } = await env.BY_ADDRESS.limit({ key: `${path}:${ip}` });
      if (!success) return error(429, "too many requests: try again in a minute");
    }

    let body;
    try {
      body = await readJson(request);
    } catch {
      return error(400, "bad request");
    }
    const id = normalizeCode(path === "/api/share" ? body?.id : body?.code);
    if (!isListId(id)) {
      return path === "/api/share"
        ? error(400, "RustDo sharing only takes encrypted lists: update RustDo to 0.6 or later.")
        : error(404, "No shared list has that code. Check the code, or ask for a new one.");
    }
    const stub = env.LISTS.get(env.LISTS.idFromName(id));
    if (path === "/api/share") {
      const listId = String(body.list_id ?? "").trim();
      if (!listId || listId.length > 64) return error(400, "bad list id");
      const r = await stub.share(listId);
      return r.ok ? json(200, { code: id, id }) : error(r.status, r.error);
    }
    const r = await stub.sync(Number(body.since) || 0, Array.isArray(body.changes) ? body.changes : []);
    return r.ok ? json(200, r.value) : error(r.status, r.error);
  },
};

/** One shared list: its items in SQLite, the same merge as the self-hosted hub. */
export class SharedList extends DurableObject {
  constructor(ctx, env) {
    super(ctx, env);
    this.sql = ctx.storage.sql;
    this.sql.exec(`CREATE TABLE IF NOT EXISTS meta (k TEXT PRIMARY KEY, v TEXT NOT NULL)`);
    this.sql.exec(`CREATE TABLE IF NOT EXISTS items (
      key TEXT PRIMARY KEY, kind TEXT NOT NULL, id TEXT NOT NULL, modified INTEGER NOT NULL,
      deleted INTEGER NOT NULL, data TEXT, rev INTEGER NOT NULL)`);
    this.sql.exec(`CREATE INDEX IF NOT EXISTS items_rev ON items (rev)`);
    // Requests in the current minute (kept in memory: a rough guard is enough).
    this.window = { start: 0, count: 0 };
  }

  meta(k) {
    const row = this.sql.exec("SELECT v FROM meta WHERE k = ?", k).toArray()[0];
    return row ? row.v : null;
  }

  setMeta(k, v) {
    this.sql.exec("INSERT INTO meta (k, v) VALUES (?, ?) ON CONFLICT(k) DO UPDATE SET v = excluded.v", k, String(v));
  }

  throttled() {
    const now = Date.now();
    if (now - this.window.start > 60_000) this.window = { start: now, count: 0 };
    this.window.count += 1;
    return this.window.count > LIMITS.perMinute;
  }

  /** Marks the list as used, and has it removed after a long time unused (once a day). */
  async used() {
    const now = Date.now();
    const last = Number(this.meta("used") || 0);
    if (now - last > DAY) {
      this.setMeta("used", now);
      await this.ctx.storage.setAlarm(now + UNUSED);
    }
  }

  async alarm() {
    const last = Number(this.meta("used") || 0);
    if (Date.now() - last >= UNUSED - DAY) {
      await this.ctx.storage.deleteAll();
    } else {
      await this.ctx.storage.setAlarm(last + UNUSED);
    }
  }

  async share(listId) {
    if (this.throttled()) return { ok: false, status: 429, error: "too many requests: try again in a minute" };
    const existing = this.meta("list_id");
    if (existing !== null && existing !== listId) return { ok: false, status: 409, error: "that id is taken" };
    if (existing === null) {
      this.setMeta("list_id", listId);
      this.setMeta("rev", 0);
    }
    await this.used();
    return { ok: true };
  }

  async sync(since, changes) {
    const listId = this.meta("list_id");
    if (listId === null) {
      return { ok: false, status: 404, error: "No shared list has that code. Check the code, or ask for a new one." };
    }
    if (this.throttled()) return { ok: false, status: 429, error: "too many requests: try again in a minute" };
    if (changes.length > LIMITS.changes) return { ok: false, status: 413, error: "too many changes at once" };
    let rev = Number(this.meta("rev") || 0);
    // A device that's ahead of the list (it was removed and shared again) gets everything.
    if (since > rev) since = 0;

    const stats = this.sql.exec("SELECT COUNT(*) AS n, COALESCE(SUM(LENGTH(data)), 0) AS bytes FROM items").one();
    let count = stats.n;
    let bytes = stats.bytes;
    const turnedDown = new Set();
    for (const c of changes) {
      if (!c || !KINDS.includes(c.kind) || typeof c.id !== "string" || !c.id || c.id.length > 64) continue;
      const item = {
        kind: c.kind,
        // The list item always describes this list, whatever id the device sent.
        id: c.kind === "list" ? listId : c.id,
        modified: Number(c.modified) || 0,
        deleted: Boolean(c.deleted),
        data: c.deleted ? null : (c.data ?? null),
      };
      if (!isSealed(item.data)) {
        return { ok: false, status: 400, error: "RustDo sharing only takes encrypted lists: update RustDo to 0.6 or later." };
      }
      const data = item.data === null ? null : JSON.stringify(item.data);
      if (data !== null && data.length > LIMITS.itemBytes) return { ok: false, status: 413, error: "an item is too big" };
      const key = `${item.kind}:${item.id}`;
      const old = this.sql.exec("SELECT modified, LENGTH(data) AS len FROM items WHERE key = ?", key).toArray()[0];
      if (old && old.modified > item.modified) {
        turnedDown.add(key);
        continue;
      }
      const newCount = count + (old ? 0 : 1);
      const newBytes = bytes - (old?.len || 0) + (data?.length || 0);
      if (newCount > LIMITS.items) return { ok: false, status: 413, error: "this list has too many items" };
      if (newBytes > LIMITS.listBytes) return { ok: false, status: 413, error: "this list is too big" };
      count = newCount;
      bytes = newBytes;
      rev += 1;
      this.sql.exec(
        `INSERT INTO items (key, kind, id, modified, deleted, data, rev) VALUES (?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT(key) DO UPDATE SET modified = excluded.modified, deleted = excluded.deleted,
           data = excluded.data, rev = excluded.rev`,
        key, item.kind, item.id, item.modified, item.deleted ? 1 : 0, data, rev,
      );
    }
    this.setMeta("rev", rev);
    await this.used();

    const out = [];
    const rows = this.sql.exec("SELECT key, kind, id, modified, deleted, data, rev FROM items WHERE rev > ? ORDER BY rev", since);
    const sent = new Set();
    const push = (r) => {
      sent.add(r.key);
      out.push({ kind: r.kind, id: r.id, modified: r.modified, deleted: r.deleted === 1, data: r.data === null ? null : JSON.parse(r.data), rev: r.rev });
    };
    for (const r of rows) push(r);
    for (const key of turnedDown) {
      if (sent.has(key)) continue;
      const r = this.sql.exec("SELECT key, kind, id, modified, deleted, data, rev FROM items WHERE key = ?", key).toArray()[0];
      if (r) push(r);
    }
    return { ok: true, value: { list_id: listId, rev, changes: out } };
  }
}
