// Tests for the sharing service, against a running copy:
//   npx wrangler dev --port 8787   (in cloud/), then   npm test
// RUSTDO_SERVICE_URL picks another address.

import { test } from "node:test";
import assert from "node:assert/strict";
import { randomBytes, randomUUID } from "node:crypto";
import { isSealed, normalizeCode } from "../src/lib.js";

const BASE = process.env.RUSTDO_SERVICE_URL || "http://127.0.0.1:8787";

async function post(path, body) {
  const r = await fetch(BASE + path, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body) });
  return { status: r.status, body: await r.json() };
}

const newId = () => randomBytes(16).toString("hex");
const sealed = (text) => ({ e2e: 1, n: randomBytes(24).toString("base64"), c: Buffer.from(text).toString("base64") });
const task = (id, modified, data, deleted = false) => ({ kind: "task", id, modified, deleted, data, rev: 0 });

test("hello says it's an encrypted-only service", async () => {
  const r = await (await fetch(BASE + "/api/hello")).json();
  assert.equal(r.app, "rustdo-hub");
  assert.equal(r.e2e, true);
  assert.equal(r.accounts, true);
});

test("only encrypted lists can be shared", async () => {
  const listId = randomUUID();
  // An app from before 0.6 asks without an id: told to update.
  const old = await post("/api/share", { list_id: listId });
  assert.equal(old.status, 400);
  assert.match(old.body.error, /update RustDo/);
  const id = newId();
  const r = await post("/api/share", { list_id: listId, id });
  assert.equal(r.status, 200);
  assert.equal(r.body.id.toLowerCase(), id);
  // Asked again: fine. Someone else's list under the same id: no.
  assert.equal((await post("/api/share", { list_id: listId, id })).status, 200);
  assert.equal((await post("/api/share", { list_id: randomUUID(), id })).status, 409);
  // Readable contents are refused.
  const plain = await post("/api/sync", { code: id, since: 0, changes: [task("a", 1, { title: "Milk" })] });
  assert.equal(plain.status, 400);
  assert.match(plain.body.error, /encrypted/);
});

test("devices sync through it like through a hub", async () => {
  const listId = randomUUID();
  const id = newId();
  await post("/api/share", { list_id: listId, id });
  const list = { kind: "list", id: "whatever", modified: 1, deleted: false, data: sealed("name"), rev: 0 };
  const first = await post("/api/sync", { code: id, since: 0, changes: [list, task("a", 10, sealed("milk")), task("b", 10, sealed("eggs"))] });
  assert.equal(first.status, 200);
  assert.equal(first.body.list_id, listId);
  assert.equal(first.body.rev, 3);
  assert.ok(first.body.changes.every((i) => isSealed(i.data)));
  assert.equal(first.body.changes.find((i) => i.kind === "list").id, listId, "the list item is always this list");

  // Someone joins (the code typed in capitals with spaces) and gets everything.
  const joined = await post("/api/sync", { code: normalizeCode(id).replace(/(.{4})/g, "$1 "), since: 0, changes: [] });
  assert.equal(joined.body.changes.length, 3);

  // Only what's new since a revision.
  const next = await post("/api/sync", { code: id, since: 3, changes: [task("c", 20, sealed("bread"))] });
  assert.deepEqual(next.body.changes.map((i) => i.id), ["c"]);

  // An older edit is turned down, and the newer version sent back.
  const stale = await post("/api/sync", { code: id, since: 4, changes: [task("a", 5, sealed("old milk"))] });
  assert.equal(stale.body.rev, 4);
  assert.deepEqual(stale.body.changes.map((i) => [i.id, i.modified]), [["a", 10]]);

  // Deleting clears the contents.
  const del = await post("/api/sync", { code: id, since: 4, changes: [task("b", 30, sealed("x"), true)] });
  const b = del.body.changes.find((i) => i.id === "b");
  assert.equal(b.deleted, true);
  assert.equal(b.data, null);

  // A device ahead of the list (say it was removed and shared again) gets everything.
  const ahead = await post("/api/sync", { code: id, since: 999, changes: [] });
  assert.equal(ahead.body.changes.length, 4);
});

test("a household holds its lists' codes", async () => {
  const id = newId();
  await post("/api/share", { list_id: randomUUID(), id });
  const entry = { kind: "share", id: randomUUID(), modified: 5, deleted: false, data: sealed("code"), rev: 0 };
  const r = await post("/api/sync", { code: id, since: 0, changes: [entry] });
  assert.deepEqual(r.body.changes.map((i) => i.kind), ["share"]);
});

test("unknown and old codes aren't found", async () => {
  assert.equal((await post("/api/sync", { code: newId(), since: 0, changes: [] })).status, 404);
  assert.equal((await post("/api/sync", { code: "K7QM-2XPD", since: 0, changes: [] })).status, 404);
  assert.equal((await post("/api/account/sync", { key: "x", since: 0, changes: [] })).status, 404);
  assert.equal((await post("/api/account/sync", { key: newId(), since: 0, changes: [] })).status, 404);
});

test("limits keep it from being used as storage", async () => {
  const id = newId();
  await post("/api/share", { list_id: randomUUID(), id });
  const huge = { e2e: 1, n: "x", c: "A".repeat(70 * 1024) };
  const r = await post("/api/sync", { code: id, since: 0, changes: [task("big", 1, huge)] });
  assert.equal(r.status, 413);
  const many = Array.from({ length: 2001 }, (_, i) => task(`t${i}`, 1, sealed("x")));
  assert.equal((await post("/api/sync", { code: id, since: 0, changes: many })).status, 413);
});

test("the browser app may call it (CORS)", async () => {
  const r = await fetch(BASE + "/api/sync", { method: "OPTIONS" });
  assert.equal(r.status, 204);
  assert.equal(r.headers.get("access-control-allow-origin"), "*");
});

const item = (kind, id, modified, data, deleted = false) => ({ kind, id, modified, deleted, data, rev: 0 });

test("accounts (Sync my devices) take every kind, encrypted only", async () => {
  // An app from before 0.6.1 asks for a key: told to update.
  assert.equal((await post("/api/account/new", {})).status, 400);
  const id = newId();
  const made = await post("/api/account/new", { id });
  assert.equal(made.status, 200);
  assert.equal(made.body.id.toLowerCase(), id);
  assert.equal((await post("/api/account/new", { id })).status, 200, "asked again: fine");
  const kinds = ["list", "task", "note", "settings", "share", "image"];
  const first = await post("/api/account/sync", { key: id, since: 0, changes: kinds.map((k, i) => item(k, `${k}1`, 10 + i, sealed(k))) });
  assert.equal(first.status, 200);
  assert.equal(first.body.rev, 6);
  assert.equal(first.body.list_id, undefined);
  assert.equal(first.body.changes.length, 6);
  // Another device catches up from a revision; readable contents are refused.
  const second = await post("/api/account/sync", { key: id.toUpperCase(), since: 5, changes: [] });
  assert.deepEqual(second.body.changes.map((i) => i.kind), ["image"]);
  assert.equal((await post("/api/account/sync", { key: id, since: 6, changes: [item("note", "n2", 1, { text: "hi" })] })).status, 400);
  // An account and a list with the same id are different things.
  assert.equal((await post("/api/sync", { code: id, since: 0, changes: [] })).status, 404);
});

test("background pictures are stored in pieces and come back whole", async () => {
  const id = newId();
  await post("/api/account/new", { id });
  // About 1.4 MB of sealed contents, more than a stored row holds.
  const big = { e2e: 1, n: "nonce", c: randomBytes(1_050_000).toString("base64") };
  const r = await post("/api/account/sync", { key: id, since: 0, changes: [item("image", "bg-1", 1, big)] });
  assert.equal(r.status, 200);
  const back = await post("/api/account/sync", { key: id, since: 0, changes: [] });
  assert.equal(back.body.changes[0].data.c, big.c);
  // Replaced by a small one: the pieces go.
  await post("/api/account/sync", { key: id, since: 1, changes: [item("image", "bg-1", 2, sealed("small"))] });
  const again = await post("/api/account/sync", { key: id, since: 0, changes: [] });
  assert.equal(again.body.changes[0].data.c, sealed("small").c);
  // Too big even for a picture.
  const huge = { e2e: 1, n: "x", c: "A".repeat(4 * 1024 * 1024 + 10) };
  assert.equal((await post("/api/account/sync", { key: id, since: 0, changes: [item("image", "bg-2", 3, huge)] })).status, 413);
});

test("a list or account replaced by a new code is gone", async () => {
  const id = newId();
  await post("/api/share", { list_id: randomUUID(), id });
  await post("/api/sync", { code: id, since: 0, changes: [task("a", 1, sealed("milk"))] });
  assert.deepEqual((await post("/api/share/close", { code: id })).body, { closed: true });
  assert.equal((await post("/api/sync", { code: id, since: 0, changes: [] })).status, 404);
  const key = newId();
  await post("/api/account/new", { id: key });
  assert.deepEqual((await post("/api/account/close", { key })).body, { closed: true });
  assert.equal((await post("/api/account/sync", { key, since: 0, changes: [] })).status, 404);
  assert.deepEqual((await post("/api/share/close", { code: "nope" })).body, { closed: false });
});

/** Listens like a device with RustDo open: the revisions it hears, in order. */
function listen(query) {
  const ws = new WebSocket(`${BASE.replace("http", "ws")}/api/listen?${query}`);
  const heard = [];
  let wake = () => {};
  ws.addEventListener("message", (m) => {
    heard.push(m.data === "pong" ? "pong" : JSON.parse(m.data).rev);
    wake();
  });
  const closed = new Promise((done) => ws.addEventListener("close", (e) => done(e.code)));
  const next = async (n) => {
    const late = Date.now() + 5000;
    while (heard.length < n && Date.now() < late) {
      await Promise.race([new Promise((r) => (wake = r)), new Promise((r) => setTimeout(r, 200))]);
    }
    return heard;
  };
  return { ws, next, closed };
}

test("listeners hear at once that something changed, and nothing more", async () => {
  const id = newId();
  const listId = randomUUID();
  await post("/api/share", { id, list_id: listId });
  const a = listen(`code=${id}`);
  const b = listen(`code=${id}`);
  assert.deepEqual([await a.next(1), await b.next(1)], [[0], [0]], "where things stand");
  const sent = await post("/api/sync", { code: id, since: 0, changes: [task("t1", 5, sealed("milk"))] });
  assert.equal(sent.body.rev, 1);
  assert.deepEqual([await a.next(2), await b.next(2)], [[0, 1], [0, 1]]);
  // Only asking, and an older change that's turned down, aren't news.
  await post("/api/sync", { code: id, since: 1, changes: [] });
  await post("/api/sync", { code: id, since: 1, changes: [task("t1", 4, sealed("old"))] });
  a.ws.send("ping");
  assert.deepEqual(await a.next(3), [0, 1, "pong"]);
  // Replaced by a new code: told to stop.
  b.ws.close();
  await post("/api/share/close", { code: id });
  assert.equal(await a.closed, 4404);
});

test("accounts are listened to by their own address", async () => {
  const id = newId();
  await post("/api/account/new", { id });
  const a = listen(`key=${id}`);
  assert.deepEqual(await a.next(1), [0]);
  await post("/api/account/sync", { key: id, since: 0, changes: [{ ...task("s", 1, sealed("x")), kind: "settings" }] });
  assert.deepEqual(await a.next(2), [0, 1]);
  a.ws.close();
  // The same id as a shared list, or one nobody made: nothing there.
  for (const query of [`code=${id}`, `code=${newId()}`, "code=nope", ""]) {
    const r = listen(query);
    await r.closed;
    assert.deepEqual(await r.next(0), []);
  }
  assert.equal((await fetch(`${BASE}/api/listen?key=${id}`)).status, 426);
});
