# P2W2 verification review VR2: review-fix pass (RFB) at HEAD

Reviewer: VR2 (role R, verification). Scope: `announce_list.rs`, `magnet_metainfo.rs`, `torrent_metainfo.rs`, `makemeta.rs`, `api_compat.rs` (crates/libtransmission/src/). Reviewed the state at HEAD 8326ccc (src files unchanged since a33db86, the RFB commit). Inputs: R02, R04, R05, R07, RFB-applied.md, RULEBOOK.md core 1.3, rulebook-1.3-changes.md, D-056, D-057. Nothing edited except this file. Cargo not run. `line-check` binary run on HEAD copies (not cargo): OK for all five files. The torrent_metainfo enumerator-const point (item 18, `BasenameFormat`/`State`) is excluded per the brief (another worker).

## Verdicts

| File | Verdict | wrong-behaviour | rule-violation | cosmetic |
|---|---|---|---|---|
| `announce_list.rs` | sign-off | 0 | 0 | 1 |
| `magnet_metainfo.rs` | sign-off | 0 | 0 | 0 |
| `torrent_metainfo.rs` | sign-off (item 18 point excluded) | 0 | 0 | 0 |
| `makemeta.rs` | reject | 1 (latent) | 0 | 0 |
| `api_compat.rs` | sign-off | 0 | 0 | 1 |

Remaining findings: 1 wrong-behaviour (latent), 0 rule-violation, 2 cosmetic in source, plus 2 cosmetic DEVIATIONS `<line>` staleness notes.

## Remaining findings

| Ref | Rule | Problem | Severity |
|---|---|---|---|
| `makemeta.rs:70-87` (`make_checksums`) | item 16 (`std::async` → `std::thread::spawn`); §3.1; R4.7 | The mapping is applied, but it drops the observable property of the C++ `std::future` returned by `std::async`: its destructor blocks until the task finishes. The returned `JoinHandle` detaches on drop while the spawned thread still holds `this__p` (a raw pointer to the builder). Upstream `create.cc:268` declares `builder` before `future`, so a caller that drops the future unjoined would let the thread outlive the builder (use-after-free). No caller exists in the crate yet (`utils/create.cc` is not translated, `crates/utils/src/create.rs` absent), so the defect is latent. Fix within the rule: wrap the handle in a local guard struct with `Drop` that joins a not-yet-joined thread (R4.7 RAII guard), with `.get()` mapped to `.join().unwrap()` through the guard. Also record the change in the `create.rs` translation. | wrong-behaviour (latent) |
| `announce_list.rs:550` | R4.18.3 (unsigned `+` → `wrapping_add`) | `pos + Oldval.len()` is plain usize addition. Cannot overflow here (pos < announce.len()); mechanically `pos.wrapping_add(Oldval.len())`. | cosmetic |
| `api_compat.rs:1566` | R4.18.3 | `let mut it: usize = 0 + 1;` is an unwrapped unsigned `+` (the `std::next` of `begin`). Mechanically `0usize.wrapping_add(1)`, or `1`. The index-loop `it += 1` at 1584 follows the item-12 example and is accepted. | cosmetic |
| `DEVIATIONS.md:246` (DEV announce_list.001) | §8 `<line>` | `<line>` is 719; the tag is at announce_list.rs:722. Informational; a CORRECTION line would fix it. | cosmetic |
| `DEVIATIONS.md:260` (DEV makemeta.001) | §8 `<line>` | `<line>` is 581; the tag is at makemeta.rs:575. Same as above. | cosmetic |

## Item-by-item confirmation (RFB)

Verified in the HEAD source against the rule text and upstream unless noted.

- **announce_list.rs**: 315/328/330 kept `[no-equivalent: already imported]`: accepted, because RULEBOOK R4.26 now names "repeated project header" for that tag (item 17). 589 SAFETY now states why, cites UB-announce_list-001: accepted (CORRECTION at UPSTREAM_BUGS.md:474). 710 gap removed, `!self.trackers_.iter().any(is_same)`: correct (item 16; upstream `none_of` at announce-list.cc:233). 725 DEV `<line>`: not applied, accepted (cosmetic; see table). UPSTREAM_BUGS field layout: not applied, accepted (§3.2 append-only; COORD R-d). `announce_to_scrape` (spot-check): `rposition` for `rfind`, `sv_find(...) == 0` for `find(Oldval,pos) == pos`, `splice` for `replace`: equivalent to announce-list.cc:147-149. `next_unique_id` (spot-check): `Global` + `unsafe { get() }`, `wrapping_add`, SAFETY present: equivalent to announce-list.cc:166-170. `none_of` region: correct.
- **magnet_metainfo.rs**: the three `back_inserter` sites now call `tr_urlPercentEncode(shim::back_inserter(&mut buf), …, true)` inside `unsafe` with SAFETY (magnet_metainfo.rs:458, 469, 480). The callee is `pub unsafe fn` generic over `shim::OutputIt<u8>` (web_utils.rs:128), so `unsafe` at the call is required; the SAFETY text is accurate. The explicit `true` is R4.12. `BackInserter<tr_strbuf<u8,N>>` implements `OutputIt<u8>` (shim/iter.rs). Gap tags removed; no DEV needed (no temporary). Spot-checks `magnet()` (magnet-metainfo.cc:170-193), `parseMagnet` head (:218-226), and `set_name` / `add_webseed` (their upstream bodies in magnet-metainfo.cc): match. Labels/`'cont` (item 5) accepted per RFB. `DEV magnet_metainfo.002` still tagged at :641.
- **torrent_metainfo.rs** (excluding item 18): 1352 `len() == 0` on raw slice pointer: correct (no deref needed, `*const [T]::len` reads metadata). 1937 `slice_from_raw_parts` removed; `self.parse_benc(&contents[..], error.as_deref_mut())`: correct (torrent-metainfo.cc:694 spot-check). 870 and 1050 `UB-torrent_metainfo-003` present (UPSTREAM_BUGS.md:478), anchored: accepted. 1322 `B(self.file_subpath_.sv())` with CORRECTION torrent_metainfo.004: accepted. 1377 `mut` removed: accepted. 1920 `mut error` kept: accepted (R4.10 `let mut` for a non-const local; `as_deref_mut` takes `&mut self`). 384 `pub` on `BasenameFormat` nested type from a private section: not applied, accepted as cosmetic and open for COORD (R2.3 is silent on nested private types; `ParserStack__ParentType` precedent). `unsafe`: 54 lines, 54 SAFETY, each directly above. Spot-checks: `finishInfoDict` and `addFile` (invalid path branch): match upstream (:462, :480).
- **makemeta.rs**: item 15: `TR_NAME` is a forward stub (stubs/session.rs:14, D-022; session.h:12), used as `[TR_NAME, &b"/"[..], LONG_VERSION_STRING].concat()` at makemeta.rs:1004 (makemeta.cc:306): conforms to item 15. Item 16: `std::log2`→`f64::log2`, `std::clamp` in C++ order (`v < lo ? lo : hi < v ? hi : v`), `std::lround`→`round() as i64`, `1024u32.wrapping_mul(16)` (R4.18.3), `std::async`→`thread::spawn` (see finding). `copy_n` into a `tr_variant` back-inserter (`webseeds_vec`): index loop with `tr_variant::new__2` per element; `shim::copy_n` needs `T: Copy` and cannot convert elements, so the loop is the only faithful form (R07 finding 5 option 1): accepted. `TorrentFile` `derive(Clone, Debug)` and `tr_metainfo_builder` `derive(Debug)`: all field types derive Debug (torrent_files.rs, announce_list.rs, block_info.rs), no `Clone` on the builder (copy deleted): accepted. Spot-checks `make_checksums` (finding), `blocking_make_checksums` loop (:786-830; `(left_in_piece as u64).wrapping_sub(n_read) as u32`, `checksum_piece_` UB-makemeta-003 anchor present): match. `walkTree` else branch: UB-makemeta-004 present (UPSTREAM_BUGS.md:496); dead-code reasoning checked against makemeta.cc:66-71 and :100-103: accepted. `UB-makemeta-003` (race, makemeta.h:56-65): accepted. `HasCStr::c_str(&path_buf)` not changed (R07 9): accepted (shim::c_str takes `&[u8]`, shim/strings.rs:128). `1u32` suffix dropped (R4.18.6, return type fixes it): accepted.
- **api_compat.rs**: item 11: no `JsonRpc::` outside `//|` lines (grep 0). `JsonRpc::Error::Code` → `Error::Code` resolves to `pub mod Error` in the rpcimpl forward stub (stubs/rpcimpl.rs:6); `Version` → `pub const Version` (stubs/rpcimpl.rs:4): conforms. Item 14: `entry_at`/`entry_at_mut` defined once (variant.rs:433-438); the six `iter->second` sites use `entry_at_mut(iter).1` / `(x).1`; no `vec_[` left in api_compat.rs; gap tags removed: conforms. Item 12 index loop (api_compat.rs:1355-1388): sound. Reasons: (1) `replace_key` only rewrites `vec_[i].0` in place (variant.rs:266-283, matching variant.h:134-149 `iter->first = new_key`), so no reordering or reallocation and the index sequence equals the range-for sequence; (2) the key is copied out before `replace_key`, and the child is re-read through `val__p` after it; (3) no reference from the loop is live across the mutation; (4) every `unsafe` has its SAFETY line (count 9/9). Item 18 `Style` consts each after their own `//|` line in `impl Style` blocks (api_compat.rs:22-27), struct after `//| };`: conforms (R4.23). Item 13 tags removed, enum→tr_variant impls (`Error::Code`, `tr_encryption_mode`) kept as glue: conforms. Item 16 `initializer_list` → `&[tr_quark]`: conforms. Line 28 `Style::Tr4.0 + 1` (implicit enumerator value, R4.23): accepted. `use std::collections::VecDeque` moved after `#include <deque>` (R4.26): conforms. Spot-checks `convert_keys` (upstream :664-690), `convert_files_wanted_response` (upstream :762-792), `guess_error_code` (upstream :412-426): match.

## Global greps (five files at HEAD)

- `unimplemented!` / `todo!` / `panic!` in translated code: 0 (stubs/*.rs use `unimplemented!` as forward stubs under D-022, allowed).
- `unsafe` vs `// SAFETY:`, each SAFETY directly above its `unsafe`: announce_list 6/6, magnet_metainfo 6/6, torrent_metainfo 54/54, makemeta 5/5, api_compat 9/9.
- `JsonRpc::` outside `//|`: 0. `vec_[` in api_compat.rs: 0. `as char` on C char values: 0. Gap tags left in these four files: 0. torrent_metainfo gap tags: 635/1828 (stored string_view, R4.15), 1154 (`tuple_size_v`), 1387 (`adjacent_find`); the last two have no rule row (R04 RB-4), accepted as gaps.

## Notes for the orchestrator (not findings)

- `create.rs` (not yet translated) must map `create.cc:268-285`: `future.wait_for(...)` polling → `JoinHandle::is_finished()` plus a sleep, and `future.get()` → `join().unwrap()`. Its `builder` must outlive the handle. Tie this to the makemeta guard fix above.
- `web_utils.rs:183` (outside this review's scope): `tr_urlPercentEncode(out, shim::slice_from_raw_parts(digest.as_ptr(), digest.len()), true)` inside `unsafe`, where `digest` is a plain `&tr_sha1_digest_t`; `digest.as_slice()`-style safe form is available. Same pattern as R04 1937.
- Rule item 16 does not say how `std::async` futures are dropped or polled; add a row (R07 RB7).
- `TR_NAME` lives in `stubs/session.rs`; Phase 3 needs `src/stubs/` empty, so the constant moves to the session translation.

## Commit

Only this file. Commit: `git commit -m "P2W2 VR2: verification review of RFB (announce_list, magnet_metainfo, torrent_metainfo, makemeta, api_compat)" -- docs/phase2/w2-reviews/VR2.md`.
