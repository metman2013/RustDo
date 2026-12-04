"""End-to-end encryption (RustDo 0.6: shared lists; 0.6.1: accounts), as in RustDo's src/e2e.rs.

A list shared from RustDo 0.6 on has a 24-character secret as its code. The hub only ever
sees an id made from it; each item's contents are sealed with XChaCha20-Poly1305, bound
to the item's kind and id. Older 8-character codes aren't secrets: those lists aren't
encrypted.
"""

from __future__ import annotations

import base64
import hashlib
import hmac
import json
import os
from typing import Any

from nacl.bindings import (
    crypto_aead_xchacha20poly1305_ietf_decrypt,
    crypto_aead_xchacha20poly1305_ietf_encrypt,
)
from nacl.exceptions import CryptoError

SECRET_LEN = 24
ALPHABET = "ABCDEFGHJKMNPQRSTUVWXYZ23456789"
_SALT = b"rustdo-e2e-v1"
_VERSION = 1


class Unreadable(Exception):
    """An item that can't be opened (wrong code, changed on the way, newer format)."""


def parse_secret(text: str) -> str | None:
    """The secret in a code or link, normalized; None for an old 8-character code."""
    text = text.strip()
    if "#" in text:
        text = text.rsplit("#", 1)[1]
    for prefix in ("join=", "sync="):
        if text.startswith(prefix):
            text = text[len(prefix):]
    code = "".join(c for c in text if c.isascii() and c.isalnum()).upper()
    if len(code) == SECRET_LEN and all(c in ALPHABET for c in code):
        return code
    return None


def _derive(secret: str, info: bytes) -> bytes:
    """HKDF-SHA256 with one block of output (32 bytes)."""
    prk = hmac.new(_SALT, secret.encode(), hashlib.sha256).digest()
    return hmac.new(prk, info + b"\x01", hashlib.sha256).digest()


def list_id(secret: str) -> str:
    """What the hub files the list under."""
    return _derive(secret, b"list id")[:16].hex()


def key(secret: str) -> bytes:
    return _derive(secret, b"item key")


def account_id(secret: str) -> str:
    """What the hub files an encrypted account (RustDo 0.6.1) under."""
    return _derive(secret, b"account id")[:16].hex()


def account_key(secret: str) -> bytes:
    return _derive(secret, b"account key")


def _aad(kind: str, item_id: str) -> bytes:
    return f"rustdo/{kind}/{item_id}".encode()


def seal(k: bytes, kind: str, item_id: str, data: Any) -> Any:
    if data is None:
        return None
    nonce = os.urandom(24)
    plain = json.dumps(data, separators=(",", ":")).encode()
    sealed = crypto_aead_xchacha20poly1305_ietf_encrypt(plain, _aad(kind, item_id), nonce, k)
    return {"e2e": _VERSION, "n": base64.b64encode(nonce).decode(), "c": base64.b64encode(sealed).decode()}


def open_item(k: bytes, kind: str, item_id: str, data: Any) -> Any:
    if data is None:
        return None
    if not isinstance(data, dict) or data.get("e2e") != _VERSION:
        raise Unreadable("not encrypted, or made by a newer RustDo")
    try:
        nonce = base64.b64decode(data["n"])
        sealed = base64.b64decode(data["c"])
        plain = crypto_aead_xchacha20poly1305_ietf_decrypt(sealed, _aad(kind, item_id), nonce, k)
        return json.loads(plain)
    except (KeyError, ValueError, CryptoError) as e:
        raise Unreadable(str(e)) from e
