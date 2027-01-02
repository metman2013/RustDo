# RustDo sharing service (hub.rustdo.app)

The RustDo Hub's shared-list sync as a Cloudflare Worker, for lists shared end-to-end
encrypted (RustDo 0.6 and later). One Durable Object (with SQLite) per shared list, named
by the id a device makes from the list's secret; the secret never comes here, and anything
that isn't sealed is refused. Same API and merge as `hub/` (`/api/hello`, `/api/share`,
`/api/sync`); "Sync my devices" isn't offered here yet.

- `src/index.js`: the Worker and the `SharedList` Durable Object.
- `src/lib.js`: limits and helpers.
- `test/`: tests against a running copy.

Run it locally and test:

```
npm ci
npx wrangler dev --port 8787
npm test            # in another terminal
```

Deploys happen from GitHub Actions (`.github/workflows/cloud.yml`) when `cloud/` changes on main (at a release),
with the repository secrets `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`.

Limits (in `src/lib.js`): 2 MB per request, 2,000 changes per request, 64 KB per item,
5,000 items and 16 MB per list, 50 listening devices per list, 240 requests a minute per
list, 300 a minute per address.
A list nobody syncs for 400 days is removed; every device keeps its own copy.

## Instant sync

While RustDo is open it listens for each of its lists: a WebSocket to
`GET /api/listen?code=<id>` (or `?key=<id>` for Sync my devices). The service only ever sends
`{"rev": 12}` there, the list's newest change number: once on connecting and after each
change. The device then syncs as usual. The list's Durable Object sleeps in between
(Cloudflare's WebSocket hibernation), so listening costs next to nothing. Without a connection
RustDo asks every 30 seconds, as it does with a self-hosted hub.

## How busy it is

`.github/workflows/service-usage.yml` asks Cloudflare's analytics every Monday (or when run
by hand) how many requests the service had each day and how much it stores, against the
free plan's limits, and posts that on the issue "RustDo sharing: weekly usage". It needs the
repository secret `CLOUDFLARE_ANALYTICS_TOKEN`: a Cloudflare API token with **Account
Analytics: Read** (My Profile › API Tokens › Create Token › Create Custom Token).
