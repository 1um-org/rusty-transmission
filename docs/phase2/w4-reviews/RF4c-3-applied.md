# RF4c-3 applied: VR4c findings F1-F3 (P2W4 sub-wave 4c)

Source: docs/phase2/w4-reviews/VR4c.md (F1, F2, F3). Rulings: D-084 (C2, C1-C6), D-085.

## Applied

- **F1 (handshake.201 tags, 14 sites).** Added `// [deviation: handshake.201]` directly above the `// SAFETY:` line (tag, SAFETY, code order per D-068(a)) for `done`, `read_yb`, `read_vc`, `read_crypto_select`, `read_pad_d`, `read_handshake`, `read_peer_id`, `read_ya`, `read_pad_a`, `read_crypto_provide`, `read_pad_c`, `read_ia`, `fire_done`, `fire_timer` in crates/libtransmission/src/handshake.rs. No code or `//|` lines changed.
- **F2 (stale line numbers).** Rewrote the `current tag lines` list in the CORRECTION handshake.001 entry (DEVIATIONS.md:704) from the current file. Only the line numbers changed.
- **F3 (magnet parameter form).** `tr_torrentGetMagnetLink` and `tr_torrentGetMagnetLinkToBuf` in crates/libtransmission/src/torrent_magnet.rs take `tor: *const tr_torrent` (C form `tr_torrent const* tor`, transmission.rs:1502/1508). The body of `tr_torrentGetMagnetLink` dereferences inside `unsafe { (*tor).magnet() }` with a SAFETY note. The ToBuf caller passes the pointer through unchanged. No other callers exist.

## Counts

- F1: 14 tags added (handshake.201 now appears at 14 sites).
- F2: 1 CORRECTION line rewritten.
- F3: 2 signatures and 1 body changed.

## Evidence

- `ci-logs/ci-run-p2w4-RF4c-3.log`: `scripts/ci.sh`, rc 0, CI PASSED. line-check OK for handshake.rs (2 sections, 1235 lines) and torrent_magnet.rs (2 sections, 467 lines). count-unsafe TOTAL unsafe=1731 SAFETY=1717.
- `ci-logs/cargo-test-p2w4-RF4c-3.log`: `cargo test --workspace` in the dev container, 470 passed / 0 failed / 9 ignored.
- `ci-logs/pass-compare-p2w4-RF4c-3.log`: 33 files, 293 expected / 293 passed / 0 failed / 0 missing / 7 extra.

Note: a host-side `cargo test` fails because cmake is missing on the host (tr-libevent-sys build script). The run was done inside the dev container via `scripts/dev.sh`, as CI does.
