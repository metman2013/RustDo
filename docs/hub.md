# RustDo Hub: share lists with family and friends

> **You don't need a hub to share a list.** Since RustDo 0.6, *Share list* uses
> **RustDo sharing** by default: a free service at `hub.rustdo.app` that works anywhere
> and can't read your lists (they're end-to-end encrypted on your devices). Run your own
> hub if you'd rather keep everything at home: choose **My own RustDo Hub** when sharing
> or turning on *Sync my devices* (RustDo sharing covers that too since 0.6.1).

RustDo Hub is a tiny program you run at home: on a PC, a NAS, a Raspberry Pi or any
machine with Docker. RustDo apps on your network use it to keep **shared lists** in sync.
Groceries, chores, a holiday packing list: everyone sees the same list and changes show
up on the other devices within about 30 seconds.

- **No cloud, no accounts.** Shared lists are stored only on your hub, in one file.
- **Only the lists you share.** Every other list stays on your own device.
- **My Day stays personal.** Adding a shared task to *your* My Day doesn't put it in
  anyone else's.
- Sync my devices and family sharing work in every RustDo app, including the web app at
  rustdo.app (since 0.5), which needs the hub on an `https://` address
  ([reverse proxy](#your-own-subdomain-behind-a-reverse-proxy)): a secure web page isn't
  allowed to talk to a plain `http://` address.

## 1. Start a hub

Pick one machine that's usually on. You only need one hub for the whole family.

### Docker (NAS, home server, Raspberry Pi, any Linux box)

On a Synology NAS, see [Synology NAS](#synology-nas) for the steps in DSM.

```bash
docker run -d --name rustdo-hub --init --restart unless-stopped -p 7979:7979 -v rustdo-hub-data:/data ghcr.io/metman2013/rustdo-hub:latest
```

Or with Docker Compose, using [hub/docker-compose.yml](../hub/docker-compose.yml):

```bash
docker compose up -d
```

- Shared lists are kept in the `rustdo-hub-data` volume (`/data/hub.json` inside the container).
- To use another port, change the left side of the port mapping, e.g. `-p 8080:7979`.
- To update: `docker pull ghcr.io/metman2013/rustdo-hub:latest`, then remove the
  container and run it again. Your data is in the volume, so nothing is lost.
- Images are published for `amd64` (PCs and most NAS boxes) and `arm64` (Raspberry Pi 4/5
  and ARM NAS boxes). Prefer to build it yourself? Run `docker build -t rustdo-hub hub/` from
  the repository folder.

### Home Assistant

If you run Home Assistant OS (or Supervised), the hub can run as a Home Assistant app:

1. In Home Assistant, open **Settings › Apps** (called **Add-ons** in older versions) and
   the app store, then **⋮ › Repositories**, and add `https://github.com/metman2013/RustDo`.
2. Install **RustDo Hub** and press **Start**.
3. In RustDo, use your Home Assistant's address with port 7979, for example
   `homeassistant.local:7979`.

The hub's data is included in Home Assistant's backups. More in the app's Documentation tab.

### Windows

1. Download `RustDo-Hub-<version>-windows.exe` from the
   [Releases page](https://github.com/metman2013/RustDo/releases).
2. Double-click it. A window opens and shows the **hub address**, e.g. `http://192.168.1.20:7979`.
3. When Windows Firewall asks, allow it on **Private networks**. Phones and other PCs can't
   reach the hub otherwise.
4. Leave the window open (minimize it). Closing it stops the hub.

Shared lists are stored in `%APPDATA%\RustDo Hub\hub.json`.

**Start it with Windows:** press `Win + R`, type `shell:startup`, press Enter, and put a
shortcut to the exe in that folder. In the shortcut's properties, set **Run** to
*Minimized*.

### Synology NAS

On models with **Container Manager** (DSM 7.2; called **Docker** on DSM 7.0/7.1):

1. In **File Station**, create a folder `docker/rustdo-hub` (in the `docker` shared folder;
   create that shared folder first if it isn't there).
2. Open **Container Manager › Project › Create**. Name it `rustdo-hub`, set the path to
   `docker/rustdo-hub`, choose **Create docker-compose.yml**, and paste:

   ```yaml
   services:
     rustdo-hub:
       image: ghcr.io/metman2013/rustdo-hub:latest
       container_name: rustdo-hub
       restart: unless-stopped
       init: true
       ports:
         - "7979:7979"
       volumes:
         - ./data:/data
   ```
3. Press **Next**, then **Done**. Container Manager downloads the hub and starts it.
4. In RustDo, use your NAS's address with port 7979, for example `http://192.168.1.10:7979`
   (or `http://<nas-name>.local:7979`).

- Your lists are in `docker/rustdo-hub/data` (`hub.json`, plus a backup each day in
  `backups`). Include that folder in Hyper Backup.
- If the Synology firewall is on: **Control Panel › Security › Firewall › Edit Rules** and
  allow TCP port 7979 from your local network.
- **Update:** Container Manager › Project › rustdo-hub › **Action › Build** pulls the newest
  image and restarts it (on older DSM: stop the project, **Image** › update, start it again).
- **Use it away from home** with Synology's reverse proxy and your own subdomain: see
  [Your own subdomain behind a reverse proxy](#your-own-subdomain-behind-a-reverse-proxy).

**No Container Manager** (some ARM "j" and value models)? Download
`RustDo-Hub-<version>-linux-arm64` (or `-linux-x86_64`) to a shared folder, e.g.
`/volume1/rustdo-hub/`, then **Control Panel › Task Scheduler › Create › Triggered Task ›
User-defined script**, event **Boot-up**, user **root**, with the script:

```sh
cd /volume1/rustdo-hub && chmod +x RustDo-Hub-*-linux-* && ./RustDo-Hub-*-linux-* --data /volume1/rustdo-hub/data >> hub.log 2>&1 &
```

Run the task once by hand (**Run**) to start it now. To update, replace the file with the
newer one (keep just one `RustDo-Hub-…` file in the folder) and restart the NAS or run the
task again after stopping the old hub. Older 32-bit ARM models aren't supported.

### Linux (without Docker)

Ready-made downloads on the [Releases page](https://github.com/metman2013/RustDo/releases):
`RustDo-Hub-<version>-linux-x86_64` (PCs, most servers) and
`RustDo-Hub-<version>-linux-arm64` (Raspberry Pi 4/5 with a 64-bit OS, ARM boards). They're
single files that run on any distribution: nothing else to install.

**As a service that starts with the computer** (systemd: Debian, Ubuntu, Raspberry Pi OS,
Fedora, Arch, …): download your `RustDo-Hub-…-linux-…` file, `rustdo-hub.service` and
`install-linux.sh` into one folder, then in that folder:

```bash
sudo sh install-linux.sh
```

It installs the hub to `/usr/local/bin`, starts it, and prints the hub address to use in
RustDo. Lists are kept in `/var/lib/rustdo-hub`. To update, download the newer
`RustDo-Hub-…` file into the same folder and run the script again.

- Status: `systemctl status rustdo-hub` · Logs: `journalctl -u rustdo-hub`
- With a firewall (ufw): `sudo ufw allow 7979/tcp`

**Just try it:** `chmod +x RustDo-Hub-*-linux-*` then `./RustDo-Hub-<version>-linux-x86_64`.
Lists are stored in `./data`; change that with `--data <folder>` and the port with
`--port <n>`. Or build it from source with `cargo build --release` in the `hub/` folder.

## 2. Sync your own devices

1. On your first device: **⚙ → Sync my devices → Turn on sync…**, enter the hub address,
   choose **This is my first device**, then **Turn on sync**. RustDo shows your **sync key**,
   e.g. `ABCDE-FGHJK-MNPQR-STUVW` (also under **Sync key…** later).
2. On each other device: **Turn on sync…**, choose **I already have a sync key**, and enter
   the same hub address and the key. A device that has no tasks yet takes everything from
   your account; one that already has tasks adds them to it.

What syncs: lists (and their order), tasks with their steps, notes, due dates, reminders
and My Day, sticky notes (text, colour, size), and the theme, clock and sort settings.
What stays on each device: where sticky notes sit on the screen, whether a note is showing
there, reminder pop-ups already shown, backups and the background/startup settings.

- Lists you share with family keep using their share code: their tasks never go into your
  account, so the people you share with see only that list. Your other devices join the
  shared list by themselves.
- **Your sync key is like a password.** Anyone who has it and can reach your hub can see and
  change your tasks and notes. **Turn off** (in Sync my devices) unlinks a device and keeps
  its tasks.
- Each person in the family can have their own account (their own key) on the same hub.

## 3. Share a list

1. In RustDo, right-click the list (on a phone, long-press it), then choose **👥 Share list…**.
2. Enter the hub address. Just the IP is fine, e.g. `192.168.1.20`; port 7979 is assumed.
3. Press **Share**. You get a code like `K7QM-2XPD-…` (24 letters and numbers) and a
   link. Send either to the people you're sharing with.

Shared lists show a 👥 icon. To see the code again, right-click the list and choose **👥 Sharing…**.
There you can also show it as a **QR code** (scan it with a phone's camera: RustDo opens
with the code filled in), and make a **New code** if it reached the wrong person: the old
code and link then stop working for everyone (hubs 0.6.2 or later remove the old copy).

**End-to-end encrypted (RustDo 0.6 and Hub 0.6 or later).** The code is a secret that
never reaches the hub: the hub files the list under an id made from it, and each task is
encrypted on the device before it's sent. Whoever runs the hub (or reads its `hub.json`)
can't see the list's name or tasks, only how many items there are and when they change.
Everyone joining needs RustDo 0.6 or later. With an older hub, sharing gives an
8-character code (`K7QM-2XPD`) and the list isn't encrypted, as before; lists shared
that way keep working unchanged.

## 4. Join a shared list

**⚙ → Family sharing → Join a shared list…**, enter the hub address and the code (or
paste the link). The list appears in your lists and stays in sync from then on.

## How syncing works

These rules apply to both Sync my devices and shared lists.


- RustDo syncs every 30 seconds while it's open, and a couple of seconds after you change
  something. **⚙ → Family sharing → Sync now** syncs straight away.
- Each task syncs on its own. If two people change the **same task** at about the same
  time, the later change wins. Changes to *different* tasks never conflict.
- Away from home, or the hub is off? RustDo keeps working normally and catches up the next
  time it can reach the hub.
- **Deleting** a shared list in RustDo removes it from that device only; everyone else
  keeps it. **Stop syncing on this device** (in the 👥 Sharing dialog) keeps your copy as a
  normal list.
- Moving a task out of a shared list removes it from the shared list for everyone.

## Using it away from home

The hub only answers on your home network. To use it from anywhere, without opening your
router to the internet, install [Tailscale](https://tailscale.com) (free for personal use)
on the hub machine and on each phone or PC. Then use the hub machine's Tailscale address
(`100.x.y.z:7979`) in RustDo. Your lists still never pass through anyone's cloud storage.

### Your own subdomain behind a reverse proxy

Already run a reverse proxy with HTTPS (Synology's built-in one, Nginx Proxy Manager,
Caddy, Traefik, nginx)? Point a subdomain such as `todo.example.com` at the hub, then
enter `https://todo.example.com` as the hub address in RustDo. Any path works the same
behind the proxy; the hub needs no extra settings.

- **Synology:** Control Panel › Login Portal › Advanced › **Reverse Proxy** › Create.
  Source: HTTPS, your subdomain, port 443. Destination: HTTP, `localhost`, port 7979 (the
  container's published port). Add a certificate for the subdomain under Control Panel ›
  Security › Certificate (Let's Encrypt works).
- **Caddy** (gets the certificate itself):

  ```
  todo.example.com {
      reverse_proxy localhost:7979
  }
  ```
- **nginx:** a `server` block for the subdomain with your certificate and
  `location / { proxy_pass http://127.0.0.1:7979; }`.

The share code is still the only key to a list, so keep the proxy on HTTPS (never plain
HTTP over the internet) and don't post codes publicly.

**Don't** forward port 7979 on your router: anyone on the internet who guessed a code could
then reach your lists, and the hub has no encryption of its own.

## Privacy and security

- The share code is the only key to a list. Anyone who has the code **and** can reach the
  hub can read and change that list. Encrypted lists (24-character codes, about 119 bits)
  can't be read on the hub itself; older 8-character codes have about a trillion
  possibilities and are stored readable in `hub.json`.
- The hub's status page (`http://<hub>:7979/` in a browser) shows only its version and how
  many lists are shared. It never shows list names, tasks or codes.
- The hub keeps a copy of its data each day in `backups/` next to `hub.json` (inside the
  Docker volume: `/data/backups`), and the last 14 days. To restore one, stop the hub and
  copy it over `hub.json`. For copies off the machine, back up the folder or volume too.
  If a hub's data is lost, every device still has its own full copy: turn on sync or
  share the lists again.

## Troubleshooting

| Problem | Fix |
|---|---|
| "Can't reach the hub" | Open `http://<hub address>:7979/` in the phone's or PC's browser. If the page doesn't load, the device is on another network (guest Wi-Fi, mobile data), or a firewall is blocking port 7979. |
| "This RustDo Hub is too old for Sync my devices" | Update the hub to 0.4.0 or later (Docker: pull the new image and recreate the container; Windows: download the new hub exe). |
| Web app: "can't reach the hub" | The web app needs the hub on an `https://` address: see the reverse proxy section. |
| "No shared list has that code" | Check the code. It ignores case and dashes. Was the hub's data reset? Then share the list again. |
| Windows hub works only on the same PC | Allow `rustdo-hub.exe` on Private networks: Windows Security → Firewall → Allow an app. Also check your Wi-Fi is set to *Private*, not *Public*. |
| `docker pull` says "denied" | The image isn't public yet. The repository owner needs to set it to public once on GitHub: Packages → rustdo-hub → Package settings → Change visibility. |
