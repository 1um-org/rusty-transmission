# RS-04 note (A91, torrent.rs)

Done (commit 12352620): `Speed`-like `CumulativeCount::reduce` uses `saturating_sub`; `did_files_disappear` uses `unwrap_or_else`; `tr_torrentSetAnnounceList` uses `is_some_and`; `is_piece_transfer_allowed` limit check uses `is_some_and`; `torrentCallScript` takes `&[u8]` (callers pass `&Vec<u8>`, coerces, no other file changed).

Skipped (reason in RS-04-map.md): all enums, Option sentinels, Result out-params, slices of raw `(ptr,n)`, S4-S7 helpers and macro merge, mem::take (not in torrent.rs), S11 test helpers (tests outside granted files), hot-spot splits (would reorder `//|` / effects, D-19050; raw-receiver paths RW-19b). Alias `tr_torrent__Speed` kept (Rust line of an upstream `//|` using).

Rests (need lines in other files): `&Vec<u8>` to `&[u8]` for `file_subpath`, `webseed`, `name`, `comment`, `creator`, `source`, `errmsg`: callers use `.as_slice()` (str_as_str unstable on `&[u8]`): inout.rs:260, resume.rs:356,694,696, rpcimpl.rs:763,765,799,827 and others; enum types for verify state/ctor mode/priority/limits/completeness: uses in session.rs, rpcimpl.rs, peer_mgr.rs, torrent_ctor.rs.

Unsafe in torrent.rs: 202 before, 202 after (SAFETY 197/197).
Tests: `cargo test -p libtransmission --lib -- torrent move rename resume`: 175 passed before and after, identical name lists. fmt --check clean; cargo check --workspace --all-targets rc=0. No existing test line changed.

## S11 (test DRY): skipped, no test file changed

Located again: `torrent_test.rs` (4 fixture loops, `TorFilenames` at 37), `torrent_queue_test.rs` (fixture loops at 141, 213, 292; `TorFilenames` at 97), `torrents_test.rs` (fixture loops ~347-506; two `Filenames` lists at ~405 and ~469; 51 `expected_log_size += 1`).
All three files are 1:1 ports: every Rust line sits directly under its upstream `//|` line (150 `//|` lines in torrent_test.rs, 500 in the other two). Each copy keeps its own `//|` block (the C++ `std::transform`, `for (auto const& name : TorFilenames)`, the `TorFilenames` / `Filenames` array text, each `++expected_log_size;`). A shared helper, shared list or macro would have to remove or merge those `//|` blocks, or leave `//|` lines with no Rust under them. The rules forbid that, so each extraction was skipped:
- Fixture setup (torrent_test.rs 4x, torrent_queue_test.rs 3x, torrents_test.rs 3x): per-line `//|` interleaving; torrent_test.rs also has `// SAFETY:`-commented `unsafe` in the same blocks, which may not move into a helper (D-685).
- `TorFilenames` / `Filenames` lists: each copy is the Rust line of its own `//|` array text; sharing deletes one.
- `expected_log_size += 1` x51: each is the Rust line of `//|     ++expected_log_size;`; replacing it with a macro would only change the line for no gain.
Changed lines of existing tests: none. Baseline/after test runs not needed (no code change); unsafe count unchanged by construction.
