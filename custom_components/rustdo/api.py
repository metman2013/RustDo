"""Talks to a RustDo Hub the way a RustDo device does.

The integration joins "Sync my devices" with the person's sync key, so it sees their lists
and tasks, and it follows the family-shared lists they're in through each list's share code.
Changes go to the hub as items with a timestamp; the newest edit of an item wins, as between
RustDo's own devices. Nothing here depends on Home Assistant, so it can be tested alone.
"""

from __future__ import annotations

import calendar
import time
import uuid
from dataclasses import dataclass, field
from datetime import date, datetime, timedelta
from typing import Any

import aiohttp

from . import e2e


class HubError(Exception):
    """The hub couldn't be reached or refused the request."""


class BadKey(HubError):
    """The hub doesn't know this sync key."""


def normalize_hub(text: str) -> str | None:
    """What people type (`192.168.1.20`, `nas.local:7979`, `https://todo.example.com/`)."""
    s = text.strip().rstrip("/")
    if not s or any(c.isspace() for c in s):
        return None
    if not s.startswith(("http://", "https://")):
        s = "http://" + s
    rest = s.split("://", 1)[1]
    if ":" not in rest and s.startswith("http://"):
        s += ":7979"
    return s


def normalize_key(text: str) -> str | None:
    """"abcde fghjk…" → "ABCDE-FGHJK-MNPQR-STUVW", and an encrypted account's 24-character
    key (RustDo 0.6.1) → "K7QM-2XPD-…"; None for anything else."""
    secret = e2e.parse_secret(text)
    if secret is not None:
        return "-".join(secret[i : i + 4] for i in range(0, 24, 4))
    c = "".join(ch for ch in text if ch.isascii() and ch.isalnum()).upper()
    if len(c) != 20:
        return None
    return "-".join(c[i : i + 5] for i in range(0, 20, 5))


def now_ms() -> int:
    return int(time.time() * 1000)


def naive_now() -> str:
    """Local time as RustDo writes it (no time zone): 2026-11-28T17:03:06.723."""
    return datetime.now().strftime("%Y-%m-%dT%H:%M:%S.%f")[:-3]


@dataclass
class TaskView:
    """A task as Home Assistant shows it."""

    id: str
    title: str
    done: bool
    notes: str
    due: date | None
    data: dict[str, Any]


@dataclass
class ListView:
    id: str
    name: str
    pos: int
    # None: one of the person's own lists (through the account); else the share code.
    code: str | None
    tasks: list[TaskView] = field(default_factory=list)
    # RustDo's "Use as shopping list" (0.8).
    shopping: bool = False
    # Chores lists: who's away, and the day they're back.
    away: dict[str, str] = field(default_factory=dict)


@dataclass
class Share:
    hub: str
    code: str
    list_id: str | None = None
    rev: int = 0
    # item id -> item
    items: dict[str, dict[str, Any]] = field(default_factory=dict)


class RustDo:
    """The person's RustDo data as the hub has it, kept up to date by `refresh`."""

    def __init__(self, session: aiohttp.ClientSession, hub: str, key: str) -> None:
        self.session = session
        self.hub = hub
        self.key = key
        self.rev = 0
        # "kind:id" -> item
        self.items: dict[str, dict[str, Any]] = {}
        self.shares: dict[str, Share] = {}

    # ------------------------------------------------------------------ network

    async def _post(self, hub: str, path: str, body: dict[str, Any]) -> dict[str, Any]:
        try:
            async with self.session.post(
                f"{hub}{path}", json=body, timeout=aiohttp.ClientTimeout(total=20)
            ) as r:
                try:
                    data = await r.json(content_type=None)
                except ValueError as e:
                    raise HubError(f"unexpected answer from the hub ({r.status})") from e
                if r.status >= 400:
                    message = (data or {}).get("error") if isinstance(data, dict) else None
                    if r.status == 404 and message == "not found":
                        raise HubError("this RustDo Hub is too old: update it to 0.4.0 or later")
                    if r.status == 404 and path.startswith("/api/account"):
                        raise BadKey(message or "the hub doesn't know this sync key")
                    raise HubError(message or f"the hub refused the request ({r.status})")
                return data
        except (aiohttp.ClientError, TimeoutError) as e:
            raise HubError(f"can't reach the hub at {hub}: {e}") from e

    async def _account_round(self, changes: list[dict[str, Any]]) -> None:
        # An encrypted account (RustDo 0.6.1): the hub knows it by an id made from the sync
        # key, and each item's contents go sealed.
        secret = e2e.parse_secret(self.key)
        k = e2e.account_key(secret) if secret else None
        if k is not None:
            changes = [{**c, "data": e2e.seal(k, c["kind"], c["id"], c.get("data"))} for c in changes]
        key = e2e.account_id(secret) if secret else self.key
        resp = await self._post(self.hub, "/api/account/sync", {"key": key, "since": self.rev, "changes": changes})
        unreadable = False
        for item in resp.get("changes", []):
            name = f"{item['kind']}:{item['id']}"
            if item.get("deleted"):
                self.items.pop(name, None)
                continue
            if k is not None:
                try:
                    item = {**item, "data": e2e.open_item(k, item["kind"], item["id"], item.get("data"))}
                except e2e.Unreadable:
                    # Left out, and asked for again next time.
                    unreadable = True
                    continue
            self.items[name] = item
        if not unreadable:
            self.rev = resp.get("rev", self.rev)

    async def _share_round(self, share: Share, changes: list[dict[str, Any]]) -> None:
        # An encrypted list (RustDo 0.6): the hub knows it by an id made from the secret,
        # and each item's contents go sealed.
        secret = e2e.parse_secret(share.code)
        k = e2e.key(secret) if secret else None
        if k is not None:
            changes = [{**c, "data": e2e.seal(k, c["kind"], c["id"], c.get("data"))} for c in changes]
        code = e2e.list_id(secret) if secret else share.code
        resp = await self._post(share.hub, "/api/sync", {"code": code, "since": share.rev, "changes": changes})
        share.list_id = resp.get("list_id", share.list_id)
        unreadable = False
        for item in resp.get("changes", []):
            if item.get("deleted"):
                share.items.pop(item["id"], None)
                continue
            if k is not None:
                try:
                    item = {**item, "data": e2e.open_item(k, item["kind"], item["id"], item.get("data"))}
                except e2e.Unreadable:
                    # Left out, and asked for again next time.
                    unreadable = True
                    continue
            share.items[item["id"]] = item
        if not unreadable:
            share.rev = resp.get("rev", share.rev)

    async def refresh(self) -> None:
        """Catches up with the hub: the account, then each shared list the person is in."""
        await self._account_round([])
        wanted: dict[str, str] = {}
        for item in self.items.values():
            if item["kind"] == "share":
                d = item.get("data") or {}
                if d.get("code"):
                    wanted[d["code"]] = d.get("hub") or self.hub
        for code in list(self.shares):
            if code not in wanted:
                del self.shares[code]
        errors = []
        for code, hub in wanted.items():
            share = self.shares.setdefault(code, Share(hub=hub, code=code))
            share.hub = hub
            try:
                await self._share_round(share, [])
            except HubError as e:
                # One unreachable shared list doesn't hide the others.
                errors.append(e)
        if errors and len(errors) == len(wanted) and not any(
            i["kind"] == "list" for i in self.items.values()
        ):
            raise errors[0]

    # ------------------------------------------------------------------ reading

    def lists(self) -> list[ListView]:
        out: dict[str, ListView] = {}
        for item in self.items.values():
            if item["kind"] == "list":
                d = item.get("data") or {}
                out[item["id"]] = _list_view(item["id"], d, d.get("pos", 0), None)
        for item in self.items.values():
            if item["kind"] == "task":
                d = item.get("data") or {}
                lv = out.get(d.get("list_id"))
                if lv is not None:
                    lv.tasks.append(_task_view(item["id"], d))
        for share in self.shares.values():
            if not share.list_id:
                continue
            d = next((i.get("data") or {} for i in share.items.values() if i["kind"] == "list"), {})
            lv = _list_view(share.list_id, d, 10_000, share.code)
            lv.tasks = [_task_view(i["id"], i.get("data") or {}) for i in share.items.values() if i["kind"] == "task"]
            out[share.list_id] = lv
        for lv in out.values():
            # Open tasks newest first, then completed ones (as RustDo's "Newest first").
            lv.tasks.sort(key=lambda t: (t.done, _neg(t.data.get("created") or "")))
        return sorted(out.values(), key=lambda lv: (lv.pos, lv.name.lower()))

    def find_list(self, list_id: str) -> ListView | None:
        return next((lv for lv in self.lists() if lv.id == list_id), None)

    # ------------------------------------------------------------------ writing

    async def _send(self, lv: ListView, task_id: str, data: dict[str, Any] | None) -> None:
        """Sends one task (or its deletion, with `data` None) to wherever its list lives."""
        item = {"kind": "task", "id": task_id, "modified": now_ms(), "deleted": data is None, "data": data, "rev": 0}
        if lv.code is None:
            await self._account_round([item])
        else:
            await self._share_round(self.shares[lv.code], [item])

    def _people(self, lv: ListView, list_id: str) -> list[str]:
        """Who's in a chores list: everyone a task there was given to or done by
        (RustDo's Store::people, without "you": Home Assistant has no name of its own)."""
        if lv.code is None:
            datas = [
                i.get("data") or {}
                for k, i in self.items.items()
                if k.startswith("task:") and (i.get("data") or {}).get("list_id") == list_id
            ]
        else:
            datas = [i.get("data") or {} for i in self.shares[lv.code].items.values() if i.get("kind") == "task"]
        names: list[str] = []
        for d in datas:
            parts = [(s.get("assignee"), s.get("done_by")) for s in d.get("steps") or []]
            parts += [(a, None) for s in d.get("steps") or [] for a in [*(s.get("also_assigned") or []), *(s.get("done_by_also") or [])]]
            also = [(a, None) for a in [*(d.get("also_assigned") or []), *(d.get("done_by_also") or [])]]
            for n in [x for pair in [(d.get("assignee"), d.get("done_by")), *also, *parts] for x in pair]:
                n = (n or "").strip()
                if n and not any(x.lower() == n.lower() for x in names):
                    names.append(n)
        return sorted(names, key=str.lower)

    def _task_data(self, lv: ListView, task_id: str) -> dict[str, Any] | None:
        if lv.code is None:
            item = self.items.get(f"task:{task_id}")
        else:
            item = self.shares[lv.code].items.get(task_id)
        return dict(item["data"]) if item and item.get("data") else None

    async def add_task(self, list_id: str, title: str, due: date | None = None, notes: str = "") -> str:
        lv = self.find_list(list_id)
        if lv is None:
            raise HubError("this list isn't in RustDo any more")
        task_id = str(uuid.uuid4())
        data: dict[str, Any] = {
            "title": title.strip(),
            "notes": notes or "",
            "done": False,
            "important": False,
            "due": due.isoformat() if due else None,
            "reminder": None,
            "recurrence": "Never",
            "steps": [],
            "created": naive_now(),
            "completed_at": None,
        }
        if lv.code is None:
            data["list_id"] = list_id
            data["my_day"] = None
        await self._send(lv, task_id, data)
        return task_id

    async def update_task(
        self,
        list_id: str,
        task_id: str,
        *,
        title: str | None = None,
        done: bool | None = None,
        due: date | None | type[...] = ...,
        notes: str | None = None,
    ) -> None:
        lv = self.find_list(list_id)
        data = self._task_data(lv, task_id) if lv else None
        if lv is None or data is None:
            raise HubError("this task isn't in RustDo any more")
        if title is not None:
            title = title.strip()
            if title != label(data):
                # Typed anew: what's in the text now is the whole name.
                quantity = (data.get("quantity") or "").strip()
                if quantity and title.endswith(f"({quantity})"):
                    title = title[: -len(quantity) - 2].rstrip()
                elif quantity:
                    data.pop("quantity", None)
                data["title"] = title
        if notes is not None:
            data["notes"] = notes
        if due is not ...:
            data["due"] = due.isoformat() if due else None
        next_task: tuple[str, dict[str, Any]] | None = None
        if done is not None and bool(data.get("done")) != done:
            data["done"] = done
            data["completed_at"] = naive_now() if done else None
            if done:
                next_task = _next_occurrence(data, self._people(lv, list_id), lv.away)
                if next_task is not None:
                    # The completed one stops repeating, as in RustDo.
                    data["recurrence"] = "Never"
        await self._send(lv, task_id, data)
        if next_task is not None:
            await self._send(lv, next_task[0], next_task[1])

    async def delete_tasks(self, list_id: str, task_ids: list[str]) -> None:
        lv = self.find_list(list_id)
        if lv is None:
            return
        items = [
            {"kind": "task", "id": t, "modified": now_ms(), "deleted": True, "data": None, "rev": 0}
            for t in task_ids
        ]
        if lv.code is None:
            await self._account_round(items)
        else:
            await self._share_round(self.shares[lv.code], items)


def _neg(s: str) -> str:
    """Sorts text in reverse inside an ascending sort."""
    return "".join(chr(0x10FFFF - ord(c)) for c in s)


def _list_view(list_id: str, d: dict[str, Any], pos: int, code: str | None) -> ListView:
    return ListView(
        list_id, d.get("name", ""), pos, code, shopping=bool(d.get("shopping")), away=dict(d.get("away") or {})
    )


def label(data: dict[str, Any]) -> str:
    """RustDo's Task::label: something to buy with its quantity, "Milk (2)"."""
    title, quantity = data.get("title", ""), (data.get("quantity") or "").strip()
    return f"{title} ({quantity})" if quantity else title


def present(people: list[str], away: dict[str, str], day: date, current: list[str]) -> list[str]:
    """RustDo's Store::present: without those away on `day`, except who has it now."""
    gone = {n.strip().lower() for n, back in away.items() if day.isoformat() < back}
    have = {c.strip().lower() for c in current}
    return [p for p in people if p.lower() not in gone or p.lower() in have]


def _task_view(task_id: str, d: dict[str, Any]) -> TaskView:
    due = None
    if d.get("due"):
        try:
            due = date.fromisoformat(d["due"])
        except ValueError:
            due = None
    return TaskView(task_id, label(d), bool(d.get("done")), d.get("notes") or "", due, d)


# ---------------------------------------------------------------------- repeats


def _add_months(d: date, months: int) -> date:
    m = d.month - 1 + months
    y = d.year + m // 12
    m = m % 12 + 1
    return date(y, m, min(d.day, calendar.monthrange(y, m)[1]))


def next_date(recurrence: str, start: date, every: int = 1, days: int = 0) -> date | None:
    """RustDo's Task::next_repeat (`days`: weekly on these days, bit 0 = Monday)."""
    n = max(every or 1, 1)
    days = (days or 0) & 0x7F
    if recurrence == "Weekly" and days:
        week0 = start - timedelta(days=start.weekday())
        for i in range(1, 7 * n + 8):
            d = start + timedelta(days=i)
            weeks = ((d - timedelta(days=d.weekday())) - week0).days // 7
            if days & (1 << d.weekday()) and weeks % n == 0:
                return d
        return None
    if recurrence == "Daily":
        return start + timedelta(days=n)
    if recurrence == "Weekly":
        return start + timedelta(weeks=n)
    if recurrence == "Monthly":
        return _add_months(start, n)
    if recurrence == "Yearly":
        return _add_months(start, 12 * n)
    if recurrence == "Weekdays":
        d = start + timedelta(days=1)
        while d.weekday() >= 5:
            d += timedelta(days=1)
        return d
    return None


def next_in_turn(people: list[str], current: str | None) -> str | None:
    """RustDo's model::next_in_turn: whose turn is after `current`."""
    if len(people) < 2:
        return None
    lower = [p.lower() for p in people]
    cur = (current or "").strip().lower()
    if cur in lower:
        return people[(lower.index(cur) + 1) % len(people)]
    return people[0]


def assignees(data: dict[str, Any]) -> list[str]:
    """RustDo's Task::assignees: `assignee`, then `also_assigned`, each name once."""
    out: list[str] = []
    for n in [data.get("assignee"), *(data.get("also_assigned") or [])]:
        n = (n or "").strip()
        if n and not any(o.lower() == n.lower() for o in out):
            out.append(n)
    return out


def next_group(people: list[str], current: list[str]) -> list[str] | None:
    """RustDo's model::next_group: each person on a shared chore moves on one place."""
    out: list[str] = []
    for c in current:
        n = next_in_turn(people, c)
        if n is None or any(o.lower() == n.lower() for o in out):
            return None
        out.append(n)
    # The same people (only the order changed): nothing moves on.
    if all(any(o.lower() == c.strip().lower() for c in current) for o in out):
        return None
    return out


def _next_occurrence(
    data: dict[str, Any], people: list[str] | None = None, away: dict[str, str] | None = None
) -> tuple[str, dict[str, Any]] | None:
    """Completing a repeating task makes its next one (as RustDo's Store::set_done)."""
    recurrence = data.get("recurrence") or "Never"
    if recurrence == "Never":
        return None
    planned = data.get("due") or (data.get("reminder") or "")[:10] or None
    if data.get("repeat_from_done"):
        base = date.today()
    else:
        base = date.fromisoformat(planned) if planned else date.today()
    nxt = next_date(recurrence, base, int(data.get("repeat_every") or 1), int(data.get("repeat_days") or 0))
    if nxt is None:
        return None
    shift = nxt - base
    new = dict(data)
    new.update(done=False, completed_at=None, created=naive_now())
    new.pop("done_by", None)
    new.pop("done_by_also", None)
    if "my_day" in new:
        new["my_day"] = None
    if new.get("take_turns"):
        group = assignees(new)
        there = present(people or [], away or {}, nxt, group)
        if len(group) > 1:
            # A shared chore: everyone on it moves on one place.
            moved = next_group(there, group)
            if moved:
                new["assignee"], new["also_assigned"] = moved[0], moved[1:]
        else:
            nxt_person = next_in_turn(there, new.get("assignee"))
            if nxt_person:
                new["assignee"] = nxt_person
    if new.get("repeat_from_done"):
        # Due again the chosen time after it was done (a reminder keeps its time of day).
        new["due"] = nxt.isoformat()
        if new.get("reminder"):
            new["reminder"] = nxt.isoformat() + new["reminder"][10:]
    else:
        if new.get("due"):
            new["due"] = nxt.isoformat()
        if new.get("reminder"):
            try:
                r = datetime.fromisoformat(new["reminder"]) + shift
                new["reminder"] = r.strftime("%Y-%m-%dT%H:%M:%S")
            except ValueError:
                pass
    steps = []
    for s in new.get("steps") or []:
        s = dict(s, id=str(uuid.uuid4()), done=False)
        s.pop("done_by", None)
        s.pop("done_by_also", None)
        s.pop("done_at", None)
        # Taking turns: each subtask given to someone moves on to the next person too.
        if new.get("take_turns") and not s.get("keeps_person"):
            group = assignees(s)
            there = present(people or [], away or {}, nxt, group)
            if len(group) > 1:
                moved = next_group(there, group)
                if moved:
                    s["assignee"], s["also_assigned"] = moved[0], moved[1:]
            elif group:
                s["assignee"] = next_in_turn(there, group[0]) or group[0]
        steps.append(s)
    new["steps"] = steps
    # Whose it is now, for the message on their devices (RustDo's nudge.rs). Home Assistant has
    # no name of its own.
    before = [assignees(x) for x in [data, *(data.get("steps") or [])]]
    after = [assignees(x) for x in [new, *steps]]
    new.pop("given", None)
    if before != after:
        new["given"] = {"by": "", "at": naive_now(), "turn": True}
    elif any(after):
        new["given"] = {"by": "", "at": naive_now(), "again": True}
    return str(uuid.uuid4()), new
