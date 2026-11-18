# A56 RW-16 fixer note (resume.rs load/save rewrite)

last-1to1: 9f9a6ba0 (`git show 9f9a6ba0:crates/libtransmission/src/resume.rs`). Mapping (`//|`) dropped; both sections are now `//@ rewritten-from:` (cache.rs precedent). `scripts/ci-inner.sh` step [e] selects files by `//@ upstream:`, so line-check skips resume.rs; line-check on tests/resume_test.rs (still 1:1, tests appended after the mapped part) is OK (ci-logs/gate-A56-RW16-lc-dev.log).

## What changed (resume.rs 1998 -> 735 lines)
- `FileListAlignment` is a real enum (`of`, `has_entry`); `aligned_entries` is the one shared prelude of the per-file lists (dnd, priority, files); `load_file_list`/`save_file_list` are the per-file list loader/builder.
- `Loader::field::<V, T>(flag, key, |helper, v| ..)` is the one scalar-field helper: gate on the wanted flags, key lookup, range check by `T: TryFrom<V>` (a value that does not fit is skipped, never wrapped: subsumes the BUG-28 `and_then(try_from)` calls; `ValidPriority`/`NonEmpty` carry the bandwidth-priority and non-empty-string checks), apply, record the flag. `Loader::group` is the same for the list/dict groups.
- `load_progress` split: `load_mtimes` (mtimes + legacy time_checked + alignment) and `legacy_time_checked`.
- `load_from_file` is the field table; `save` uses `save_file_list` for priority/dnd/files.
- Public API unchanged: `resume::load(&mut ResumeHelper, fields, &ctor)`, `resume::save(&mut ResumeHelper)` (torrent.rs untouched). The `load(&mut tr_torrent)` shape is not added: the setters live on the helper, so a tor-shaped core would only wrap it. Call-site switch deferred to assembly after RW-27.
- C55-BUG49 statements kept textually identical (`bitfield.set_raw(raw.as_ptr(), raw.len());` in raw_to_bitfield, `blocks.set_raw(raw.unwrap().as_ptr(), raw.unwrap().len());` in load_progress; same indentation as the 1:1 file), so a rebase can re-apply them.
- On-disk format byte-compatible: pinned by the save-bytes golden.

## Unsafe (grep -c unsafe), resume.rs: 2 -> 2 (add_peers `tr_peerMgrAddPex`, load_from_file `(*t.session).resumeDir()`; both deferred as in UNS-11, both with SAFETY). count-unsafe MISSING stays 0 (no new unsafe).

## DEV rows pointing at old resume.rs lines (paperwork: mark superseded by RW-16, line numbers stale)
resume.100, 101, 150, 151, 152, 200, 201, 202, 203, 501, 502, 503, 504, 505 (WITHDRAWN resume.500 too). The `[deviation: resume.N]` tags are kept on the corresponding statements, so devcheck is green (15 rows, 0 findings) without edits to DEVIATIONS.md. No behaviour change, no new row.

## Golden tests (tests/resume_test.rs, `rw16*`; pass on the unchanged base and after)
rw16LoadFullFile, LoadEmptyAndMissingKeys, LoadOutOfRange (negative/overflowing corrupt, downloaded, uploaded, max_peers, bandwidth_priority, seq-from-piece, ratio_mode, idle, file priorities), LoadMisalignedLists (legacy skip-empty-files lists), LoadUnusableLists, LoadBadEntriesInLists, LoadDuplicateAndProgress, LoadProgressBadBlocks, LoadProgressBitfieldKey, LoadNotADict, SaveBytes (exact benc bytes). Each load test pins the returned fields mask and a dump of the resulting state. No reference-written .resume files exist in the repo (searched `*.resume`, tools/diskcompat has only scenario code), so the inputs are built with the variant API and written with the benc serializer.
Logs: ci-logs/gr-A56-RW16-golden-before.log (base source, 30 passed incl. 11 rw16), gr-A56-RW16-after.log (30 passed), gr-A56-RW16-neighbours.log (move 31, rename 3, remove 11, torrent 62, resume doctests 3), gate-A56-RW16-build.log (build --workspace --all-targets, clippy -D warnings, fmt --check clean).
