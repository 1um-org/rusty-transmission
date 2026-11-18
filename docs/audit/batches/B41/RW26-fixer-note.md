# RW-26 fixer note (cell B41): transmission-edit announce walkers

## What changed
- `crates/utils/src/edit.rs` declared rewritten: marker `//@ rewritten-from: utils/edit.cc`, all `//|` mirror lines and `[no-equivalent]` notes dropped. **last-1to1 = 0629ecfd.**
- One walker `for_each_tracker(metainfo, prune_empty, visit) -> bool` with `Action { Keep, Replace(Vec<u8>), Remove }` replaces the three duplicated walks. `removeURL`, `replaceURL` and `announce_list_has_url` are now closures over it. `addURL` re-looks up `announce-list` instead of holding a borrow across the walk (same behaviour). `prune_empty` (the only parameter beyond the design sketch) keeps `-d`'s empty-tier / empty-announce-list pruning, which `-r` and `-a` never did.
- Typed getopt: `enum Opt { Add, Delete, Replace, Source, Version, Done, Positional, Error }` + `Opt::from_code`; `parseCommandLine` matches on it. Empty `-r` needle guard (edit.301, both in parse and replaceSubstr) kept. Output, exit codes, messages unchanged.

## Tests
- Added to `crates/utils/src/tests/p6_ud_edit.rs`: 12 `rw26_golden_*` tests (-r across tiers / one node / no match; -d middle node, last node removes tier, announce promotion, url in several tiers, all trackers, absent; -a new tier, noop; combined -d -r -a). Written first and run on base 0629ecfd: all pass on base after correcting my own expectations to the base output (3 expectations were hand-derived wrong; the base output is the golden). Existing tests unchanged.
- Counts (cargo test -p utils): before 50 passed (9 lib, 7 bug51a, 13 p6_u18, 15 p6_ud_edit incl. 12 new, 6 run_transmission_show) after 50 passed. Logs: ci-logs/ut-B41-RW26-before.log (base, golden tests included), ci-logs/ut-B41-RW26-after.log (also contains workspace check, clippy -D warnings, fmt --check, all rc 0).

## Evidence / records
- Unsafe in edit.rs: before 2, after 2 (optarg_sv, child_of; unchanged).
- Behaviour changes needing DEV rows: none.
- DEV rows pointing at removed lines: edit.001 (the `while ((c = tr_getopt...` loop form) no longer exists (parse is now `loop { match next_opt }`); suggest WITHDRAWN/superseded by RW-26. All other `[deviation: edit.NNN]` anchors are retained; line numbers moved (edit.250..300 rows cite old lines). LEDGER: `1:1 mapping dropped (RW-26), last-1to1:0629ecfd`, line_checked n/a (rewritten).
- DEFERRED: none.
