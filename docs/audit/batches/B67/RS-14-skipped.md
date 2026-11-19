# RS-14 skipped items (B67-SH, after round 2)

| item | module | reason |
|---|---|---|
| `_PATH_MOUNTED: &CStr` | sys.rs | public `*const c_char` const with no caller (file_capacity.rs mentions it only in `//|` comments); a type change is an API change with no gain (DC-03 decides unused public API). Pinned by the sys golden |
| `ParseFlags` enum, one writer trait, depth cap into Reader | rapidjson.rs | `ParseFlags(u32)` is public and `Reader::parse` takes it in 15+ callers; the single writer trait is rewrite A08 (variant_json.rs); the depth cap is `Reader::with_max_depth` already (nothing left to move) |
| writer prefix / End* dedup across the two writers | rapidjson.rs | already one implementation: both writers are `WriterBase` plus `writer_impl!` (nothing left to dedup) |
| `let _ = is_string` | rapidjson.rs | absent from the code: `is_string` is used by a `debug_assert!` in `prefix` |
| `HasCStr for Vec<u8>` | strings.rs | not redundant: `tr_sys_path_exists__2` and `tr_sys_dir_create__2` (blocklist, platform, resume, session, torrent_magnet) bound on `HasCStr` and pass `&Vec<u8>`; removing it breaks 20+ call sites (tried, reverted) |
| `SV_NPOS -> Option<usize>` | strings.rs | about 40 call sites in 15 files incl. test assertions on `SV_NPOS`/`usize::MAX`; test assertions stay untouched |
| closure accessors `with/with_mut`, `with_deleter` change | ptr.rs | additive API with no caller = YAGNI |
| `/dev/urandom` File kept open | random.rs | changes fd lifetime and failure timing (behaviour) |
| `transmission.rs` enum macro, `Default` merges, `tr_file_view` Default, `tr_eta` Option | transmission.rs | 1:1 module: each moves code out from under its `//|` lines or ripples into held files (D-7102 applies to transmission.rs, which has 1650 `//|` lines). The unused `use libc;` was removed (its neighbours and every `//|`/`//@` line are identical); `use crate::tr_macros::*;` is NOT unused (TrInet6AddrStrlen, tr_peer_id_t) |
| `tr_macros.rs` cfg consts, usize length constants | tr_macros.rs | 1:1 module (`//|` lines), D-7102 |
| `tr_popcnt` namespace struct to fn | tr_popcount.rs | 1:1 module, D-7102 |
| `tr_getopt` cursor, `process::exit`, duplicate consume blocks, `maxWidth`, split | tr_getopt.rs | 1:1 module; daemon.rs (track C) uses `tr_optind`; D-7102 |
| `tr_assert` one definition per macro | tr_assert.rs | 1:1 module, D-7102 |
| `fmt_runtime` split | fmt.rs | a single `match`; the spec parsing (the complex part) was extracted in round 1 (`take_digits`, `parse_spec`) |
| `fmt.rs:8-65` OutputIt/format_to_n/BytePtr, `shim/iter.rs` | fmt.rs, iter.rs | UNS-03 owns the unsafe |
| `tr_strbuf.rs`, lib.rs header | | RW-01 / RS-01 |
| gtest macro bodies | gtest.rs | the macros stay (per-site `file!()`/`line!()`); only the ULP helpers became one generic (done) |

Done in round 1 and round 2: see RS-14-fixer-note.md. Round 1 claimed `wide.rs` was rewritten (RW-17): wrong (RW-17 is the session C-API; shim-core.md:75 says wide is not a rewrite), so `From<u64>`/`fill(0)` were done in round 2.
