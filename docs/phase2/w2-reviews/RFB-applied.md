# RFB applied: review-fix pass for R02, R04, R05, R06 (F-1 only), R07, R01 F-03 (D-057) and RULEBOOK 1.3 items

Scope: `announce_list.rs`, `magnet_metainfo.rs`, `web_utils.rs`, `torrent_metainfo.rs`, `api_compat.rs`, `makemeta.rs`, `clients.rs`. Upstream bugs and deviations: `UPSTREAM_BUGS.md` and `DEVIATIONS.md` (appended lines only). Line numbers are approximate after the edits; the anchors are the reference.

## R02 (announce_list.rs, magnet_metainfo.rs)
- R02 announce_list 315, 328, 330 (`[no-equivalent: already imported]` on repeated project headers) → applied (no change): RULEBOOK 1.3 item 17 defines the tag for a repeated project header.
- R02 announce_list 589 (SAFETY text says what, not why) → applied: SAFETY now says why it is sound and cites UB-announce_list-001.
- R02 announce_list 710 (`[gap: stl std::none_of]`) → applied: tag removed; `!self.trackers_.iter().any(is_same)` is the 1.3 item 16 form.
- R02 announce_list 725 (DEVIATIONS announce_list.001 `<line>` stale) → not applied: `<line>` is informational (§8), and DEVIATIONS.md is append-only.
- R02 magnet_metainfo 455-478 (`back_inserter` encoded into a temporary, rule-violation) → applied: RULEBOOK 1.3 item 2, `tr_urlPercentEncode(shim::back_inserter(&mut buf), …)` directly; the three `[gap]` tags removed; no new DEV entry (the workaround is gone).
- R02 UPSTREAM_BUGS UB-announce_list-001 (amend why-bug) → applied: CORRECTION line appended.
- R02 UPSTREAM_BUGS UB-magnet_metainfo-002 (add consumer torrents.cc:50) → applied: CORRECTION line appended.
- R02 UPSTREAM_BUGS UB-magnet_metainfo-001 (arm64 note) → applied: CORRECTION line appended.
- R02 UPSTREAM_BUGS five blocks (fields on consecutive lines) → not applied: UPSTREAM_BUGS.md is append-only (§3.2); the field layout question is R-d (rulebook, COORD).

## R04 (torrent_metainfo.rs)
- R04 1352 (`info_dict_begin_.is_empty()` on a raw slice pointer, rule-violation) → applied: `.len() == 0` (metadata read, no deref, no unsafe).
- R04 1937 (`unsafe { slice_from_raw_parts }` with no need, rule-violation) → applied: `self.parse_benc(&contents[..], error.as_deref_mut())`; the SAFETY note and unsafe removed; `error` passed as `error.as_deref_mut()` (R4.24).
- R04 870 and 1050 (suspected upstream bug not recorded, rule-violation) → applied: `UB-torrent_metainfo-003` added to UPSTREAM_BUGS.md; anchors above both `else if` branches.
- R04 1322 (`bformat!` argument not wrapped in `B`, rule-violation) → applied: `B(self.file_subpath_.sv())`; CORRECTION torrent_metainfo.004.
- R04 1377 (`let mut sorted_paths` never mutated, cosmetic) → applied: `mut` removed.
- R04 1920 (`mut error` never reassigned, cosmetic) → not applied: `error.as_deref_mut()` takes `&mut self` and is called twice, so the binding must be `mut` (rustc requires it).
- R04 384 (`pub` on `BasenameFormat` from a private section, cosmetic) → not applied: R2.3 is open (RB-7, COORD decision); the precedent (`ParserStack__ParentType`) is `pub`.

## R05 (api_compat.rs)
- R05 1 (`JsonRpc::` qualifier kept, rule-violation) → applied (already conforms): no `JsonRpc::` in translated code (grep: 0 hits outside `//|` lines); RULEBOOK 1.3 item 11 is met by `Error::Code`, `Error::SUCCESS`, `Version`.
- R05 2 (`iter->second` via `vec_[iter].1` with gap tags, rule-violation) → applied: RULEBOOK 1.3 item 14, `entry_at_mut(iter).1` / `entry_at_mut(x).1` at all six sites; six gap tags removed.
- R05 3 (iterator held across `replace_key` through the same pointer, wrong-behaviour latent UB) → applied: RULEBOOK 1.3 item 12, index loop with `entry_at(i).0` (key copied out), `replace_key` through the pointer, and `entry_at_mut(i).1` re-read for `convert_keys`; CORRECTION api_compat.001.
- R05 4 (enumerator consts Tr4/Tr5 grouped after `};`, rule-violation) → applied: RULEBOOK 1.3 item 18, each const in its own `impl Style` right after its `//|` line.
- R05 5 (`use std::collections::VecDeque;` before `<array>`, rule-violation) → applied: moved after `//| #include <deque>`.
- R05 6 (`((wanted_iter as isize) - 0) as usize`, cosmetic) → applied: `wanted_iter`.
- R05 7 (`[gap: implicit conversion of an unscoped enum …]` misapplied, cosmetic) → applied: RULEBOOK 1.3 item 13 (tags only); both tags removed.
- R05 api_compat.002 / .003 (justified compile deviations) → no change needed.
- R05 `[gap: std::initializer_list parameter]` (item 16 row) → applied: tag removed (`&[tr_quark]`).

## R06 (web_utils.rs, F-1 only)
- R06 F-1 (`BackInsertIter` narrowed to `&mut Vec<u8>`, rule-violation) → applied: RULEBOOK 1.3 item 2, `tr_urlPercentEncode` and `tr_urlPercentEncode__2` generic over `BackInsertIter: shim::OutputIt<u8>` (`pub unsafe fn`, SAFETY notes); `out.push` → `out.put`; the `bwrite!` fmt call → `shim::copy(&bformat!(…), out)` (DEV web_utils.001 CORRECTION); magnet_metainfo callers adapted (see R02 above); `web_utils.005` WITHDRAWN and its gap and tag removed.

## R07 (makemeta.rs)
- R07 1 (`TorrentFile` without `Clone`/`Debug`, rule-violation) → applied: `#[derive(Clone, Debug)]` (R4.2.3).
- R07 2 (`tr_metainfo_builder` without `Debug`, rule-violation) → applied: `#[derive(Debug)]`.
- R07 3 (`move` on the inner closure, rule-violation) → applied: `make_checksums` rewritten to the item 16 form (`std::thread::spawn` returning `JoinHandle<tr_error>`); no inner closure remains. No callers exist in the crate (grep).
- R07 4 (`left_in_piece -= n_read` in u32, rule-violation) → applied: `(left_in_piece as u64).wrapping_sub(n_read) as u32` (R4.18.2).
- R07 5 (`copy_n` into back-inserter as an untagged iterator chain, rule-violation) → applied: index loop with `push(tr_variant::new__2(webseeds[i].clone()))`.
- R07 6 (`1024 * 16` not wrapping, rule-violation) → applied: `1024u32.wrapping_mul(16)`.
- R07 7 (race: `checksum_piece_` written by the worker and read from another thread, no UB entry) → applied: `UB-makemeta-003` (kind race) with anchor above the write.
- R07 8 (dead else branch of `walkTree`, no UB entry) → applied (judgement, per the reviewer's lean): `UB-makemeta-004` (kind logic, faithful) with anchor.
- R07 9 (`shim::HasCStr::c_str(&path_buf)` instead of `shim::c_str`, cosmetic) → not applied: `shim::c_str` takes `&[u8]`, so the rule's form needs a slice conversion of the `tr_pathbuf`; the trait form is equivalent (`tr_strbuf.rs` implements it) and changing it is not cheap enough to justify the risk in this pass.
- R07 10 (`1u32 << …` literal suffix, cosmetic) → applied: suffix dropped (R4.18.6; the return type fixes it).
- R07 `[gap: stl std::async]` / `std::log2` / `std::clamp` / `std::lround` (item 16) → applied: gap tags removed; the code already matched the rows (`log2`, C++-order clamp, `round() as i64`), the async row is applied as in finding 3.

## R01 F-03 (clients.rs, D-057)
- R01 F-03 site, blizzard `int(id[3] + 1)`, `int(id[4])` (line 609) → applied: DEVIATIONS `clients.011` (platform), `// [deviation: clients.011]` above the code; no code change.
- R01 F-03 site, style branch `id[3] <= b'3'` (line 782) → applied: `clients.012` (platform), tag above the branch; no code change.
- R01 F-03 site, BitSpirit `peer_id[1] as i32` (line 1193) → applied: `clients.013` (platform), tag above SAFETY (same order as clients.009); no code change.

## RULEBOOK 1.3 items
- Item 1 (char through fmt → `shim::B(&[c])`): already applied in clients.rs (RFA); no `as char` left in these modules (grep: 0). No change in this pass.
- Item 2 (output iterators): applied in magnet_metainfo.rs (3 sites) and web_utils.rs (`tr_urlPercentEncode`, `__2`, F-1).
- Item 3 (`std::hash` form): not in these modules (net only).
- Item 4 (no `unimplemented!`/`todo!`/`panic!` in translated code): grep over the seven files: 0 occurrences.
- Item 5 (labelled continue-wrap): magnet_metainfo.rs:271 already uses `'lp` / `'cont` labels; conforms.
- Item 6 (`else if` with init): no occurrence in these modules; conforms.
- Item 7 (free `std::begin/end/size/empty`): already done; no change.
- Item 8 (`char*` C-string buffer): clients.rs done in RFA; no other site in these modules.
- Item 9 (adjacent string literals, `copy` into `std::array`): no remaining tag in these modules needs it; no change.
- Item 10 (local class in a function body): no output change; not applied in this pass.
- Item 11 (flatten top-level namespaces, `JsonRpc`): applied (already conforms in api_compat.rs; see R05 1).
- Item 12 (index loop for mutate-while-iterating): applied in api_compat.rs (R05 3).
- Item 13 (tags only: enum→tr_variant impl, `visit` lambdas): applied in api_compat.rs (tags removed); `visit` lambdas are already the struct form.
- Item 14 (`entry_at` / `entry_at_mut`): applied in api_compat.rs (six sites).
- Item 15 (string value macro → `const NAME: &[u8]`): conforms; `TR_NAME` is `pub const TR_NAME: &[u8] = b"Transmission";` (stubs/session.rs), and the `created_by` value uses `[TR_NAME, &b"/"[..], LONG_VERSION_STRING].concat()`.
- Item 16 (STL rows): applied in announce_list.rs (`replace` → `splice`, `none_of`), makemeta.rs (`async`, `log2`, `clamp`, `lround`, `copy_n` into back-inserter), api_compat.rs (`initializer_list` → `&[T]`).
- Item 17 (`[no-equivalent: already imported]`): conforms; tags used in the seven files are defined by the rule.
- Item 18 (enumerator consts after their `//|` line): applied in api_compat.rs (`Style`). Not applied in torrent_metainfo.rs (`BasenameFormat`, `State`), where item 18 is not in this pass's output-changing list; the placement question is also RB-1 (COORD).
- Item 19 (local `unique_ptr` guard): net only.

## Rulebook problems reported (not edited: COORD owns RULEBOOK.md)
- R04 RB-1 to RB-7 (torrent_metainfo): enum const placement (R4.23), `unsafe` tag/SAFETY order (§7 vs §8), R4.5 data-bearing base, R4.15 rows for `copy_n` / `adjacent_find` / `tuple_size_v`, R5.1 `B` wrapper for lossless Display, R4.26 header class, R2.3 `pub` for private-section nested types.
- R05 RB-1 to RB-6 (api_compat): no `entry_at` mapping for a position from `find()` (now item 14), §2.3 nested namespace, R4.23 consts, `visit` lambda form, index-loop rule (now item 12), enum→tr_variant glue (now item 13).
- R06 RB-1 to RB-5 (web_utils): `remove_suffix` `-` vs `wrapping_sub`, output-iterator glue (now item 2), anchor vs SAFETY order (RB-3), anonymous-namespace tag placement, R4.1 vs R4.13 row 2 overlap.
- R07 RB1 to RB7 (makemeta): `back_inserter` / `cbegin` row, constant unsigned folding (R4.18.3), dead branch as suspected bug (§3.2), R4.20 macro wording, R4.8 trailing `this` placement, `HasCStr` signature in shim.md, `std::async` row (now item 16).
- R02 R-a to R-d (announce_list, magnet_metainfo): tags for repeated project headers (now item 17), gap vs compile deviation (resolved by item 2), `none_of` / `replace` / `back_inserter` rows (now item 2 and 16), UPSTREAM_BUGS field layout.

## Verification
- `target/host/debug/line-check --upstream upstream` on the seven files: OK (2 sections each).
- `scripts/dev.sh cargo check -p libtransmission --tests`: clean, no warnings.
