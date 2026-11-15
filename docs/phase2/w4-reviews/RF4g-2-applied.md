# RF4g-2 applied (review-fix, D-102 (e)-(j) and the remaining R4g-1/R4g-2/R4g-3 findings)

Files: crates/libtransmission/src/announcer.rs, announcer_udp.rs, interned_string.rs; docs/rulebook/shim.md; DEVIATIONS.md; UPSTREAM_BUGS.md.
Sites were located by upstream `//|` content, because RF4g-1 shifted the Rust line numbers. No `//|` or `//@` line text was changed; Rust lines were moved only where a rule places them after a `//| {` line. No test was touched.

Result: CI PASSED (ci-logs/ci-run-p2w4-RF4g-2.log); cargo test --workspace 544 passed / 0 failed / 9 ignored (ci-logs/cargo-test-p2w4-RF4g-2.log); pass-compare 367/367/0/0, 7 extra (ci-logs/pass-compare-p2w4-RF4g-2.log); line-check OK (announcer.rs 2 sections / 2000; announcer_udp.rs 1 section / 912; interned_string.rs 1 section / 179); no MISSING line in the CI count-unsafe output.

## Findings

| Finding | Status | What was done |
|---|---|---|
| R4g-1 1 `tr_scrape_info::new` | applied | Impl/fn head and struct literal moved after the `//| {` line (R4.8(1), tr_tier::new form). Mem-init `//|` lines keep their order. |
| R4g-1 2 `tr_announcer_impl::new` | applied | Head and `Box::into_raw(Box::new(Self {…}))` literal moved after `//| {`; D-046 form kept. |
| R4g-1 3 `tr_tracker::new` | applied | Same placement as R4g-1 1. |
| R4g-1 7 `UpkeepInterval` | applied | `pub` dropped (upstream `private:`, §2.3). |
| R4g-1 8 BF4g `use` lines | applied | `use crate::net::*`, `use crate::announcer_udp::*`, `use std::ffi::c_void`, `use std::ptr::null_mut` moved from before the first `//@` line to after `use crate::peer_mgr::*` (end of the header include section). `use crate::*;` stays first. |
| R4g-1 9, R4g-2 6, R4g-3 9 locators | applied | Locator sweep (below). |
| R4g-1 C3 / D-102(h) `tr_interned_string` glue | applied | PartialEq/Eq/PartialOrd/Ord glue moved from announcer.rs into interned_string.rs right after the `pub struct tr_interned_string` item. No DEV row (rule-mandated glue). |
| R4g-2 1 TR_ASSERT on a reference parameter | applied | `TR_ASSERT!(true);` in `tier_announce_event_push` now carries `// [deviation: announcer.650]` and `// [gap: TR_ASSERT on a reference-typed parameter]`. DEV announcer.650 (compile). |
| R4g-2 2 `resetTorrent` range-for | applied | Index loop tagged with `// [deviation: announcer.651]`. DEV announcer.651 (compile). |
| R4g-2 5 tag/SAFETY order (D-068(a)) | applied | Four sites (announcer.250-253): `// [deviation]` now above `// SAFETY:`. |
| R4g-2 7 `multiscrape_max: &mut usize` alias | applied | Local reference alias replaced by place expressions `(*scrape_info).multiscrape_max` at each use, with a SAFETY note on each unsafe; the `auto&` line carries a `[no-equivalent: local reference alias …]` tag (precedent at tier.announce_events). |
| R4g-3 5 fmt sites in announcer_udp.rs | applied | 14 fmt-library sites, one replaced-library row each: announcer_udp.200-213 (tags directly above each Rust site). The reviewer's rs numbers were stale; the scan found exactly these 14 sites (`bformat!`, `shim::fmt_runtime`, `format_to`, `{:p}`), and none was untagged afterwards. |
| R4g-3 6 `gai_strerror` in `logwarn!` (D-097(d)) | applied | `unsafe { shim::cstr_to_sv(libc::gai_strerror(rc)) }` hoisted to `let gai_error` with its own SAFETY note before `logwarn!`; the fmt arg uses `shim::B(gai_error)` (DEV announcer_udp.211). |
| R4g-3 7 orphan `// SAFETY:` | applied | The orphan note above the `self.trackers_.push_back(tau_tracker::new(` call (no unsafe on that line; the unsafe args carry their own notes) was removed. Found by a scan of every SAFETY line whose next code line has no `unsafe`; no other orphan. |
| R4g-3 8 `let mut ipp` before `//| {` | applied | Moved after the for body's `//|         {` (for-init rule, §1.2 #2). |
| R4g-3 10 `[no-equivalent: local reference alias …]` tags | not applied | D-102(k): a rulebook 1.5 candidate; the precedent (torrent_magnet.rs) stands. |
| R4g-3 C1 `shim::AsyncFuture::is_ready` | applied | Entry added to the shim API row of docs/rulebook/shim.md (the Concurrency row, next to `async_launch`/`AsyncFuture<T>`). DEV announcer_udp.500 unchanged. |
| R4g-1 C2 / R4g-3 C3 `Mediator::dns_lookup` forwarder | not applied (stands) | D-102(g): kept as a gap (announcer.rs:287 `[gap: provided trait method …]`). Rulebook 1.5 candidate. |
| R4g-3 C4 / R4g-1 C5 | carried | D-102(k): W5 must set `tor.torrent_announcer` before `tr_announcerAddBytes`; `Box<Self>` retag to the Phase 4 Miri list. No action now. |
| R4g-2 C4, R4g-3 C5 | recorded | Rulebook 1.5 candidates: (1) TR_ASSERT on a reference-typed parameter (applied as gap, announcer.650); (2) range-for that needs a sibling borrow (announcer.651); (3) `[no-equivalent: local reference alias]` form (R4g-3 10); (4) `Mediator::dns_lookup` forwarder (above); (5) `Box<Self>` retag (Miri). |

## Locator sweep (D-102(j))

DEVIATIONS.md, before RF4g-2 (744 DEV rows):
- 521 locators rewritten: 87 pointed from a deleted `parts/` file to the current src file, and 434 with a stale line number (locator = the line of the tag, or of the first code line below it where that is the module's existing convention, e.g. peer_mgr). Applied by a script (`scratchpad/rf4g2/plan.py`, `apply_sweep.py`); a second run reports 0 changes (idempotent).
- Multi-file ids (shim.random.001, cache.005, peer_mgr.601): each row keeps its own file and lists the tag lines in that file.
- 162 rows were already correct and not touched.
- 60 rows have no `[deviation: id]` tag in any .rs file and are left unchanged (cannot be anchored): crypto_utils.001, log.003, log.004, log.006, utils.001, utils.007, serializer.001, tr_popcount.001, tr_popcount.002, variant_benc.003, variant_benc.004, peer_mse.005, peer_mse.006, error.001, bitfield_test.001, variant.002, crypto_test.002, crypto_test.004, benc_test.001, quark_test.001, variant_test.005, variant_test.006, variant_test.007, variant_test.008, variant_benc.007, variant_json.009, variant_json.010, timer_test.001, timer_test.002, copy_test.001, getopt_test.001, json_test.001, web_utils.005, web.012, ip_cache_test.001, shim.conc.001, watchdir_base.002, watchdir_base.003, watchdir_generic.002, peer_io.001, peer_io.002, peer_mgr.001, torrents.001, session_id.005, completion_test.001, webseed.003, handshake.150, peer_msgs.302, peer_msgs.402, peer_msgs.410, peer_msgs.418, peer_mgr.154, peer_mgr.300, peer_mgr.350, peer_mgr.351, peer_mgr.401, peer_mgr.402, peer_mgr.403, peer_mgr.652, peer_mgr.655.
  - Ten of them still name `parts/` (web.012, handshake.150, peer_msgs.302, peer_mgr.154, .300, .350, .351, .401, .402, .403). The peer_mgr.300/.350/.351 code carries `[gap: stl partial_sort]` only, which is the D-097(e) withdrawal that was never marked. COORD ruling needed: WITHDRAWN (tags are already absent) or re-tag. The CORRECTION rows that mention parts/ are append-only and were left alone.
- New rows (appended): announcer.650, announcer.651, announcer_udp.200-213 (16 rows).

UPSTREAM_BUGS.md: 6 `rust:` fields moved from `parts/` to src (UB-web-001, UB-web-002, UB-handshake-101, UB-handshake-102, UB-peer_mgr_wishlist-001, UB-announcer-200), each with the line of its anchor `// [upstream-bug: …]`. UB-web-002 keeps its "(anchor: none)" text; its anchor exists at web.rs 886 and 1860, and the row names 886.

## Spot checks
- announcer.050 (tag 712), announcer.053 (774), announcer.100 (1303), announcer.150 (1915), announcer.250 (3431), announcer.600 (first 632): each locator holds its tag line in the current file.
- announcer_udp.200 (812), .211 (1858), .213 (1898); the locator of each tag is the same line as the tag; the upstream line in each row was found by searching the fmt text in upstream/libtransmission/announcer-udp.cc.
- UB-announcer-200 at announcer.rs 2730 holds its anchor, directly under `// [deviation: announcer.200]` at 2729.

## Notes
- Tag order (§7, D-068(a)): deviation tag, then SAFETY, then code, at all touched sites.
- Commit trailer: `Co-Authored-By: Claude <noreply@anthropic.com>` only (D-096).
