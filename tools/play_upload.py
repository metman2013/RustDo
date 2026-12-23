#!/usr/bin/env python3
"""Uploads a release's App Bundle to a Google Play testing track, with "What's new".

Used by the play-submit job in .github/workflows/build.yml:

    play_upload.py <version> <bundle.aab> [track]

Needs PLAY_SERVICE_ACCOUNT_JSON in the environment: the JSON key of a Google Cloud service
account that was invited in the Play Console (Users and permissions) with permission to
release to testing tracks. It never appears in the log.

One "edit": upload the bundle, put it on the track (default "alpha", Play's closed
testing track) as a completed release named after the version, with release notes from
CHANGELOG.md (and changelog/<lang>.md for the store listing's other languages, if
translated), then commit. Google reviews it, then testers get the update from Play.

    play_upload.py notes <version>     # print the release notes per language (no upload)
"""

import json
import os
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from store_whats_new import notes  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
PACKAGE = "io.github.metman2013.rustdo"
PLAY_LIMIT = 500  # characters of release notes per language
TRANSLATED = {"de": "changelog/de.md", "es": "changelog/es.md", "fr": "changelog/fr.md"}


def release_notes(version: str, languages) -> list:
    """[{language, text}] for each listing language that has notes for this version."""
    english = notes(version, (ROOT / "CHANGELOG.md").read_text(encoding="utf-8"), PLAY_LIMIT)
    out = []
    for lang in languages:
        text = ""
        file = TRANSLATED.get(lang.split("-")[0].lower())
        if file and (ROOT / file).exists():
            text = notes(version, (ROOT / file).read_text(encoding="utf-8"), PLAY_LIMIT)
        if not text and lang.lower().startswith("en"):
            text = english
        if text:
            out.append({"language": lang, "text": text})
    if not out and english:
        out.append({"language": "en-US", "text": english})
    return out


def main(argv) -> int:
    if len(argv) == 2 and argv[0] == "notes":
        for n in release_notes(argv[1], ["en-US", "de-DE", "es-ES", "fr-FR"]):
            print(f"--- {n['language']} ({len(n['text'])} characters)\n{n['text']}")
        return 0
    if len(argv) not in (2, 3):
        print(__doc__, file=sys.stderr)
        return 2
    version, aab = argv[0], Path(argv[1])
    track = argv[2] if len(argv) == 3 and argv[2] else "alpha"
    if not zipfile.is_zipfile(aab):
        print(f"{aab} isn't an App Bundle", file=sys.stderr)
        return 1

    from google.oauth2 import service_account
    from googleapiclient.discovery import build
    from googleapiclient.http import MediaFileUpload

    info = json.loads(os.environ["PLAY_SERVICE_ACCOUNT_JSON"])
    creds = service_account.Credentials.from_service_account_info(
        info, scopes=["https://www.googleapis.com/auth/androidpublisher"]
    )
    edits = build("androidpublisher", "v3", credentials=creds, cache_discovery=False).edits()

    edit = edits.insert(packageName=PACKAGE, body={}).execute()["id"]
    print(f"Uploading {aab.name} ({aab.stat().st_size // 1024} KB)")
    media = MediaFileUpload(str(aab), mimetype="application/octet-stream", resumable=True)
    bundle = edits.bundles().upload(packageName=PACKAGE, editId=edit, media_body=media).execute()
    code = bundle["versionCode"]
    print(f"Uploaded: version code {code}")

    listings = edits.listings().list(packageName=PACKAGE, editId=edit).execute().get("listings", [])
    languages = [listing["language"] for listing in listings] or ["en-US"]
    release = {
        "name": version,
        "versionCodes": [str(code)],
        "status": "completed",
        "releaseNotes": release_notes(version, languages),
    }
    for n in release["releaseNotes"]:
        print(f"What's new ({n['language']}):\n{n['text']}\n")
    edits.tracks().update(
        packageName=PACKAGE, editId=edit, track=track, body={"track": track, "releases": [release]}
    ).execute()
    edits.commit(packageName=PACKAGE, editId=edit).execute()
    print(f"Sent {version} to the '{track}' track; it goes out to testers after Google's review.")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
