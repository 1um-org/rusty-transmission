# RFD applied: final review-fix pass for VR1, VR2, VR3 (worker RFD, role B)

One line per finding: applied | not applied: reason.

## VR1 (torrent_files, net, clients, web_utils)
- VR1 #1 torrent_files.rs:1017-1021 (in-place `std::transform` as an index loop, 1.3 item 2): applied. The transform is `shim::transform(in_upper.sv(), shim::back_inserter(&mut upper), …)` into a fresh buffer, which then replaces `in_upper` (same result; no raw-pointer alias).
- VR1 #2 net.rs:1166-1171 (IPv6 hash arm, DEV net.023 without tag): applied. `// [deviation: net.023]` sits directly above the hasher line.
- VR1 #3 net.rs:2170, 2289, 2312 (`from_compact` `std::copy_n` as `ptr::copy_nonoverlapping`, 1.3 item 2): applied. All three are `shim::copy_n(shim::slice_from_raw_parts(compact, n), n, out)`.

## VR2 (announce_list, magnet_metainfo, torrent_metainfo, makemeta, api_compat)
- VR2 makemeta.rs:70-87 (`std::async` → `thread::spawn`; a dropped future detaches): applied per D-058. `shim::async_launch` / `shim::AsyncFuture<T>` added to `shim/conc.rs` (`get()` joins and returns; `Drop` joins an unjoined task), re-exported in `shim/mod.rs`, with 5 `#[cfg(test)]` tests (incl. drop-joins and panic cases). makemeta's site uses it. `wait()`/`valid()` not added: makemeta does not use them. Listed in `docs/rulebook/shim.md`; RULEBOOK.md item 16, `docs/rulebook/strings-containers.md` and a dated note in `docs/rulebook/history.md` amended to the D-058 mapping.
- VR2 announce_list.rs:550 (`pos + Oldval.len()`, R4.18.3, cosmetic): applied (`pos.wrapping_add(Oldval.len())`).
- VR2 api_compat.rs:1566 (`0 + 1`, R4.18.3, cosmetic): applied (`0usize.wrapping_add(1)`).
- VR2 DEVIATIONS.md:246 (announce_list.001 `<line>` stale, cosmetic): not applied: the `<line>` field is informational only (bugs-deviations.md §3.2), so no CORRECTION is needed.
- VR2 DEVIATIONS.md:260 (makemeta.001 `<line>` stale, cosmetic): not applied: same reason as above.

## VR3 (test files, torrent_metainfo item 18)
- VR3 #1 announce_list_test.rs:72, 74, 120, 122, 124, 132, 134, 136 (8 `unsafe` without SAFETY, §7): applied. One `// SAFETY:` line added directly above each (the `//|` lines are untouched).
- VR3 #2 remove_test.rs:353 (`tr_strbuf` C-string pointer cast, no DEV, no tag): applied as a deviation, not as glue: applied as `DEV remove_test.001` (category `test`) with `// [deviation: remove_test.001]` above the line. Reason: RULEBOOK gives no `*const c_char` glue for `tr_strbuf__Arg`, and a `*const c_char` impl would collide with the existing `*const u8` impl wherever c_char is u8 (the arm64 target), so changing it would touch other callers outside this pass.
- VR3 #3 json_test.rs:58, 88 (`[no-equivalent]` on dropped base-class calls, cosmetic): applied. Tags changed to `[gap: …]` (base-class call with no rule row).
- VR3 #4 json_test.rs:101 (`Option<std_locale>` vs R4.15 `shim::locale`, cosmetic): not applied: `std_locale` is the shim's shared export (shim/mod.rs, used by utils.rs too); renaming it is outside this pass and is an open naming question for the orchestrator (RB-2).

## Tooling
- ci-inner.sh step [f]: applied. Runs `scripts/count-unsafe.sh /w`, fails on a non-zero exit or any `MISSING` line (the script's output format is `MISSING SAFETY note above:` followed by `file:line` offenders).
