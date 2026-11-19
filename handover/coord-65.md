# COORD 65 handover (track B, cell B65, D-7100..D-7199), 2026-11-19

## State
- READY TO INTEGRATE, not integrated: target/verify.lock exists (D-690), so no integration and no clean-up yet. Assembly branch B65 at 134b6c3a (worktree target/wt/B65) = base port 07a54259 + 21 unit/record commits + gate logs 861c65b9 + gate record D-7190. `port` has since moved only by docs (7ef247e7, D-690): per D-642 rebase onto port and integrate at once, no gate re-run. D-681 check `git log port..B65 -i --grep='co-authored-by'`: empty.
- Records: D-7100 (RW-20), D-7101 (RS-07), D-7102 (RS hot-spot split policy on 1:1 modules), D-7110 (RS-09), D-7111 (RS-08), D-7120 (RS-11), D-7121 (RS-10), D-7190 (gate). PLAN-units status lines written. No DEV rows (no behaviour change).
- inflight-B.txt still lists B65 files (clear it after integration).

## Done (notes docs/audit/batches/B65/*.md; reviews target/sched/b65/*-review1.md)
- RW-20 rest, partial: id-keyed `HashMap<tor_id, Box<tr_torrent_announcer>>`, `tr_torrent.torrent_announcer` removed, add/reset/remove on `&tr_torrent`, tier walks by (tor id, tier index), `tr_tier.tor` = id + lookup with panic on failure; announcer.rs 102 -> 82 (real). Goldens tests/rw20b_regress.rs. Review FIX x2 -> ACCEPT.
- RS-07: repr(C) x11, Default derive, dead `primary_ip`/`AnnounceHandler.row_`/`StopsCompare::operator_call`, Option finds, stored parsed URL, strip_suffix, Ord on tracker_info, StopKey; 10 goldens. ACCEPT.
- RS-09: shared `Map::sorted_entries`, two strengthened asserts. ACCEPT. RS-08: repr(C) x17, BasenameFormat enum + filename helper (golden), Option/for cleanups, parseHash or_else. ACCEPT after MORE round.
- RS-11: warn_io macro, `?` parsers, web_utils slices, repr(C). RS-10: errno helper over 27 file_posix sites, log macros (per-site line kept), preallocate two-step, checked_add (debug-only stricter), must_use. ACCEPT after FIX round.
- Gates (D-7190): G0 ci-B65.log 1432/0/12 (B64r 1417), unsafe 2063 -> 2045; GP, GL, GK, GRPC equal; GS 8/8 PASS.

## Next / rest
- RW-20: raw receivers of announce/scrape/flushCloseMessages/upkeep/startShutdown/onAnnounceDone/onScrapeDone (UDP completions synchronous and re-entrant; needs a deferred transport tick); tierAnnounce key reused after a resetTorrent between collect and use (assert at worst). No Miri run on the new paths (session setup stops at fcntl 0x25).
- RS-07: `-1` -> Option at RPC (rpcimpl, track A). RS-11: net_test predicate table (track C file), hot-spot splits (D-7102). RS-10: Result layer, RAII handles, enums (would reorder `//|`; wait for rewrites). RS-09: interned_string std traits (optional add-on).

## Clean-up owed after integration (D-665)
Worktrees target/wt/B65, B65-gate (copy root, build output already deleted), B65-AN, B65-VM, B65-NW; branches B65, B65-AN b81f0da5, B65-VM 56c6c35a, B65-NW 5232fb12 (cherry-picked into B65, ids differ); target/b65-gate-SYNCED; briefs target/sched/b65-*.md and target/sched/b65/ may stay. No swb containers. Free disk: 104 GiB at wave start, 99 GiB now. Not ours: target/wt/B31, target/heavyB.lock.

## Gotchas
- RS units on 1:1 modules: most review items reorder `//|`; reviewers judged "code between unchanged `//|` lines may be collapsed" (D-7102) and found many feasible items the first fixers skipped: always review skips.
- Log helpers as `fn` lose the per-site file!/line! of tr_logAddLevel: use macro_rules!.
- disk-compat needs release binaries built first (BUILD=1). A worker's own `perl alarm 590` killed rpc-diff: run it without the alarm in a foreground call with timeout 600000 and the .rc wait loop.
