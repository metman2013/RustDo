# Post-quantum encryption (for later)

Looked at on 2026-12-29, at 0.7.13. **Not scheduled**: the risk today is small. From reading
the code, not a security audit.

## Where it stands

- **Shared and synced contents** (`src/e2e.rs`): XChaCha20-Poly1305 with a 256-bit key made
  by HKDF-SHA256 from a shared secret. No public-key encryption, so nothing for Shor's
  algorithm to break.
- **The secret**: 24 characters from an alphabet of 31, about 119 bits. Fine in practice, but
  below 128 bits, and well short of 256.
- **HTTPS from the installed apps**: rustls with `ring`, which has no post-quantum key
  exchange. Recorded traffic could one day show what the hub sees (ids, times, kinds), not
  the contents.
- **Signatures** (APK, Store, apt): conventional. Forging one needs a quantum computer at
  that moment, so recorded data is no use.
- **8-character codes** (before 0.6, or an older hub): not end-to-end encrypted at all.

## If we do it, in this order

1. **256-bit secrets for new shares.** About 52 characters, so carried by the link or QR code.
   Needs a new `VERSION` in `src/e2e.rs`, with version 1 still readable (existing lists and
   codes keep working). Everyone sharing needs the new version first.
2. **Hybrid key exchange (X25519MLKEM768) in the installed apps.** Means rustls with
   `aws-lc-rs` instead of `ring`: check that it builds on Windows, Linux and Android, and what
   it adds to the size. Check that hub.rustdo.app offers it (not tested yet).
3. **Signatures**: wait for Google, Microsoft and apt.

Until 1 and 2 are done, don't call RustDo "post-quantum" in the store texts.
