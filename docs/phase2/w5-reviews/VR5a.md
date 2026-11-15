# VR5a: verification of RF5a-1 (9761eb7) against R5a-1, R5a-2, R5a-3 and D-106, sub-wave 5a evidence

Role R (verification, haiku/low). Checked: R5a-1 (1c1b33c), R5a-2 (051c2fc), R5a-3 (2f306c4) findings and COORD items against RF5a-1-applied.md and D-106 (a)-(f); the RF5a-1 diff (`git show 9761eb7`: code, tests, DEVIATIONS rows, field-by-field against 3c3e70e); the BF5a commit (3c3e70e) for the DEVIATIONS locator drift. Precedent: VR4g.md. Read: R5a-common.md, R5a-1..3.md, RF5a-1-applied.md, D-106, w5-briefs.md (Builds). No file edited except this report and ci-logs/*-p2w5-5a-final.log. No sub-agent.

## Verdicts

| File | Verdict | Blocking | Other |
|---|---|---|---|
| crates/libtransmission/src/torrent_ctor.rs | SIGN-OFF | 0 | 1 cosmetic (SAFETY indent, line 730, from BF5a, not in RF scope) |
| crates/libtransmission/src/tr_udp.rs | SIGN-OFF, with COORD C1 (accepted, D-106(a)) | 0 | 0 |
| crates/libtransmission/src/announcer_http.rs | SIGN-OFF | 0 | 0 |
| crates/libtransmission/src/tests/announcer_test.rs | SIGN-OFF | 0 | 0 |
| crates/libtransmission/src/tests/makemeta_test.rs | SIGN-OFF (no RF hunk) | 0 | 0 |
| crates/libtransmission/src/tests/test_fixtures.rs | SIGN-OFF | 0 | 0 |
| crates/libtransmission/src/stubs/session.rs | SIGN-OFF (no RF hunk; its DEV rows are in DEVIATIONS.md, see below) | 0 | 0 |
| crates/libtransmission/src/stubs/torrent.rs | SIGN-OFF (no RF hunk; its DEV rows are in DEVIATIONS.md, see below) | 0 | 0 |
| DEVIATIONS.md | REJECT (cosmetic, locators only) | 0 wrong-behaviour | 17 stale stub locators (finding V1) |

Summary: RF5a-1 applies D-106 (a)-(f) as ruled. Every R5a finding is either applied or accepted as D-106 allows. RF5a-1 introduces no new rule violation. The one open item is the DEVIATIONS.md locator set for the stub rows, which BF5a (3c3e70e) made stale and RF5a-1 did not sweep. It needs a short cosmetic fix round.

## Status of each R5a item

| Item | Ruling | Status in RF5a-1 | Verified |
|---|---|---|---|
| R5a-1 1 / R5a-2 5 tag and SAFETY order, announcer_http.rs:1235-1237 | D-106(f) | applied: tag 1235, SAFETY 1236, code 1237 | yes |
| R5a-1 2 `let mut encoded` between tag and SAFETY, :481-484, :504-507 | D-106(f) | applied: `let` above the tag | yes |
| R5a-1 3 `scrape_data` private fields `pub` | D-106(e) accepted | no code change, COORD (RULEBOOK 1.5) | yes (accepted) |
| R5a-1 4 / R5a-2 7 DEV locators and `parts/` paths (announcer_http.100-119, .150-160, tr_udp.100-114) | D-106(f) | applied: path `src/<module>.rs`, locators at tag lines | yes (script, all rows) |
| R5a-2 1 `Box::leak` per call (torrent_ctor.100, .101) | D-106(b) | applied: owner-held `CStrTemp`, refreshed at each write | yes (see below) |
| R5a-2 2 trait-object re-entry in `event_callback` (tr_udp.rs DHT and announcer_udp) | D-106(a) accepted | no restructuring; SAFETY notes at tr_udp.rs:233-234 and :243-244 | yes (accepted) |
| R5a-2 3 `buf.len() - 1` | R4.18.3 | applied: `wrapping_sub(1)`, tr_udp.rs:197 | yes |
| R5a-2 4 `TR_ASSERT!(r#type == EV_READ as c_short)` | R4.18.2 | applied: `(r#type as i32 as u32) == EV_READ`, tr_udp.rs:167 | yes (see note N1) |
| R5a-2 6 imports, tr_udp.rs:49-51 | cosmetic | applied: glob `use crate::shim::sys::*;` (D-039) | yes |
| R5a-2 8 nested `unsafe { (*to).sa_family }` | cosmetic | applied: inner block removed | yes |
| R5a-2 C3 stub signatures | noted | no change | yes |
| R5a-3 1 `EXPECT_EQ!(addr, ...)`, announcer_test.rs:80 | D-106(d) | applied: `EXPECT_EQ!(Some(addr.unwrap()), response.external_ip);` (R4.11) | yes |
| R5a-3 A `tr_ctorSetMetainfo` type, torrent_ctor.rs:728, test_fixtures.rs:798 | D-106(c) | applied: callee `*const c_char`, fixture cast `as *const c_char`; BF5a classification corrected in RF report | yes |
| R5a-1 C1-C5, R5a-2 C2, C3, R5a-3 none | rulebook candidates | recorded | n/a |

## RF5a-1 checks (no new rule violation)

- torrent_ctor.rs (D-106(b)): `CStrTemp` (shim/strings.rs:116) is an owned `Vec<u8>` with a trailing NUL, so the getters' `as_ptr()` is valid while the owner keeps the copy. Every write site is refreshed: `torrent_filename_` at set_metainfo (90-91), set_metainfo_from_magnet_link (106-107), set_metainfo_from_file (628-631); `download_dir_` only at set_download_dir (249-251). `tr_ctor__OptionalArgs::default()` delegates to `new()` (473-476), so `download_dir_c_` is never an empty placeholder. `tr_ctorGetDownloadDir` tests `download_dir(mode)`, which is the same field as `download_dir_c_` (239), so the returned copy is the string tested. No other write to `optional_args_` or `torrent_filename_` exists (grep). Tag/row correspondence: torrent_ctor.100 (6 sites) and .101 (4 sites) match the tags.
- torrent_ctor.rs (D-106(c)): callee `*const c_char`, body pointer cast `as *const u8` (R4.13). The only caller in the workspace is the fixture (transmission.rs:1134 is a re-export). Matches transmission.h:814.
- tr_udp.rs: the R4.18 forms are the common-type forms (u32 comparison, wrapping_sub). The SAFETY notes at the two re-entry call sites state the accepted risk (D-106(a)); no new `unsafe` (count 44/44 in this file). The sendto nested block is gone and `(*to).sa_family` is read inside the outer unsafe, where `to` is covered by its SAFETY note.
- announcer_http.rs: the reorders keep the D-068(a) order (tag, SAFETY, unsafe) at both 113/114 sites and at 500. No code token changed.
- tests: announcer_test.rs:80 matches R4.11 (`*addr` as `addr.unwrap()`, wrapped as the Option comparison needs). The debug_assert above it keeps the upstream `assert(addr.has_value())` precondition. test_fixtures.rs:798 only changes the cast. No test assertion changed.
- DEVIATIONS.md: field-by-field comparison of 3c3e70e and 9761eb7 shows that only rows of the 5a modules changed: locator fields (torrent_ctor.100-102, tr_udp.100-114, announcer_http.100-119, .150-160, .500) and the reason text of torrent_ctor.100 and .101. No row was added or removed. A row check finds: every locator of torrent_ctor, tr_udp, announcer_http, session.006/.007 and torrent.006/.007 sits on its tag line; every tag in those files has a row; no row of those ids lacks a tag. The ten `parts/` rows still present are all WITHDRAWN (inert, as VR4g accepted).
- N1 (note, not a finding): the R5a-2 form `(r#type as i32) == EV_READ` would not type-check because `EV_READ` is `u32`. The applied form is the R4.18.2 common type. Accepted.
- N2 (note, not a finding): RF5a-1 says that no precedent exists for a Vec-backed owned string. The tree does have one: `webseed.rs:451` (`base_url_c_str: shim::c_str(url)`, struct field at webseed.rs:884, read via `as_ptr()` at 533). That is the same owner-held pattern as D-106(b). No ruling change is needed. It supports the RULEBOOK 1.5 candidate (C2).

## Findings

### DEVIATIONS.md

- V1 — DEVIATIONS.md, locator column of 17 rows in the stub files — ledger locator sweep, D-102(j) precedent — BF5a (3c3e70e) inserted lines in crates/libtransmission/src/stubs/torrent.rs (+27) and stubs/session.rs (+75 changed), so the tags moved. Before 3c3e70e, these locators matched their tags (checked against 3c3e70e^). RF5a-1 swept only the 5a-owned rows and did not re-point these. The rows and their current tag lines:
  - torrent.001: 456 -> 462
  - torrent.002: 563 -> 569
  - torrent.003: 528 -> 534
  - torrent.004: 541 -> 547
  - torrent.005: 21 -> 27, 572 -> 578, 601 -> 607 (610 -> 616)
  - session.004: 35 -> 39 (35 is the session.007 tag), 84 -> 82
  - session.002: 39 -> 43 (39 is the session.004 tag); the 45, 65, 69, 73 locators sit 1-3 lines below their tags (tolerated under VR4g's rule); set them to 43, 63, 67, 71 for exactness
  - peer_msgs.403: 619 -> 624, 629 -> 632
  - peer_msgs.405: 700 -> 696
  - peer_mgr.653: 25 -> 30, 58 -> 63, 80 -> 85 (58 is the announcer.500 tag)
  - announcer.500: 52 -> 58, 700 -> 706
  Cosmetic (locators only, 0 wrong-behaviour). Fix: re-point these locators from a tag scan of the two stub files, as RF5a-1 did for 5a rows.
- V2 — carried, not new: five rows without any tag and without WITHDRAWN (ip_cache_test.001, shim.conc.001, watchdir_base.002, watchdir_base.003, watchdir_generic.002). These were already unanchored before 5a (checked at 3c3e70e^); VR4g listed them for COORD.

### Source files

- torrent_ctor.rs:730 — cosmetic, indentation only — `// SAFETY:` line of `tr_ctorSetMetainfo` is indented 8 spaces inside a 4-space block (from BF5a, not touched by RF5a-1). No rule number; fix is whitespace only, optional.

No other findings.

## COORD items

- C1 (carried, D-106(a)): trait-object re-entry in `tr_udp::event_callback` (tr_udp.rs:234, :244). Accepted. Add to the Phase 4 Miri list with D-103 (the list is in DECISIONS.md, COORD edits it).
- C2 (carried): RULEBOOK 1.5 candidate, owner-held NUL-terminated copy for a `c_str()` getter (N2 gives a precedent: webseed.rs:884).
- C3 (carried): RULEBOOK candidates from R5a-1 (C1 `if (init; cond)` placement, C2 private member read by parent module, C5 let between tag and SAFETY).
- C4: DEVIATIONS locator sweep for the stub rows (V1) and the five unanchored rows (V2) at the COORD sweep.

## Evidence (VR5a, D-104: target/linux + cargo.lock, foreground, timeout; D-064 lock held per run)

- CI equivalent: `scripts/dev.sh timeout 3000 bash /w/scripts/ci-inner.sh` (rc 0): **CI PASSED** (ci-logs/ci-run-p2w5-5a-final.log). Inside: fmt, build, clippy, test, line-check, count-unsafe pass.
- `scripts/dev.sh timeout 1500 cargo test --workspace -- --test-threads=1` (rc 0): 47 `test result` lines, **564 passed / 0 failed / 9 ignored** (ci-logs/cargo-test-p2w5-5a-final.log). Same totals as RF5a-1.
- pass-compare (host, `python3 -I tools/pass-compare/pass_compare.py --cargo-log ci-logs/cargo-test-p2w5-5a-final.log <38 test .cc, the RF5a-1 list> --pass-list reference/pass-list.txt --upstream upstream`): **387 expected / 387 passed / 0 failed / 0 missing / 7 extra** (ci-logs/pass-compare-p2w5-5a-final.log). announcer-test 7/7, makemeta-test 13/13. Extras: ip-cache-test 1, timer-test 4, watchdir-test 2.
- `scripts/count-unsafe.sh` (host, exit 0): **TOTAL unsafe=2630 SAFETY=2619, MISSING none**. Per 5a file: announcer_http.rs 51/51, tr_udp.rs 44/44, torrent_ctor.rs 14/14, tests/test_fixtures.rs 49/45 (one SAFETY line may cover several unsafe on one line; the script reports no offender).
- `scripts/count-stubs.sh`: **3 stub files, 317 forward-stub items** (stubs/session.rs 165, stubs/torrent.rs 151, stubs/rpcimpl.rs 1). stubs/torrent_ctor.rs and stubs/announcer_http.rs are gone (deleted in BF5a), and no tr_udp stub remains (stubs/ holds rpcimpl.rs, session.rs, torrent.rs only).
- line-check (`target/host/debug/line-check --upstream upstream`): torrent_ctor.rs OK (2 sections, 477); tr_udp.rs OK (1 section, 324); announcer_http.rs OK (1 section, 680); tests/announcer_test.rs OK (309); tests/makemeta_test.rs OK (294).
- Locator check (scratch scripts, not committed): 5a rows all on tags; 17 stale stub locators (V1), all introduced by 3c3e70e (none at 3c3e70e^ among stub rows).
- No background process left (checked after the runs).

## Commit

This report and ci-logs/ci-run-p2w5-5a-final.log, ci-logs/cargo-test-p2w5-5a-final.log, ci-logs/pass-compare-p2w5-5a-final.log are committed as a pathspec commit. The message ends with `Co-Authored-By: Claude <noreply@anthropic.com>`.
