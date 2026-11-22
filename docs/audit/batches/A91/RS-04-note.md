# RS-04 note (A91, torrent.rs)

Done (commit 12352620): `Speed`-like `CumulativeCount::reduce` uses `saturating_sub`; `did_files_disappear` uses `unwrap_or_else`; `tr_torrentSetAnnounceList` uses `is_some_and`; `is_piece_transfer_allowed` limit check uses `is_some_and`; `torrentCallScript` takes `&[u8]` (callers pass `&Vec<u8>`, coerces, no other file changed).

Skipped (reason in RS-04-map.md): all enums, Option sentinels, Result out-params, slices of raw `(ptr,n)`, S4-S7 helpers and macro merge, mem::take (not in torrent.rs), S11 test helpers (tests outside granted files), hot-spot splits (would reorder `//|` / effects, D-19050; raw-receiver paths RW-19b). Alias `tr_torrent__Speed` kept (Rust line of an upstream `//|` using).

Rests (need lines in other files): `&Vec<u8>` to `&[u8]` for `file_subpath`, `webseed`, `name`, `comment`, `creator`, `source`, `errmsg`: callers use `.as_slice()` (str_as_str unstable on `&[u8]`): inout.rs:260, resume.rs:356,694,696, rpcimpl.rs:763,765,799,827 and others; enum types for verify state/ctor mode/priority/limits/completeness: uses in session.rs, rpcimpl.rs, peer_mgr.rs, torrent_ctor.rs.

Unsafe in torrent.rs: 202 before, 202 after (SAFETY 197/197).
Tests: `cargo test -p libtransmission --lib -- torrent move rename resume`: 175 passed before and after, identical name lists. fmt --check clean; cargo check --workspace --all-targets rc=0. No existing test line changed.
