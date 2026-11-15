# RF5b-1 applied (fixes for R5b-1 reject 0/1/1 and R5b-2 reject 0/4/1, per D-108)

## Findings
- R5b-1 F1 (resume.rs:957, fmt to bformat!, no tag/row): APPLIED. rule-violation. Tag + new DEV resume.150 (resume.cc:505).
- R5b-1 F2 (indentation 808-1096): APPLIED. cosmetic. Rust lines of save_name..load_filenames dedented to column 0 (mirror lines untouched); load_progress body left as is (R5b-2 range, not flagged).
- R5b-2 F1 (resume.rs:1251, "Couldn't load mtimes"): APPLIED. rule-violation. DEV resume.151 (resume.cc:701).
- R5b-2 F2 (resume.rs:1306, "Torrent needs to be verified"): APPLIED. rule-violation. DEV resume.152 (resume.cc:736).
- R5b-2 F3 (aliasing, D-108(a)): APPLIED. rule-violation. `add_peers`, `load_peers`, `load_labels`, `load_group`, `load_dnd`, `load_file_priorities`, `load_single_speed_limit`, `load_speed_limits`, `load_ratio_limits`, `load_idle_limits`, `load_name`, `load_filenames`, `load_progress` take `tor: *mut tr_torrent` (D-070..D-072 form); each member call is `unsafe { (*tor).m(..) }` with a SAFETY line directly above (tags above SAFETY), read-only helpers get a short shared reborrow `unsafe { &*tor }` for the call only. The 11 `unsafe { &mut *tor }` sites and their "lives only for this call" SAFETY lines in `load_from_file` are removed (raw pointer passed through). The `load_progress` helper write (`load_checked_pieces`) now has no live `&mut tr_torrent`. `tr_peerMgrAddPex` / `tr_torrentUseSessionLimits` already took `*mut`.
- R5b-2 F4 (info_hash_string stub): APPLIED. rule-violation. `stubs/torrent.rs` now returns `&crate::crypto_utils::tr_sha1_string` (magnet_metainfo.rs:107 type); the only caller, resume.rs load_from_file, adds `.operator_string_view()`. No other callers.
- R5b-2 F5 (use placement vs torrent.001 tag): APPLIED. cosmetic. `use crate::bitfield::*;` moved to the sorted top of the use block (rustfmt order), tag again directly above `block_info`.
- COORD (a): done (F3). (b) file_subpath stub and (c) variant glue blocks: 5c carries, not changed (resume.500 remains). (d) correction lines below. (e) all other findings fixed.

## Classification
F1, R5b-2 F1, F2, F3, F4: rule-violation. Both cosmetics fixed. No wrong-behaviour.

## DEV ids
Added resume.150 (resume.rs 983), resume.151 (1286), resume.152 (1344). Locators refreshed to the tag lines: resume.101 329, resume.200 1395, .201 1412, .202 1424, .203 2022, resume.500 882, 934, 1000, torrent.001 8, 475. resume.100 (314), torrent.008/009 and session.008 unchanged. UB-resume-150 anchor is by tag, unchanged.

## D-108(d) correction lines
- BF5b report (R5b-2 C3): the claim in step 2 that the stub signatures "follow torrent.h" is qualified: `tr_torrent::info_hash_string` returned `&Vec<u8>` against torrent.h:556 (`tr_sha1_string const&`); corrected in this RF. The `file_subpath` stub (torrent.h:482 `std::string const&`) is a known exception, DEV resume.500, fixed in 5c.
- T5b-2 notes (R5b-1 C5): "no replaced-library use in 415-745" and "DEV ids: none used" are wrong. resume.cc:505 (resume.150), :701 (resume.151) and :736 (resume.152) are fmt::format replacements with DEV rows and tags.

## Evidence
CI PASSED (ci-logs/ci-run-p2w5-RF5b-1.log; fmt, line-check OK 1182 lines, count-unsafe all with SAFETY for resume.rs 83/83). cargo test --workspace: 564 passed / 0 failed / 9 ignored (ci-logs/cargo-test-p2w5-RF5b-1.log). pass-compare: 387 expected / 387 passed / 0 failed / 0 missing, 7 extra (ci-logs/pass-compare-p2w5-RF5b-1.log).
