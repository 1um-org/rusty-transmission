# VR5b: verification of RF5b-1 (1c4e7c3) against R5b-1, R5b-2 and D-108, sub-wave 5b evidence

Role R (verification, haiku/low). Checked: R5b-1 (6b85153) and R5b-2 (04953f3) findings against RF5b-1-applied.md and D-108 (a)-(e); the RF5b-1 diff (`git show 1c4e7c3`: resume.rs, stubs/torrent.rs, DEVIATIONS.md), read with `git show -w` for the aliasing hunks and without `-w` for indentation; the DEV locators of every resume./torrent./session. row touched in 5b (locator = tag line in the current code); the BF5b stub change (792e2f0) for locator drift. Precedent: VR5a.md. Read: R5b-common.md, R5b-1.md, R5b-2.md, RF5b-1-applied.md, D-108, D-070..D-072, D-075(e), D-080/D-081, D-093(a), D-097(d), w5-briefs.md (Builds). No file edited except this report and ci-logs/*-p2w5-5b-final.log. No sub-agent, no background process.

## Verdicts

| File | Verdict | Blocking | Other |
|---|---|---|---|
| crates/libtransmission/src/resume.rs | REJECT (cosmetic only) | 0 wrong-behaviour, 0 rule-violation | 1 cosmetic: R5b-1 F2 only partly applied (finding V1) |
| crates/libtransmission/src/stubs/torrent.rs | SIGN-OFF (RF hunks and 5b rows correct) | 0 | the stale torrent.002-.007 locators in this file are reported under DEVIATIONS.md (V2) |
| crates/libtransmission/src/stubs/session.rs | SIGN-OFF (no RF hunk; session.008 row and tag correct) | 0 | 0 |
| DEVIATIONS.md | REJECT (cosmetic, locators only) | 0 wrong-behaviour | 6 stale torrent. locators left by BF5b (finding V2) |

Summary: RF5b-1 applies D-108 (a), (d) and (e) as ruled. The aliasing fix is complete: no `&mut tr_torrent` is live in any load helper, `load_progress` or `load_from_file`, and the forms follow D-070..D-072 (`unsafe { (*tor).m(..) }` with a SAFETY line; shared reborrows `unsafe { &*tor }` only for a read-only call; `tor_ref` only for a log call). The three DEV rows resume.150-152 are present with correct tag lines, and the stub `info_hash_string` now has the upstream type. RF5b-1 introduced no new rule violation. Two cosmetic items stay open: the indentation fix is partial (V1), and the DEVIATIONS locator sweep missed rows of the same stub file (V2).

## Status of each R5b item

| Item | Ruling | Status in RF5b-1 | Verified |
|---|---|---|---|
| R5b-1 F1 fmt to `bformat!` at resume.rs:957 (no tag, no row) | rule-violation, D-108(e) | tag resume.150 at resume.rs:983 (above SAFETY, code 985), DEV resume.150 row at 983 | yes |
| R5b-1 F2 indentation 808-1096 | cosmetic, D-108(e) | partial, see V1 | no (V1) |
| R5b-2 F1 `bformat!` "Couldn't load mtimes" (was :1251) | rule-violation, D-108(e) | tag resume.151 at :1286, row 1286 | yes |
| R5b-2 F2 `bformat!` "Torrent needs to be verified" (was :1306) | rule-violation, D-108(e) | tag resume.152 at :1344, row 1344 | yes |
| R5b-2 F3 / R5b-1 C3 aliasing (`&mut tr_torrent` across `find_file`, `set_*`, `tr_peerMgrAddPex`, `load_checked_pieces`) | D-108(a), D-070..D-072 | fixed: all load helpers take `*mut tr_torrent`; `load_progress` and `load_from_file` take `*mut` and make no `&mut` to the torrent; the 11 `&mut *tor` sites are gone | yes (see RF checks) |
| R5b-2 F4 `info_hash_string` stub returns `&Vec<u8>` (torrent.h:556 `tr_sha1_string const&`) | rule-violation | stub returns `&crate::crypto_utils::tr_sha1_string` (stubs/torrent.rs:783); the one caller (resume.rs:1372) adds `.operator_string_view()` | yes |
| R5b-2 F5 `use crate::bitfield::*;` above the torrent.001 tag | cosmetic | moved above the tag (stubs/torrent.rs:2-8 block, tag at 8) | yes |
| R5b-1 C1 / R5b-2 C2 (`.sv()` on `file_subpath`, resume.500) | D-108(b) | 5c carry, not changed (DEV resume.500 at 882, 934, 1000) | n/a |
| R5b-1 C2 (`impl tr_variant__Val` glue) | D-108(c) | 5c carry, stays in resume.rs | n/a |
| R5b-2 C3 / R5b-1 C5 (BF5b claim, T5b-2 notes) | D-108(d) | correction lines in RF5b-1-applied.md (lines 19-21) | yes |

## RF5b-1 checks (no new rule violation)

- Aliasing forms (D-070..D-072): every torrent member call in the changed helpers is `unsafe { (*tor).m(..) }`, with a SAFETY line directly above it. The only shared reborrows `unsafe { &*tor }` are arguments of `file_list_alignment` and `file_has_list_entry`, which read `file_count`/`file_size` only and end with the call. `tor_ref` (resume.rs:1397, 1414, 1426) is used only by a log macro, and the macro expands to `(tor_ref).name()`. No `&mut` to the torrent is created anywhere in resume.rs (grep `&mut \*tor`, `&mut tr_torrent`: none).
- `load_progress` (resume.rs:1129): the helper write `helper.load_checked_pieces(..)` happens while `tor` is a raw pointer only; the later `(*tor).block_count()` and log calls are raw place expressions. The stub helper (`tr_torrent__ResumeHelper`) holds no torrent reference, so no `&mut` overlaps `*tor`.
- `load_from_file` (resume.rs:1366): `migrate_file`, `resume_file`, `bytes_corrupt_` and the `load_*` calls are each one raw place expression; `helper` is the only `&mut` and it is not inside the torrent (upstream torrent.cc:1739 and :951 use a local `ResumeHelper{ *this }`).
- `save` (resume.rs:1910): the `unsafe { &*tor }` reborrows (pre-existing, R5b-2 range) end with each read-only `save_*` call. Their SAFETY note "the shared reference lives only for this call" is accurate and is kept (no path back: `save_*` only read).
- Raw views in `load_filenames` (resume.rs:936, 946, 953): `subpaths` holds `*const [u8]` values that point at list entries or at torrent-owned subpath storage (`file_subpath(i)`). They are read after `set_file_subpath(j)` calls for other files. Upstream has the same string_view semantics (resume.cc:475-499) and the SAFETY note ("list entry or a metainfo subpath that outlives this call") is accurate for the translation; carried to 5c as C3 below.
- SAFETY accuracy: each RF-added note matches its statement (e.g. resume.rs:314 "no reference to it is held across this statement" for a macro that only reads `name()`; :1397 "tor_ref is used only by the log call below"). The "lives only for this call" wording is gone from the load helpers; it remains only in `save` (accurate, see above).
- Macro arguments (D-097(d)): no `unsafe` block sits inside a `tr_log*!` or `bformat!` argument; the new blocks are statements or call arguments (`file_list_alignment(unsafe { &*tor }, ..)`, not macro arguments).
- Tags (D-106(f) order): every new tag sits above its SAFETY line, which sits above the code. `count-unsafe` reports resume.rs 83 unsafe / 83 SAFETY.
- DEV rows added or changed in 5b, locator = tag line (checked by grep of `deviation:` against DEVIATIONS.md):
  - resume.100 314, resume.101 329, resume.150 983, resume.151 1286, resume.152 1344, resume.200 1395, resume.201 1412, resume.202 1424, resume.203 2022: match.
  - resume.500 882, 934, 1000: match (the three `.sv()` sites are the code lines below each tag).
  - torrent.001 8 and 475 (stubs/torrent.rs): match. torrent.008 58, 75, 80, 759-837 and torrent.009 839-904: match.
  - session.008 811-817 (stubs/session.rs): match.
  - Upstream lines: resume.cc 127, 134, 505, 701, 736, 765, 773, 778, 1122 each hold the `fmt::format` the row names.
- UB-resume-150 anchor (`// [upstream-bug: UB-resume-150]`) is at resume.rs:1221, above `let base` (1222). It is by tag, so the moved line does not stale it.

## Findings

### resume.rs

- V1 — crates/libtransmission/src/resume.rs:844, 854, 883, 885, 900, 917, 936, 941, 950, 953, 955, 972, 973, 989, 997, 1009 (save_name..load_filenames) and 1025, 1033, 1049, 1056, 1063, 1088 (bitfield_to_raw, save_progress) — no rule text (R5b-1 F2 says so) — the Rust lines still use 4-space indentation; RF5b-1-applied.md says "Rust lines of save_name..load_filenames dedented to column 0", which is true for 31 of 53 lines but not for the 22 remaining lines, and bitfield_to_raw/save_progress are not mentioned at all — cosmetic. Fix: whitespace only, re-run line-check.

### DEVIATIONS.md

- V2 — DEVIATIONS.md, locator column of torrent.002 (569), torrent.003 (534), torrent.004 (547), torrent.005 (27, 578, 607, 616), torrent.006 (19-23) and torrent.007 (725-738) — §8 locator (ledger sweep, VR5a V1 class) — BF5b (792e2f0) inserted lines above these in stubs/torrent.rs (+1 at line 5, +2 at 54, +10 at 68, +150 at 742; cumulative +13 before line 725), so the tags moved: now torrent.002 582, torrent.003 547, torrent.004 560, torrent.005 28, 591, 620, 629, torrent.006 20 and 23, torrent.007 738. RF5b-1 re-pointed torrent.001 (7 -> 8, 462 -> 475) in the same file but not these rows. These rows were not changed in 5b, so they are outside the literal 5b scope, but BF5b made them stale and the same stub-file sweep should have covered them. Cosmetic (locators only, 0 wrong-behaviour). Fix: re-point from a tag scan of stubs/torrent.rs.

### stubs/torrent.rs, stubs/session.rs

No finding. The `info_hash_string` signature matches torrent.h:556 (`auto const&` of `metainfo_`, magnet-metainfo.h:58, a `tr_sha1_string`); `resumeDir()` matches session.h:658-660 (`auto const&` of `resume_dir_`).

## COORD items (5c carries and new)

- C1 (carried, D-108(c)): the three `impl tr_variant__Val` glue blocks (resume.rs:532, 645, 664) stay in resume.rs; 5c adds no duplicates.
- C2 (carried, D-108(b)): DEV resume.500 (882, 934, 1000) and the stub `file_subpath -> tr_interned_string` (stubs/torrent.rs:533, returns by value; the `.sv()` raw pointer is dangling by construction in the stub, harmless only because the stub panics first). 5c: `file_subpath` returns `&Vec<u8>`, the `.sv()` calls and DEV resume.500 go, together with inout.rs and webseed.rs.
- C3 (new, 5c and Phase 4 Miri list): `load_filenames` keeps raw `*const [u8]` views (`subpaths`, resume.rs:936-955) of torrent-owned subpath storage across `set_file_subpath(i)` calls for other files. Valid as long as 5c's per-file subpath storage is heap-backed and not reallocated by `set_file_subpath`; 5c reviewer to check and to add to the Miri list.
- C4 (new, 5c): `tr_torrent__ResumeHelper` must hold a raw `*mut tr_torrent` (not a `&mut`), because `load_progress` writes through the helper while `tor` is raw. Upstream creates the helper as a local (torrent.cc:951, 1739), so it does not overlap `*tor`; the stub is an opaque ZST and 5c replaces it.
- C5 (closed): R5b-2 C1 / R5b-1 C3 (aliasing) is fixed by RF5b-1; it no longer needs the Phase 4 Miri list entry that BF5b and T5b-2 proposed.

## Evidence (VR5b, D-104/D-064: default target dir, cargo lock held per run, foreground, timeout)

- CI equivalent: `scripts/dev.sh timeout 3000 bash /w/scripts/ci-inner.sh` (rc 0): **CI PASSED** (ci-logs/ci-run-p2w5-5b-final.log). Inside: fmt, build, clippy, test, line-check (`OK crates/libtransmission/src/resume.rs (2 sections, 1182 lines)`), count-unsafe (`resume.rs 83/83`, `TOTAL unsafe=2713 SAFETY=2702`, no MISSING).
- `scripts/dev.sh timeout 1500 cargo test --workspace -- --test-threads=1` (rc 0): 47 `test result` lines, **564 passed / 0 failed / 9 ignored** (ci-logs/cargo-test-p2w5-5b-final.log).
- pass-compare (host, `python3 -I tools/pass-compare/pass_compare.py --cargo-log ci-logs/cargo-test-p2w5-5b-final.log <the 38 test .cc of RF5b-1> --pass-list reference/pass-list.txt --upstream upstream`): **387 expected / 387 passed / 0 failed / 0 missing / 7 extra**, row-for-row identical to RF5b-1 (ci-logs/pass-compare-p2w5-5b-final.log).
- `scripts/count-unsafe.sh` (host, rc 0): **TOTAL unsafe=2713 SAFETY=2702, MISSING none** (the script's exit 1 is reserved for MISSING; the 11-line gap is multi-unsafe lines, as in VR5a).
- `scripts/count-stubs.sh` (host, rc 0): **3 stub files, 363 forward-stub items** (stubs/session.rs 166, stubs/torrent.rs 196, stubs/rpcimpl.rs 1). Versus VR5a (317): +45 torrent (torrent.008/009, BF5b) and +1 session (session.008).
- `target/host/debug/line-check --upstream upstream crates/libtransmission/src/resume.rs` (rc 0): `OK (2 sections, 1182 lines)`.
- No background process left; the cargo lock was released after each run.

## Commit

This report and ci-logs/ci-run-p2w5-5b-final.log, ci-logs/cargo-test-p2w5-5b-final.log, ci-logs/pass-compare-p2w5-5b-final.log are committed as a pathspec commit. The message ends with `Co-Authored-By: Claude <noreply@anthropic.com>`.
