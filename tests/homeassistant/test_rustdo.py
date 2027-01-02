"""The RustDo integration against a real hub: lists appear, and changes reach the hub the
way RustDo's own devices send them."""

from datetime import date

import json
import secrets
import uuid

import aiohttp
from pytest_homeassistant_custom_component.common import MockConfigEntry

from homeassistant.components.todo import DOMAIN as TODO
from homeassistant.core import HomeAssistant

from custom_components.rustdo.api import RustDo, _next_occurrence, _task_view, next_date, next_in_turn, normalize_hub, normalize_key
from custom_components.rustdo.const import DOMAIN

LIST = "7c1f2b8e-0000-4000-8000-000000000001"
MILK = "7c1f2b8e-0000-4000-8000-0000000000a1"
BINS = "7c1f2b8e-0000-4000-8000-0000000000a2"


def task(title, **more):
    d = {"list_id": LIST, "title": title, "notes": "", "done": False, "important": False, "my_day": None,
         "due": None, "reminder": None, "recurrence": "Never", "steps": [], "created": "2026-11-28T09:00:00.000",
         "completed_at": None}
    d.update(more)
    return d


async def new_account(hub_url):
    """A fresh account with one list, as a RustDo device would have sent it."""
    async with aiohttp.ClientSession() as s:
        async with s.post(f"{hub_url}/api/account/new", json={}) as r:
            key = (await r.json())["key"]
        items = [
            {"kind": "list", "id": LIST, "modified": 1, "data": {"name": "Groceries", "pos": 1}},
            {"kind": "task", "id": MILK, "modified": 1, "data": task("Milk")},
            {"kind": "task", "id": BINS, "modified": 1,
             "data": task("Take out the bins", due="2026-11-28", recurrence="Weekly", repeat_every=2)},
        ]
        async with s.post(f"{hub_url}/api/account/sync", json={"key": key, "since": 0, "changes": items}) as r:
            assert r.status == 200
    return key


async def hub_tasks(hub_url, key):
    async with aiohttp.ClientSession() as s:
        c = RustDo(s, hub_url, key)
        await c.refresh()
        return {t.title: t for lv in c.lists() for t in lv.tasks}


async def setup(hass, hub_url, key):
    entry = MockConfigEntry(domain=DOMAIN, unique_id=key, data={"hub": hub_url, "key": key})
    entry.add_to_hass(hass)
    assert await hass.config_entries.async_setup(entry.entry_id)
    await hass.async_block_till_done()
    return entry


def test_input_and_repeats():
    assert normalize_hub("192.168.1.20") == "http://192.168.1.20:7979"
    assert normalize_hub("https://todo.example.com/") == "https://todo.example.com"
    assert normalize_key("abcde fghjk mnpqr stuvw") == "ABCDE-FGHJK-MNPQR-STUVW"
    assert normalize_key("short") is None
    assert next_date("Weekly", date(2026, 11, 28), 2) == date(2026, 12, 12)
    assert next_date("Monthly", date(2026, 1, 31)) == date(2026, 2, 28)
    assert next_date("Weekdays", date(2026, 11, 27)) == date(2026, 11, 30)


def test_chores_repeat_and_take_turns():
    assert next_in_turn(["Alex", "Sam"], "sam") == "Alex"
    assert next_in_turn(["Alex"], "Alex") is None
    data = {"title": "Bins", "done": True, "recurrence": "Weekly", "due": "2026-12-22", "reminder": None,
            "steps": [], "assignee": "Sam", "done_by": "Sam", "take_turns": True, "points": 3}
    _, new = _next_occurrence(data, ["Alex", "Sam"])
    assert new["assignee"] == "Alex" and "done_by" not in new and new["due"] == "2026-12-29"
    assert new["points"] == 3, "fields from a newer RustDo are kept"
    data["steps"] = [{"id": "a", "title": "Bathroom", "done": True, "assignee": "Sam", "done_by": "Sam", "done_at": "2026-12-22T10:00:00"},
                     {"id": "b", "title": "Hall", "done": False}]
    _, new = _next_occurrence(data, ["Alex", "Sam"])
    assert new["steps"][0]["assignee"] == "Alex" and "done_by" not in new["steps"][0] and not new["steps"][0]["done"]
    assert "assignee" not in new["steps"][1]
    data = {"title": "Vacuum", "done": True, "recurrence": "Daily", "repeat_every": 3, "due": "2020-01-01",
            "reminder": "2020-01-01T18:00:00", "steps": [], "repeat_from_done": True}
    _, new = _next_occurrence(data)
    nxt = date.fromordinal(date.today().toordinal() + 3).isoformat()
    assert new["due"] == nxt and new["reminder"] == nxt + "T18:00:00"


def test_away_people_are_passed_over_and_quantities_show():
    chore = {"title": "Bins", "due": "2027-01-04", "recurrence": "Weekly", "take_turns": True, "assignee": "Alex",
             "steps": [{"id": "a", "title": "Glass", "done": True, "assignee": "Jo"}]}
    people = ["Alex", "Jo", "Sam"]
    _, nxt = _next_occurrence(chore, people, {"jo": "2027-01-12"})
    assert nxt["assignee"] == "Sam"
    assert nxt["steps"][0]["assignee"] == "Sam"
    assert nxt["given"]["turn"] and nxt["given"]["by"] == ""
    # Back on the day it's due next: not away any more.
    _, nxt = _next_occurrence(chore, people, {"Jo": "2027-01-11"})
    assert nxt["assignee"] == "Jo"
    _, nxt = _next_occurrence({**chore, "take_turns": False}, people)
    assert nxt["given"]["again"]
    assert _task_view("x", {"title": "Milk", "quantity": "2"}).title == "Milk (2)"


async def test_lists_and_changes(hass: HomeAssistant, hub_url):
    key = await new_account(hub_url)
    await setup(hass, hub_url, key)

    state = hass.states.get("todo.rustdo_groceries")
    assert state is not None, hass.states.async_entity_ids(TODO)
    assert state.state == "2"  # open tasks

    items = await hass.services.async_call(TODO, "get_items", {}, target={"entity_id": "todo.rustdo_groceries"},
                                           blocking=True, return_response=True)
    titles = [i["summary"] for i in items["todo.rustdo_groceries"]["items"]]
    assert set(titles) == {"Milk", "Take out the bins"}

    # Add, with a due date: it reaches the hub as a RustDo task.
    await hass.services.async_call(TODO, "add_item", {"item": "Eggs", "due_date": "2026-12-01"},
                                   target={"entity_id": "todo.rustdo_groceries"}, blocking=True)
    t = await hub_tasks(hub_url, key)
    assert t["Eggs"].due == date(2026, 12, 1)
    assert t["Eggs"].data["list_id"] == LIST and t["Eggs"].data["recurrence"] == "Never"

    # Tick off a task that repeats every 2 weeks: the next one is made, 2 weeks on.
    await hass.services.async_call(TODO, "update_item", {"item": "Take out the bins", "status": "completed"},
                                   target={"entity_id": "todo.rustdo_groceries"}, blocking=True)
    async with aiohttp.ClientSession() as s:
        c = RustDo(s, hub_url, key)
        await c.refresh()
        bins = [t for t in c.lists()[0].tasks if t.title == "Take out the bins"]
    assert sorted((b.done, b.due) for b in bins) == [(False, date(2026, 12, 12)), (True, date(2026, 11, 28))]
    done = next(b for b in bins if b.done)
    assert done.data["recurrence"] == "Never" and done.data["completed_at"]

    # Rename, describe, remove.
    await hass.services.async_call(TODO, "update_item", {"item": "Milk", "rename": "Oat milk", "description": "2 cartons"},
                                   target={"entity_id": "todo.rustdo_groceries"}, blocking=True)
    t = await hub_tasks(hub_url, key)
    assert t["Oat milk"].notes == "2 cartons"
    await hass.services.async_call(TODO, "remove_item", {"item": "Oat milk"},
                                   target={"entity_id": "todo.rustdo_groceries"}, blocking=True)
    assert "Oat milk" not in await hub_tasks(hub_url, key)
    state = hass.states.get("todo.rustdo_groceries")
    assert state.state == "2"  # Eggs and the next bins


async def test_shared_list_shows_up(hass: HomeAssistant, hub_url):
    key = await new_account(hub_url)
    shared = "7c1f2b8e-0000-4000-8000-00000000beef"
    async with aiohttp.ClientSession() as s:
        async with s.post(f"{hub_url}/api/share", json={"list_id": shared}) as r:
            code = (await r.json())["code"]
        items = [{"kind": "list", "id": shared, "modified": 1, "data": {"name": "Family"}},
                 {"kind": "task", "id": "7c1f2b8e-0000-4000-8000-0000000000b1", "modified": 1,
                  "data": {k: v for k, v in task("Pick up Sam").items() if k not in ("list_id", "my_day")}}]
        async with s.post(f"{hub_url}/api/sync", json={"code": code, "since": 0, "changes": items}) as r:
            assert r.status == 200
        share = {"kind": "share", "id": shared, "modified": 2, "data": {"hub": hub_url, "code": code, "name": "Family"}}
        async with s.post(f"{hub_url}/api/account/sync", json={"key": key, "since": 0, "changes": [share]}) as r:
            assert r.status == 200
    await setup(hass, hub_url, key)
    assert hass.states.get("todo.rustdo_family").state == "1"
    await hass.services.async_call(TODO, "add_item", {"item": "Bake a cake"},
                                   target={"entity_id": "todo.rustdo_family"}, blocking=True)
    async with aiohttp.ClientSession() as s:
        async with s.post(f"{hub_url}/api/sync", json={"code": code, "since": 0, "changes": []}) as r:
            got = await r.json()
    titles = {i["data"]["title"] for i in got["changes"] if i["kind"] == "task"}
    assert titles == {"Pick up Sam", "Bake a cake"}
    assert all("list_id" not in i["data"] for i in got["changes"] if i["kind"] == "task")


async def test_encrypted_shared_list(hass: HomeAssistant, hub_url):
    """A list shared from RustDo 0.6: the hub has only sealed items; Home Assistant reads
    and adds tasks with the secret from the person's account."""
    from custom_components.rustdo import e2e

    key = await new_account(hub_url)
    shared = str(uuid.uuid4())
    # A new secret each run: the hub may still have lists from earlier runs.
    secret = "".join(secrets.choice(e2e.ALPHABET) for _ in range(24))
    k = e2e.key(e2e.parse_secret(secret))
    hub_id = e2e.list_id(e2e.parse_secret(secret))
    task_id = str(uuid.uuid4())
    async with aiohttp.ClientSession() as s:
        async with s.post(f"{hub_url}/api/share", json={"list_id": shared, "id": hub_id}) as r:
            assert (await r.json())["id"].lower() == hub_id
        data = {k2: v for k2, v in task("Pick up Sam").items() if k2 not in ("list_id", "my_day")}
        items = [{"kind": "list", "id": shared, "modified": 1, "data": e2e.seal(k, "list", shared, {"name": "Family"})},
                 {"kind": "task", "id": task_id, "modified": 1, "data": e2e.seal(k, "task", task_id, data)}]
        async with s.post(f"{hub_url}/api/sync", json={"code": hub_id, "since": 0, "changes": items}) as r:
            assert r.status == 200
        share = {"kind": "share", "id": shared, "modified": 2, "data": {"hub": hub_url, "code": secret, "name": "Family"}}
        async with s.post(f"{hub_url}/api/account/sync", json={"key": key, "since": 0, "changes": [share]}) as r:
            assert r.status == 200
    await setup(hass, hub_url, key)
    assert hass.states.get("todo.rustdo_family").state == "1"
    await hass.services.async_call(TODO, "add_item", {"item": "Bake a cake"},
                                   target={"entity_id": "todo.rustdo_family"}, blocking=True)
    async with aiohttp.ClientSession() as s:
        async with s.post(f"{hub_url}/api/sync", json={"code": hub_id, "since": 0, "changes": []}) as r:
            got = await r.json()
    raw = json.dumps(got)
    assert "Bake a cake" not in raw and "Pick up Sam" not in raw, "the hub sees no titles"
    titles = {e2e.open_item(k, i["kind"], i["id"], i["data"])["title"] for i in got["changes"] if i["kind"] == "task"}
    assert titles == {"Pick up Sam", "Bake a cake"}


async def test_encrypted_account(hass: HomeAssistant, hub_url):
    """Sync my devices, end-to-end encrypted (RustDo 0.6.1): the hub has only sealed items;
    Home Assistant reads and adds tasks with the 24-character sync key."""
    from custom_components.rustdo import e2e

    secret = "".join(secrets.choice(e2e.ALPHABET) for _ in range(24))
    key = "-".join(secret[i : i + 4] for i in range(0, 24, 4))
    k = e2e.account_key(secret)
    hub_id = e2e.account_id(secret)
    list_id, task_id = str(uuid.uuid4()), str(uuid.uuid4())
    async with aiohttp.ClientSession() as s:
        async with s.post(f"{hub_url}/api/account/new", json={"id": hub_id}) as r:
            assert (await r.json())["id"].lower() == hub_id
        items = [
            {"kind": "list", "id": list_id, "modified": 1, "data": e2e.seal(k, "list", list_id, {"name": "Errands", "pos": 1})},
            {"kind": "task", "id": task_id, "modified": 1, "data": e2e.seal(k, "task", task_id, task("Post the parcel", list_id=list_id))},
        ]
        async with s.post(f"{hub_url}/api/account/sync", json={"key": hub_id, "since": 0, "changes": items}) as r:
            assert r.status == 200
    await setup(hass, hub_url, key)
    assert hass.states.get("todo.rustdo_errands").state == "1"
    await hass.services.async_call(TODO, "add_item", {"item": "Buy stamps"},
                                   target={"entity_id": "todo.rustdo_errands"}, blocking=True)
    async with aiohttp.ClientSession() as s:
        async with s.post(f"{hub_url}/api/account/sync", json={"key": hub_id, "since": 0, "changes": []}) as r:
            got = await r.json()
    raw = json.dumps(got)
    assert "Buy stamps" not in raw and "Post the parcel" not in raw and "Errands" not in raw, "the hub sees nothing"
    titles = {e2e.open_item(k, i["kind"], i["id"], i["data"]).get("title") for i in got["changes"] if i["kind"] == "task"}
    assert titles == {"Post the parcel", "Buy stamps"}


async def test_config_flow(hass: HomeAssistant, hub_url):
    key = await new_account(hub_url)
    result = await hass.config_entries.flow.async_init(DOMAIN, context={"source": "user"})
    result = await hass.config_entries.flow.async_configure(
        result["flow_id"], {"hub": hub_url, "key": "AAAAA-BBBBB-CCCCC-DDDDD"})
    assert result["errors"] == {"key": "unknown_key"}
    result = await hass.config_entries.flow.async_configure(result["flow_id"], {"hub": hub_url, "key": "nope"})
    assert result["errors"] == {"key": "bad_key"}
    result = await hass.config_entries.flow.async_configure(result["flow_id"], {"hub": hub_url, "key": key.lower()})
    assert result["type"] == "create_entry"
    assert result["data"]["key"] == key
