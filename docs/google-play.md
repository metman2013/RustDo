# Google Play

Notes for publishing RustDo on Google Play. The Android build (android/, Gradle) produces
both an APK (GitHub releases, rustdo.app) and an Android App Bundle (`RustDo-<version>.aab`,
in the release and in the CI artifacts) for Play.

## What the build already does for Play

- **App Bundle** (`.aab`), signed with the same key as the APK. In the Play Console, use
  *Play App Signing* and upload the `.aab`; keep the existing key as the upload key (or let
  Play generate one and register yours as the upload key).
- **Target API level 36** (Android 16), minimum Android 7 (API 24).
- **16 KB page size**: the Rust library is linked for 16 KB pages and CI checks the APK's
  alignment (Play requires it for apps targeting Android 15+).
- **Android's photo picker** for pictures: no photo or storage permission at all.
- **Updates from Play only**: the Play build has no permission to install apps, so
  RustDo doesn't check GitHub for new versions there; Settings says "Updates come from
  Google Play." (since 0.6.10). Only the GitHub APK checks GitHub and updates itself.
- **Version code** from Cargo.toml's version (`1<<24 | major<<16 | minor<<8 | patch`),
  the same formula as the cargo-apk builds before 0.5, so updates install over old APKs.

## App links (rustdo.app/.well-known/assetlinks.json)

Share and sync links open the app only if the app's signing certificate is listed there:
- `2D:CC:03:…:1C:1B`: RustDo's own key (the GitHub APK; also the Play upload key).
- `4F:7E:74:…:EE:1A`: Google Play's app signing key (Protected with Play › Play Store
  protection › Play app signing): what the Play version is signed with.
- `D0:DA:A3:…:1E:86`: Google Play's post-quantum app signing certificate, shown on the
  same page (for phones that check that signature).

## Permissions, and what to say about them

| Permission | Why |
| --- | --- |
| `INTERNET` | Sharing lists and Sync my devices (RustDo sharing, or the person's own RustDo Hub). The Play build makes no update check. |
| `ACCESS_NETWORK_STATE` | The background check for nudges only runs with a network (Android 14 requires this permission for that). |
| `POST_NOTIFICATIONS` | Reminder notifications. Asked once, when the first reminder is set. |
| `SCHEDULE_EXACT_ALARM` | Reminders on time. Optional: users can allow it in *Alarms & reminders*; without it reminders may be a few minutes late. Not `USE_EXACT_ALARM` (Play reserves that for alarm and calendar apps). |
| `RECEIVE_BOOT_COMPLETED` | Setting reminders again after the phone restarts. |

## Data safety form (draft, updated for 0.6)

- **Does your app collect or share any of the required user data types?** Since 0.6 the
  honest answer is **Yes, collected** (not shared), only when the user turns on sharing or
  sync:
  - RustDo sharing (hub.rustdo.app, run by the developer on Cloudflare) receives the lists
    a user shares and, with Sync my devices, their tasks, notes, settings and pictures. All
    of it is **end-to-end encrypted on the device**: the service stores ciphertext, random
    ids and times, and can't read it. Google's form still counts encrypted data sent to the
    developer's server, so declare it, with the encryption noted.
  - Data types to tick: **App activity › Other user-generated content** (tasks and notes)
    and **Photos and videos › Photos** (background pictures, only with Sync my devices).
    Purpose: **App functionality**. Optional: yes (sharing and sync are off by default).
    Collected only when the user turns it on; not processed ephemerally (kept until deleted).
  - Not collected: personal info, contacts, location, identifiers, analytics, crash logs.
    No account is made. (Only the GitHub APK checks GitHub for updates; the Play build doesn't.)
  - A user's own RustDo Hub (an address they type in) is a server they control: Google's
    guidance treats that as not collected by the developer.
  - Re-check this wording against the current Play Console help before submitting.
- **Is all data encrypted in transit?** Yes for RustDo sharing (HTTPS, and end-to-end
  encrypted). A self-hosted hub may be plain `http://` on a home network; if the form
  needs one yes/no for the app, answer for what the developer handles: Yes.
- **Can users request that data be deleted?** Yes, in the app: Settings › Sync my devices ›
  Turn off… (tick "Also delete everything…"), and Share list › Stop syncing on this
  device… (tick "Also delete the list…"), since 0.6.3. Unused sync accounts are deleted
  after 400 days. Local data: clear the app's data.
- **Privacy policy URL:** https://rustdo.app/privacy.html (updated for 0.6.3: RustDo sharing,
  where it's stored, how long, how to delete).

## Store listing

- Category: Productivity. Contains ads: no. In-app purchases: no.
- Content rating questionnaire: a productivity tool with no user-generated content shared
  publicly, no chat (family sharing is between people who share a code privately).
- Graphics, ready to upload, in **docs/play-store/**:
  - `icon-512.png`: app icon, 512 × 512.
  - `feature-graphic.png`: feature graphic, 1024 × 500.
  - `phone-1.png` … `phone-5.png`: phone screenshots, 1080 × 1920 (My Day, a list,
    sticky notes, task details, the lists menu), with English captions.
  - Tablet screenshots are optional; docs/store-screenshots has the wider Microsoft Store ones.
- Short description (80 characters at most): "Tasks, lists and sticky notes. Free, no ads, no tracking."

## Automatic uploads (CI)

Each release's `play-submit` job (.github/workflows/build.yml, tools/play_upload.py) uploads
`RustDo-<version>.aab` to the closed testing track ("alpha"; the repository variable
`PLAY_TRACK` overrides it) with "What's new" from CHANGELOG.md (and changelog/de, es, fr for
listing languages that exist), as a completed release. Google reviews it; testers then get
the update from Play. Without the secret below the job only logs a notice.

One-time setup:
1. Google Cloud console (console.cloud.google.com), with the same Google account: create a
   project (e.g. "RustDo Play"), enable the **Google Play Android Developer API**, then
   IAM & Admin › Service accounts › Create (e.g. "rustdo-ci"; no roles needed there).
   On the service account: Keys › Add key › JSON. A .json file downloads.
2. Play Console › Users and permissions › Invite new users: the service account's email
   (…@….iam.gserviceaccount.com). App permissions › RustDo: **Release to testing tracks**
   (and View app information). Invite.
3. GitHub › RustDo › Settings › Secrets and variables › Actions › New repository secret:
   `PLAY_SERVICE_ACCOUNT_JSON`, with the whole contents of the .json file. Then delete the
   file from your computer. Never paste it anywhere else.

Moving to production later: set `PLAY_TRACK` to `production` (or keep testing first and
promote releases in the Play Console).

## Closed testing (new personal developer accounts)

Google requires at least **12 testers opted in for 14 days in a row** before you can apply
for production access (check the current numbers in the Play Console; they've changed
before).

1. Create a Google Group (e.g. rustdo-testers@googlegroups.com) and share the join link on
   the RustDo Discord. About 6 people so far.
2. Play Console › Testing › Closed testing: create a track, add the Google Group as the
   testers list, upload the `.aab`, roll out.
3. Share the opt-in link from the track's page with the group. Testers must opt in and
   install from Play (an APK from GitHub doesn't count).
4. Keep at least 12 opted in for 14 days; ship updates to the track as usual meanwhile.
5. Apply for production access from the Dashboard, answering the questions about testing.
