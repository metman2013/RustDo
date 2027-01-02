// RustDo sharing service (hub.rustdo.app): the RustDo Hub's sync on Cloudflare Workers,
// end-to-end encrypted: shared lists (RustDo 0.6) and "Sync my devices" accounts (0.6.1).
//
// Each shared list and each account is a Durable Object, named by the id a device made
// from its secret (the share code or the sync key, see src/e2e.rs in the app). The service
// never sees the secret and only stores sealed contents: it refuses anything readable. It runs the same merge as the
// self-hosted hub (hub/src/store.rs): the newest change of each item wins, and a device
// gets what changed since the revision it has.

import { DurableObject } from "cloudflare:workers";
import { DAY, LIMITS, PART, PROTOCOL, STORES, UNUSED, VERSION, isListId, isSealed, normalizeCode } from "./lib.js";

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

/** Per address (Cloudflare's rate limiter, see wrangler.toml): a family's devices stay well
 *  below; someone making lists or guessing codes by the thousand doesn't. */
async function tooMany(request, env, path) {
  if (!env.BY_ADDRESS) return false;
  const ip = request.headers.get("CF-Connecting-IP") || "unknown";
  const { success } = await env.BY_ADDRESS.limit({ key: `${path}:${ip}` });
  return !success;
}

const STATUS_PAGE = `<!doctype html><meta charset="utf-8"><meta name="viewport" content="width=device-width">
<title>RustDo sharing</title>
<body style="font-family:system-ui,sans-serif;max-width:36rem;margin:3rem auto;padding:0 1rem;line-height:1.5">
<h1>RustDo sharing</h1>
<p>This service keeps RustDo's shared lists and synced devices up to date. Everything is encrypted on your
devices before it's sent: the service can't read your lists, tasks or notes, only see that something changed.</p>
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
      return json(200, { app: "rustdo-hub", version: VERSION, protocol: PROTOCOL, accounts: true, e2e: true, service: true });
    }
    // Instant sync (RustDo 0.8): a device with RustDo open listens here and hears that
    // something changed, never what. It then syncs as always.
    if (request.method === "GET" && path === "/api/listen") {
      if (request.headers.get("Upgrade")?.toLowerCase() !== "websocket") return error(426, "this address takes WebSocket connections");
      if (await tooMany(request, env, path)) return error(429, "too many requests: try again in a minute");
      const key = url.searchParams.get("key");
      const id = normalizeCode(key ?? url.searchParams.get("code"));
      if (!isListId(id)) return error(404, "not found");
      return env.LISTS.get(env.LISTS.idFromName(key !== null ? `account:${id}` : id)).fetch(request);
    }
    if (request.method !== "POST") return error(404, "not found");
    const routes = ["/api/share", "/api/sync", "/api/account/new", "/api/account/sync", "/api/share/close", "/api/account/close"];
    if (!routes.includes(path)) return error(404, "not found");
    if (await tooMany(request, env, path)) return error(429, "too many requests: try again in a minute");

    let body;
    try {
      body = await readJson(request);
    } catch {
      return error(400, "bad request");
    }
    const account = path.startsWith("/api/account/");
    const creating = path === "/api/share" || path === "/api/account/new";
    const id = normalizeCode(creating ? body?.id : account ? body?.key : body?.code);
    // A new code or sync key replaced it (RustDo 0.6.2): everything under the old one goes.
    if (path === "/api/share/close" || path === "/api/account/close") {
      if (!isListId(id)) return json(200, { closed: false });
      const stub = env.LISTS.get(env.LISTS.idFromName(account ? `account:${id}` : id));
      return json(200, { closed: await stub.close() });
    }
    if (!isListId(id)) {
      if (creating) return error(400, "RustDo sharing only takes encrypted data: update RustDo to 0.6.1 or later.");
      return account
        ? error(404, "RustDo sharing doesn't know that sync key. Check the key, or turn on sync again.")
        : error(404, "No shared list has that code. Check the code, or ask for a new one.");
    }
    // Lists and accounts never share a store, even with the same id.
    const stub = env.LISTS.get(env.LISTS.idFromName(account ? `account:${id}` : id));
    if (path === "/api/share") {
      const listId = String(body.list_id ?? "").trim();
      if (!listId || listId.length > 64) return error(400, "bad list id");
      const r = await stub.share(listId);
      return r.ok ? json(200, { code: id, id }) : error(r.status, r.error);
    }
    if (path === "/api/account/new") {
      const r = await stub.newAccount();
      return r.ok ? json(200, { key: id, id }) : error(r.status, r.error);
    }
    const since = Number(body.since) || 0;
    const changes = Array.isArray(body.changes) ? body.changes : [];
    const r = account ? await stub.accountSync(since, changes) : await stub.sync(since, changes);
    return r.ok ? json(200, r.value) : error(r.status, r.error);
  },
};

const NOT_FOUND = { ok: false, status: 404, error: "No shared list has that code. Check the code, or ask for a new one." };
const NO_ACCOUNT = { ok: false, status: 404, error: "RustDo sharing doesn't know that sync key. Check the key, or turn on sync again." };
const BUSY = { ok: false, status: 429, error: "too many requests: try again in a minute" };

/**
 * One shared list or one account: its items in SQLite, the same merge as the self-hosted
 * hub. (Named SharedList since 0.6.0, when it only held lists.)
 */
export class SharedList extends DurableObject {
  constructor(ctx, env) {
    super(ctx, env);
    this.sql = ctx.storage.sql;
    this.setup();
    // Requests in the current minute (kept in memory: a rough guard is enough).
    this.window = { start: 0, count: 0 };
    // Listeners check the line now and then; answered without waking this object.
    ctx.setWebSocketAutoResponse(new WebSocketRequestResponsePair("ping", "pong"));
  }

  /** A device starts listening (the only request that comes straight through here). The
   *  sockets sleep with this object, so a quiet list costs nothing. */
  async fetch() {
    if (this.meta("store") === null && this.meta("list_id") === null) return error(404, "not found");
    if (this.throttled() || this.ctx.getWebSockets().length >= LIMITS.listeners) return error(429, BUSY.error);
    const { 0: client, 1: server } = new WebSocketPair();
    this.ctx.acceptWebSocket(server);
    // Where things stand, for what changed while it wasn't listening.
    server.send(JSON.stringify({ rev: Number(this.meta("rev") || 0) }));
    return new Response(null, { status: 101, webSocket: client });
  }

  /** Listeners have nothing to say. */
  webSocketMessage() {}

  webSocketClose(ws) {
    try {
      ws.close();
    } catch {
      // Gone already.
    }
  }

  /** Tells every listener the newest revision. */
  announce(rev) {
    const message = JSON.stringify({ rev });
    for (const ws of this.ctx.getWebSockets()) {
      try {
        ws.send(message);
      } catch {
        // It went away; it gets the revision when it listens again.
      }
    }
  }

  /** The tables (again after everything was deleted: this object may answer more requests). */
  setup() {
    this.sql.exec(`CREATE TABLE IF NOT EXISTS meta (k TEXT PRIMARY KEY, v TEXT NOT NULL)`);
    this.sql.exec(`CREATE TABLE IF NOT EXISTS items (
      key TEXT PRIMARY KEY, kind TEXT NOT NULL, id TEXT NOT NULL, modified INTEGER NOT NULL,
      deleted INTEGER NOT NULL, data TEXT, rev INTEGER NOT NULL)`);
    this.sql.exec(`CREATE INDEX IF NOT EXISTS items_rev ON items (rev)`);
    // Big contents (background pictures) in pieces; `size` is the whole length.
    this.sql.exec(`CREATE TABLE IF NOT EXISTS parts (key TEXT NOT NULL, n INTEGER NOT NULL, part TEXT NOT NULL, PRIMARY KEY (key, n))`);
    const columns = this.sql.exec("PRAGMA table_info(items)").toArray().map((c) => c.name);
    if (!columns.includes("size")) this.sql.exec("ALTER TABLE items ADD COLUMN size INTEGER NOT NULL DEFAULT 0");
    if (!columns.includes("parts")) this.sql.exec("ALTER TABLE items ADD COLUMN parts INTEGER NOT NULL DEFAULT 0");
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

  /** Marks it as used, and has it removed after a long time unused (once a day). */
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
      this.setup();
    } else {
      await this.ctx.storage.setAlarm(last + UNUSED);
    }
  }

  async share(listId) {
    if (this.throttled()) return BUSY;
    const existing = this.meta("list_id");
    if (existing !== null && existing !== listId) return { ok: false, status: 409, error: "that id is taken" };
    if (existing === null) {
      this.setMeta("store", "list");
      this.setMeta("list_id", listId);
      this.setMeta("rev", 0);
    }
    await this.used();
    return { ok: true };
  }

  /** Deletes everything here (the list or account was replaced). */
  async close() {
    const existed = this.meta("store") !== null || this.meta("list_id") !== null;
    await this.ctx.storage.deleteAlarm();
    await this.ctx.storage.deleteAll();
    this.setup();
    for (const ws of this.ctx.getWebSockets()) ws.close(4404, "gone");
    return existed;
  }

  async newAccount() {
    if (this.throttled()) return BUSY;
    // Asked again (the answer got lost on the way): the same account, fine.
    if (this.meta("store") === null) {
      this.setMeta("store", "account");
      this.setMeta("rev", 0);
    }
    await this.used();
    return { ok: true };
  }

  async sync(since, changes) {
    const listId = this.meta("list_id");
    if (listId === null) return NOT_FOUND;
    return this.merge(STORES.list, since, changes, listId);
  }

  async accountSync(since, changes) {
    if (this.meta("store") !== "account") return NO_ACCOUNT;
    return this.merge(STORES.account, since, changes, null);
  }

  /** An item's contents, put back together from its pieces if it has them. */
  contents(row) {
    if (!row.parts) return row.data;
    return this.sql
      .exec("SELECT part FROM parts WHERE key = ? ORDER BY n", row.key)
      .toArray()
      .map((p) => p.part)
      .join("");
  }

  async merge(store, since, changes, listId) {
    if (this.throttled()) return BUSY;
    if (changes.length > LIMITS.changes) return { ok: false, status: 413, error: "too many changes at once" };
    let rev = Number(this.meta("rev") || 0);
    const before = rev;
    // A device that's ahead (it was removed and made again) gets everything.
    if (since > rev) since = 0;

    const stats = this.sql.exec("SELECT COUNT(*) AS n, COALESCE(SUM(size), 0) AS bytes FROM items").one();
    let count = stats.n;
    let bytes = stats.bytes;
    const turnedDown = new Set();
    for (const c of changes) {
      if (!c || !store.kinds.includes(c.kind) || typeof c.id !== "string" || !c.id || c.id.length > 64) continue;
      const item = {
        kind: c.kind,
        // A shared list's list item always describes that list, whatever id was sent.
        id: listId !== null && c.kind === "list" ? listId : c.id,
        modified: Number(c.modified) || 0,
        deleted: Boolean(c.deleted),
        data: c.deleted ? null : (c.data ?? null),
      };
      if (!isSealed(item.data)) {
        return { ok: false, status: 400, error: "RustDo sharing only takes encrypted data: update RustDo to 0.6.1 or later." };
      }
      const data = item.data === null ? null : JSON.stringify(item.data);
      const max = item.kind === "image" && store.imageBytes ? store.imageBytes : store.itemBytes;
      if (data !== null && data.length > max) return { ok: false, status: 413, error: "an item is too big" };
      const key = `${item.kind}:${item.id}`;
      const old = this.sql.exec("SELECT modified, size FROM items WHERE key = ?", key).toArray()[0];
      if (old && old.modified > item.modified) {
        turnedDown.add(key);
        continue;
      }
      const size = data?.length || 0;
      const newCount = count + (old ? 0 : 1);
      const newBytes = bytes - (old?.size || 0) + size;
      if (newCount > store.items) return { ok: false, status: 413, error: "too many items" };
      if (newBytes > store.bytes) return { ok: false, status: 413, error: "too much data" };
      count = newCount;
      bytes = newBytes;
      rev += 1;
      this.sql.exec("DELETE FROM parts WHERE key = ?", key);
      let stored = data;
      let parts = 0;
      if (data !== null && data.length > PART) {
        stored = null;
        for (let at = 0; at < data.length; at += PART) {
          this.sql.exec("INSERT INTO parts (key, n, part) VALUES (?, ?, ?)", key, parts, data.slice(at, at + PART));
          parts += 1;
        }
      }
      this.sql.exec(
        `INSERT INTO items (key, kind, id, modified, deleted, data, rev, size, parts) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT(key) DO UPDATE SET modified = excluded.modified, deleted = excluded.deleted,
           data = excluded.data, rev = excluded.rev, size = excluded.size, parts = excluded.parts`,
        key, item.kind, item.id, item.modified, item.deleted ? 1 : 0, stored, rev, size, parts,
      );
    }
    if (rev !== before) {
      this.setMeta("rev", rev);
      this.announce(rev);
    }
    await this.used();

    const out = [];
    const sent = new Set();
    const push = (r) => {
      sent.add(r.key);
      const data = this.contents(r);
      out.push({ kind: r.kind, id: r.id, modified: r.modified, deleted: r.deleted === 1, data: data === null ? null : JSON.parse(data), rev: r.rev });
    };
    const columns = "key, kind, id, modified, deleted, data, rev, parts";
    for (const r of this.sql.exec(`SELECT ${columns} FROM items WHERE rev > ? ORDER BY rev`, since)) push(r);
    for (const key of turnedDown) {
      if (sent.has(key)) continue;
      const r = this.sql.exec(`SELECT ${columns} FROM items WHERE key = ?`, key).toArray()[0];
      if (r) push(r);
    }
    const value = listId !== null ? { list_id: listId, rev, changes: out } : { rev, changes: out };
    return { ok: true, value };
  }
}
