# VR4g: verification of RF4g-1 (6aeb131) and RF4g-2 (6150fe0), sub-wave 4g evidence

Role R (verification, haiku/low). Checked: R4g-1, R4g-2, R4g-3 findings and COORD items against RF4g-1-applied.md and RF4g-2-applied.md, under D-102 (a)-(l), D-092, D-093(a), D-096, D-097, D-098. Precedent: VR4f.md. Read: DECISIONS.md, docs/phase1/briefs.md (R), docs/phase2/w4-briefs.md, R4g-common.md, R4g-1/2/3.md, RF4g-1/2-applied.md, and the code and ledgers below. No file edited except this report and ci-logs/*-p2w4-4g-final.log. No sub-agent.

## Verdicts

| File | Verdict | Blocking findings | Other |
|---|---|---|---|
| crates/libtransmission/src/announcer.rs | SIGN-OFF, with COORD items C1-C3 | 0 | 2 latent (C1, C2), 1 cosmetic note (C3) |
| crates/libtransmission/src/announcer_udp.rs | SIGN-OFF, with COORD item C4 | 0 | 1 latent (C4), 2 cosmetic notes |
| crates/libtransmission/src/announcer_common.rs | SIGN-OFF (no RF hunk; unchanged since R4g-1) | 0 | 0 |
| crates/libtransmission/src/interned_string.rs | SIGN-OFF (RF hunk: glue moved) | 0 | 0 |
| crates/libtransmission/src/stubs/announcer_http.rs | SIGN-OFF (unchanged by RF) | 0 | 0 |
| DEVIATIONS.md | REJECT (locator and ledger only, 0 wrong-behaviour) | 4 (cosmetic) | 6 acceptable notes |
| UPSTREAM_BUGS.md | SIGN-OFF | 0 | 0 |

Summary: RF4g-1 and RF4g-2 apply D-102 (a)-(j) as written. Every "not applied" item has a valid reason (see the status table). No new wrong-behaviour was found in either RF commit. DEVIATIONS.md needs a short cosmetic fix round (findings D1-D4).

## Evidence (run by VR4g, D-092: target/linux2, cargo2.lock not needed since no other build ran, foreground, `timeout 1500` inside the container; no other container touched)

- CI: `scripts/dev.sh env CARGO_TARGET_DIR=/w/target/linux2 timeout 1500 bash /w/scripts/ci-inner.sh`: **CI PASSED** (ci-logs/ci-run-p2w4-4g-final.log). Inside: fmt, build, clippy -D warnings, test, line-check, count-unsafe all pass.
- `cargo test --workspace` (same container, timeout 1500): **544 passed / 0 failed / 9 ignored** over 47 `test result` lines (ci-logs/cargo-test-p2w4-4g-final.log).
- pass-compare (`python3 -I tools/pass-compare/pass_compare.py --cargo-log ... <36 test .cc> --pass-list reference/pass-list.txt`): **367 expected / 367 passed / 0 failed / 0 missing / 7 extra** (ci-logs/pass-compare-p2w4-4g-final.log; per-file numbers identical to RF4g-2).
- `scripts/count-unsafe.sh` (host): exit 0, no MISSING line; TOTAL unsafe=2521 SAFETY=2510.
- `scripts/count-stubs.sh`: 5 stub files, **333** forward-stub items (stubs/announcer_http.rs 4).
- line-check (container, `target/linux2/debug/line-check --upstream /w/upstream`): announcer.rs OK (2 sections, 2000 lines); announcer_udp.rs OK (1 section, 912); announcer_common.rs OK (1 section, 241); interned_string.rs OK (1 section, 179).
- DEVIATIONS locator check (scratch script, all rows): 759 DEV rows; 699 locators hold their `[deviation: id]` tag or sit 1-3 lines below it; 60 flagged (16 name a missing file, 44 have no tag or a stale line). 52 of the 60 are already superseded by a `WITHDRAWN` line. 24 rows hand-sampled over 14 modules (announcer, announcer_udp, announcer_http, open_files, utils, net, peer_io, handshake, web, port_forwarding, torrent_metainfo, bitfield_test, watchdir_inotify, values): each locator is the tag line or the first code line after it.
- UPSTREAM_BUGS: 60 UB ids, each anchored in source. The 6 `rust:` rows with a line number (UB-web-001, UB-web-002, UB-handshake-101, UB-handshake-102, UB-peer_mgr_wishlist-001, UB-announcer-200 at announcer.rs:2730) match their anchor lines. No `parts/` path remains.
- Fmt sites: 18 in announcer.rs and 14 in announcer_udp.rs, every one with a `[deviation:]` or `[gap:]` tag within 4 lines.

## Status of each R4g item

| Item | Fix | Status |
|---|---|---|
| R4g-1 1, 2, 3 ctor placement | literals after `//| {` | applied (announcer.rs:540-541, 569-570, 866) |
| R4g-1 4 publish helpers | raw `*mut tr_tier`; tier borrow ends before callback | applied (1681-1816; callback at 1712, 1784, 1812) |
| R4g-1 5 announce/scrape | raw receiver | applied (684, 724; callers 3123, 3263) |
| R4g-1 6 Option callbacks | `Option<Box<dyn FnMut>>` aliases | applied (announcer.rs:259, 261; announcer_udp.rs 212-227, 370-410, 519-545) |
| R4g-1 7 `UpkeepInterval` private | `const` | applied (announcer.rs:790) |
| R4g-1 8 BF4g `use` lines | moved after include section | applied (announcer.rs:51-56) |
| R4g-1 9, R4g-2 6, R4g-3 9 locators | sweep | applied for announcer.050-253, announcer_udp.* (checker OK) |
| R4g-1 C1 Option | as R4g-1 6 | applied |
| R4g-1 C2 `dns_lookup` forwarder | gap | accepted (D-102(g); announcer.rs:287 `[gap: provided trait method ...]`) |
| R4g-1 C3 interned glue | moved to interned_string.rs | applied (interned_string.rs:348-359, directly after the struct) |
| R4g-1 C4 parts/ rows | sweep | applied with residuals (DEVIATIONS D3) |
| R4g-1 C5 `Box<Self>` retag | Phase 4 Miri | carried (D-102(k)) |
| R4g-2 1 TR_ASSERT on reference | gap + DEV announcer.650 | applied (announcer.rs:1967-1969) |
| R4g-2 2 range-for in resetTorrent | index loop + DEV announcer.651 | applied (announcer.rs:3699); the loop body does not change `new_tier.trackers`, so range-for semantics hold |
| R4g-2 3 `upkeep` across udp | raw receiver | applied (3372; flushCloseMessages 634/769; scrapeAndAnnounceMore 3391); the udp call stays a `&mut dyn`, see C1 |
| R4g-2 4 `tierAnnounce` | tier ends before the call | applied (3215-3245; announce at 3263) |
| R4g-2 5 SAFETY/deviation order | deviation tag first | applied (announcer.rs:3431-3435, 3490, 3546) |
| R4g-2 7 `multiscrape_max` alias | place expressions | applied (checkMultiscrapeMax 2764-2820) |
| R4g-2 C1 onAnnounceDone/onScrapeDone | raw receiver, tier re-derived | applied (2235 raw; tier re-derived at 2335, 2368, 2392, 2455, 2474, 2485, 2493; onScrapeDone 2823 with 2862, 2967); the session call is C2 |
| R4g-2 C2 announce/scrape across transports | raw receiver | applied at the announcer level (684, 724); the dyn udp call is C1 |
| R4g-2 C3 udp `upkeep` | raw receiver | applied (announcer_udp.rs 849, 1474) |
| R4g-2 C4 rulebook candidates | recorded | recorded (RF4g-2) |
| R4g-3 1 request walks | live list, index walk, erase by address | applied (announcer_udp.rs 1038-1076, 1085-1159, 1194-1242, 1474-1490, 1499-1640); no `mem::take` on a request list. See the notes below |
| R4g-3 2 DNS thread body | reads 4 fields only | applied (916) |
| R4g-3 3 udp raw receivers | fail_all, timeout_requests, on_response, upkeep, handle_message, announce | applied (1038, 1085, 1120, 1411, 1474, 1499); request-level `&mut self` kept, see the status note |
| R4g-3 4 R4.5 form | inherent methods + forwarding `impl` after the struct | applied (1408-1410 and 1774-1794) |
| R4g-3 5 fmt rows | one `replaced-library` row per site | applied (announcer_udp.200-213, 14 rows, tags above each site) |
| R4g-3 6 `gai_strerror` hoist | `let` with its own SAFETY | applied (announcer_udp.rs ~1850, DEV 211) |
| R4g-3 7 orphan SAFETY | removed | applied |
| R4g-3 8 for-init placement | after `//|         {` | applied (announcer_udp.rs 1420-1424) |
| R4g-3 9 locators | sweep | applied (announcer_udp.501 now at 1804 = tag) |
| R4g-3 10 `[no-equivalent: local reference alias]` | rulebook candidate | not applied, accepted (D-102(k)) |
| R4g-3 C1 `AsyncFuture::is_ready` | shim.md entry | applied (docs/rulebook/shim.md Concurrency row; DEV announcer_udp.500) |
| R4g-3 C2 reachability of finding 3 | no proof needed | accepted (raw receivers applied) |
| R4g-3 C3 `dns_lookup` | gap | accepted (D-102(g)) |
| R4g-3 C4 W5 blocker (`tor.torrent_announcer`) | carry | carried (D-102(k)) |
| R4g-3 C5 DEV locators | sweep | applied (checker) |
| RF4g-1 request-level `&mut self` (`fail`, `on_response`, `data.on_response`) | not in D-102 | accepted: COORD Phase 4 Miri candidate |

Walk review (D-102(b)): every request walk re-reads `len()` before each step. Callbacks see the live list (no `mem::take`). Appended requests are visited. Erase after a callback re-finds the element by address (1143, 1589, 1627) and removes it by `split_off`/`pop_front`/`append`. If the callback removed the element, nothing is erased. This matches std::list. The `stops_` walk is outside D-102(b) (C3).

## Findings

### announcer.rs

- announcer.rs:706, 746, 3397 — D-102(a) principle, D-075(e) — `(*(*this).announcer_udp_).scrape/announce/upkeep(...)` derefs the raw `*mut dyn tr_announcer_udp` into a `&mut dyn` that stays live across the udp call. The udp callbacks can re-enter the announcer, and an announce from a callback would create a second `&mut dyn` to the same udp object. Not one of the D-102-named sites and not on the accepted Phase 4 list. Reachability: a tracker response or timeout is needed, and no path in this wave reaches one (no 4g test). — rule-violation (latent, Stacked Borrows). See C1.
- announcer.rs:2333 — R4g-2 C1 / D-089 R1 — `(*(*this).session).set_global_address(..)` holds `&mut tr_session` across a call that can re-enter through `session.announcer_`. The callee is `unimplemented!` (stubs/session.rs:765), so it is unreachable now. — rule-violation (latent, unreachable). See C2.
- announcer.rs:773 — D-102(b) scope — `std::mem::take(&mut (*this).stops_)` walks a request set with a take. D-102(b) names the udp request walks. In every reachable path the walk's callbacks are no-ops and `announce` cannot reach `stops_`, so the iteration is observationally upstream's. DEV announcer.053 gives the reason. — cosmetic (C3).

### announcer_udp.rs

- announcer_udp.rs:1208 (with the element pointer `req` from 1202, used again at 1222 and 1227) — D-097(h) class (non-re-entrant whole-struct `&mut` retag with a live element pointer) — `(*this).maybe_send_request(..)` takes `&mut tau_tracker` while `req` is still in use. No callback runs in the call, so there is no wrong-behaviour. This sits in the RF4g-1 range but is not a D-102 item. — rule-violation (latent, Miri). See C4.
- announcer_udp.rs:1043-1065 — `fail_all` index walk — a callback would skip one request only if it erased an earlier element of the same list. The erase paths (`upkeep`, `handle_message`) are not reachable synchronously from a callback. — cosmetic (observation).
- announcer_udp.rs:1046, 1061, 1129, 1202, 1482, 1539, 1582, 1620 — `iter_mut().nth(i)` per step and `split_off`/`append` per erase cost O(n) each. Behaviour-preserving; the request lists are short. — cosmetic (performance note).
- announcer_udp.rs:1775-1790 — trait forwarders `fn announce/scrape/upkeep/handle_message(&mut self)` hold the dyn `&mut self` across the raw inherent call. Same as C1. — latent (C1).

### interned_string.rs, announcer_common.rs, stubs/announcer_http.rs

No findings. The moved glue is text-identical to the removed block, and it sits directly after `pub struct tr_interned_string`. announcer_common.rs has no RF hunk. The stub's Option alias change is transparent (its bodies are `unimplemented!`).

### DEVIATIONS.md (REJECT, locator and ledger only)

- DEVIATIONS.md:733 — §8 locator — DEV peer_msgs.418 has locator 943. Its tag is at crates/libtransmission/src/peer_msgs.rs:949 (`// [deviation: peer_msgs.417] [deviation: peer_msgs.418]`). RF4g-2 lists this row among the "no tag" rows, which is wrong, and the sweep missed a two-tag line. — cosmetic. Fix: locator 949.
- DEVIATIONS.md:718 — ledger — DEV peer_msgs.402 names crates/libtransmission/src/stubs/peer_mgr.rs (deleted in BF4f), has no tag in any .rs file, and has no WITHDRAWN line. — cosmetic. Fix: append `WITHDRAWN peer_msgs.402 | ...`.
- DEVIATIONS.md:444, 671, 710, 818, 820, 821, 822, 824, 825, 826 — D-102(j) — ten rows still name deleted `parts/*.rs.part` files (web.012, handshake.150, peer_msgs.302, peer_mgr.154, .300, .350, .351, .401, .402, .403). Each has a WITHDRAWN line (479, 702, 737, 834, 835, 836, 837, 838, 840, 839), so the rows are inert. D-102(j) asks the sweep to re-point them. RF4g-2 says peer_mgr.300, .350 and .351 were "never marked" and need a COORD ruling; their WITHDRAWN lines exist. — cosmetic. Fix: re-point the locators, or note in the RF round that withdrawn rows are inert.
- DEVIATIONS.md (locator set in D1-D3 gives the RF4g-3 round its list) — RF4g-2's count of "60 rows with no tag" includes peer_msgs.418, which has a tag. RF4g-2-applied.md needs that correction.
- Acceptable, no finding: 6 rows naming deleted stub files (peer_io.001 :639, peer_io.002 :640, torrents.001 :610, peer_mgr.001, peer_mgr.655 :889, peer_mgr.652 :856) are all WITHDRAWN. 5 rows have no tag in any .rs file and no WITHDRAWN line (ip_cache_test.001, shim.conc.001, watchdir_base.002, watchdir_base.003, watchdir_generic.002); RF4g-2 listed them as unanchorable. json_test.001 is anchored to `.cargo/config.toml` (BFA.md documents this). COORD may want these WITHDRAWN.

### UPSTREAM_BUGS.md — no findings (see Evidence).

## COORD items

- C1 (announcer.rs:706, 746, 3397; announcer_udp.rs:1775-1790) — trait-object receivers. `&mut dyn tr_announcer_udp` is live across a call that can re-enter the same udp object. It is latent and not reachable in this wave. Ruling needed: add to the Phase 4 Miri list with the request-level `&mut self` items, or make the trait receivers raw in W5. No 4g change proposed.
- C2 (announcer.rs:2333) — `tr_session::set_global_address` holds `&mut tr_session` across a call that can re-enter. The callee is a stub (stubs/session.rs:765). Carry to W5: the session translation must take the D-089 R1 raw receiver.
- C3 (announcer.rs:773) — `flushCloseMessages` walks `stops_` with `mem::take` (DEV announcer.053). Confirm this is outside D-102(b): no callback can reach `stops_` during the walk.
- C4 (announcer_udp.rs:1208) — `maybe_send_request(&mut self)` while an element raw pointer is live. D-097(h) class. Add to the Phase 4 Miri list.

## Carried (unchanged)

D-102(k): W5 must set `tor.torrent_announcer` before `tr_announcerAddBytes` can run (announcer.rs:2616); `Box<Self>` retag to the Phase 4 Miri list (R4g-1 C5); rulebook 1.5 candidates (R4g-2 C4, R4g-3 10, `dns_lookup` forwarder).

## Commits

Evidence logs ci-logs/ci-run-p2w4-4g-final.log, ci-logs/cargo-test-p2w4-4g-final.log, ci-logs/pass-compare-p2w4-4g-final.log; this report docs/phase2/w4-reviews/VR4g.md. Commit: see the message of the commit that adds these files.
