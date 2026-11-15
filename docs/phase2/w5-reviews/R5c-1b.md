# R5c-1b review: crates/libtransmission/src/torrent.rs lines 1-1586 (upstream libtransmission/torrent.h 1-796)

Reviewer: R5c-1b (role R). Scope: whole range, every line, not only BF5c hunks. R5c-1 findings (1529-1532, 1562-1565 tags/aliasing; torrent.011 stack-local placeholder) are not repeated.

Depth: rs 1-300, 301-600, 601-900, 901-1200, 1201-1500, 1501-1586 read in full (the `//|` echo of upstream checked line by line against upstream/libtransmission/torrent.h 1-300, 301-520, 521-800 read in full). Full depth for the whole range.

## Verdict: SIGN-OFF (one cosmetic finding; no rule-violation or wrong-behaviour in this range beyond R5c-1)

## Checks run
- `target/host/debug/line-check --upstream upstream crates/libtransmission/src/torrent.rs`: OK (2 sections, 4171 lines).
- Positions, names, default args, constructs, integer ops (R4.18: `has_file` `wrapping_sub`, `ever`/`operator_add_assign` `wrapping_add`, `reduce` guard), `Box<Self>` constructor shape (R4.8, classes-ctors.md:220 D-046), `ResumeHelper` raw field (R4.2.5), `VerifyMediator` trait mapping (std::optional<std::string> -> Option<Vec<u8>>, consistent with verify.rs and the inherent `find_file` at torrent.rs:5809).
- Signature cross-checks: `file_count` upstream size_t -> usize; `amount_done` upstream size_t n_tabs (rs `n_tabs as usize` from int, same conversion as C++); `create_piece_bitfield` Vec<u8>; `count_missing_*` usize; `date_created` returns &i64 (deref); `piece_loc` callers pass explicit offset/length; `started_recently` callers pass 120 explicitly (peer_mgr.rs:6439); `set_is_queued` callers (torrent.rs:4069, 4144, 4242) pass explicit bool.
- DEV locators in range: torrent.010 (tags at 662, 672; fns at 663, 673), torrent.011 (tag 351), torrent.012 (tag 385), torrent.550 (tag 379, set_name 1080) all point at the tag lines. Correct.
- Aliasing: `set_speed_limit`/`use_speed_limit`/`set_is_queued`/`set_date_active` hold no borrow across `set_dirty`; `unique_lock` is the D-081 raw receiver; session derefs in `torrent_file`, `resume_file`, `allows_*`, `activity`, `set_sequential_download` are `unsafe` with SAFETY notes. No new re-entrant aliasing beyond R5c-1 finding 3.

## Findings

1. crates/libtransmission/src/torrent.rs:458-460 — rule: deviation tagging (non-rule change carries `[deviation: id]` with a DEV locator at the tag) — `tr_torrent::unique_lock` changes receiver from `&self` (upstream `const`) to a raw `*const tr_torrent` `unsafe fn` (D-081 form), but the site has no `[deviation]` tag and no DEV row locates torrent.rs for it; only peer_mgr.601 (peer_mgr.rs callers) describes it. If D-081 is taken as rule-mandated, the gap is only a missing note; otherwise a DEV row is needed — severity: cosmetic.

## COORD items
- None new. R5c-1 findings 1-4 (torrent.552 tagging at 1531/1564, the aliasing at 1529-1565, the torrent.011 placeholder) stand as R5c-1 wrote them.

## Counts
rule-violation: 0; wrong-behaviour: 0; cosmetic: 1 (finding 1).
