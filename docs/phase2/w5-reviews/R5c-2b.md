# R5c-2b: review of torrent.rs, upstream libtransmission/torrent.h lines 797-1453

Reviewer: role R, sub-wave 5c. Scope: crates/libtransmission/src/torrent.rs rs lines 1587-2884 (the torrent.h section, 657 `//|` marker lines, which map one-to-one onto upstream 797-1453, including the emitted `struct tr_torrent` at 2753-2883) plus the BF5c hunks in that range (docs/phase2/w5-build/BF5c.md). Tests not reviewed.

Depth: full read of every rs line in range, compared with the `//|` upstream text beside it. Declaration-only blocks (`[no-equivalent: ...]`) checked for field coverage and types, not re-derived line by line. Upstream cross-checked for the observable/field list, the VerifyState/Error/SimpleSmoothedSpeed nested types and the friend list. SAFETY coverage checked by script on every `unsafe` in range (none missing). Upstream torrent.cc not reviewed here.

## Verdict: REJECT (2 rule-violation)

## Findings

1. torrent.rs:1956-1967 (`set_queue_position`) — D-070/D-075(e)/D-108(a) — `set_queue_position(&mut self, ...)` loops over `session->torrents().get(changed_id)` and calls `(*tor).mark_changed()` through a raw pointer while the `&mut self` argument is still protected for the whole call. If `changed_id` is this torrent's own id, the write through `tor` aliases the live `&mut self` (Stacked Borrows protector violation). The re-entrant entry should take the raw receiver form, as `queue_position` and `unique_lock` do (D-081). Severity: rule-violation (UB risk, not yet observed).

2. torrent.rs:2437-2448 (`set_files_wanted__2`, emit at 2448, DEV torrent.552 tag at 2447) — D-075(e), D-108(a) — the `emit` call takes `&mut self.files_wanted_changed_` while `this_ptr` is handed to observers. An observer that touches `files_wanted_changed_` through the pointer aliases that borrow. This is the open aliasing item already carried in BF5c note 2 and it is not closed by the DEV row (RF question still open). Severity: rule-violation (open aliasing, carried; not new).

3. torrent.rs:2437-2884 (region, e.g. `set_files_wanted__2` onward and the struct tail) — cosmetic — the range is not rustfmt-clean (`rustfmt --edition 2021 --check` on the whole file exits 1; the range has unindented bodies and `} }` closers). This contradicts BF5c's "CI PASSED (fmt ...)" line (see COORD C1). Severity: cosmetic.

## Checked, no finding

- Struct `tr_torrent` (2753-2883): all upstream private/public fields present with matching types (float verify_progress_/seed_ratio_ as f32, uint16 idle_limit_minutes_/max_connected_peers_ as u16, time_t as i64, bool flags, tr_piece_index_t, tr_announce_key_t, labels, metainfo, fpm, files_wanted/file_priorities). `eta_speed_` as RefCell is covered by DEV torrent.150 (locator torrent.h:1379 verified). `name_c_` is covered by DEV torrent.550.
- Nested types `tr_torrent__VerifyState`, `tr_torrent__Error`, `tr_torrent__SimpleSmoothedSpeed`, `tr_torrent__CompareQueuePosition` match upstream names, values, and the `else if`/`else` shape of `SimpleSmoothedSpeed::update`.
- Integers: `idle_seconds_left` uses wrapping_mul/wrapping_sub (matches size_t semantics); `idle_seconds` clamps with max(…, 0) before cast; `set_seed_ratio` uses f64 promotion as C++ does.
- Macros `tr_logAddXxxTor` (torrent.151) locators point at the six macros in upstream 1448-1453.
- BF5c hunk in range (`files_wanted_.set__2`, emit tag at 2447): consistent with file_piece_map.rs:681 and the BF5c notes.
- No `format!` / `bformat!` sites in range, so no missing fmt DEV rows.
- No `[gap: …]` tags in range.

## COORD items

- C1: BF5c.md says CI PASSED including fmt, but `rustfmt --check` on torrent.rs fails across the whole file (first diffs at lines 37, 176, 197, ..., and the range above). Either CI's fmt does not cover this file or the claim is wrong. Needs a check by the owner of BF5c.
- C2: the `// [deviation: torrent.552]` tag at 2447 is in the emit path that is part of finding 2. Keep the DEV row open until the RF.
- C3: finding 1 is a change to `set_queue_position` (torrent.rs:1956-1967), which the owner of the torrent-queue test (torrent_queue_test.rs) should know about; no test covers the self-id case.

Commit: this report is the commit that adds this file (see git log).
