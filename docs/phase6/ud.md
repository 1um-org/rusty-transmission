# Phase 6 U-D: command line tool bug fixes (UB-edit-300, UB-edit-301, UB-utils-004)

Branch `p6-ud`. Files: `crates/utils/src/edit.rs`, `crates/libtransmission/src/utils.rs`; new tests `crates/utils/src/tests/p6_ud_edit.rs` (+ `[[test]]` entry in `crates/utils/Cargo.toml`) and `#[cfg(test)] mod p6_ud_tests` at the end of `utils.rs`. The triage (docs/phase6/U0-ub-triage.md section 3, U-D) premise held for all three bugs; all fixed locally.

## Fixes (smallest local change, line mapping kept, lines tagged `// [p6-fix: UB-...]`)

| Bug | Fix |
|---|---|
| UB-edit-300 (`removeURL`, edit.cc:159) | Before the "use the next tracker as announce" block, `announce_list` is reset to null and looked up again with `tr_variantDictFindList(metainfo, TR_KEY_announce_list, ...)` (2 added lines). Note the real effect: the erase of the `announce-list` entry shifts the next map entry into its slot, so the stale pointer saw a different top-level value as the tier list. Observed before the fix with `{announce, announce-list, nodes}`: `nodes` (`[[host, port]]`) was read as the tiers and announce was set to the DHT node host (`Added 'host.name' to announce`). The SAFETY note above the `tr_variantListChild` call was updated. |
| UB-edit-301 (`tr_main`, edit.cc:389, :399) | `changed = addURL(..)` and `changed = setSource(..)` become `changed \|= ...` (one tag line each; the SAFETY note stays directly above the `unsafe`). `-r` still runs between them and already used `\|=`. |
| UB-utils-004 (`tr_num_parse_range`, utils.cc:526) | `if i == range.high { break; }` before `i += 1` (1 added line + tag). `low > high` still yields nothing; `1-2147483647` still allocates 2^31 ints by design. |

## Regression tests (each fails before its fix, passes after)

`crates/utils/src/tests/p6_ud_edit.rs` runs the real `transmission-edit` binary on a temp file (so the tr_getopt global state is not shared):

| Test | Before the fix | After |
|---|---|---|
| `edit_remove_last_tracker_does_not_read_erased_announce_list` (`-d udp:A` on `{announce, announce-list, nodes}`) | FAILED: stdout had `Added 'host.name' to announce` | ok (output `d5:nodes...e`, no `announce`, no `announce-list`) |
| `edit_remove_then_noop_add_still_saves` (`-d udp:B -a udp:A`, A already present) | FAILED: `Changed 0 files`, file not written | ok (`Changed 1 files`, tier B gone) |
| `edit_remove_then_noop_source_still_saves` (`-d udp:B -s S`, S already the source) | FAILED: `Changed 0 files` | ok |
| `utils::p6_ud_tests::num_parse_range_int_max_terminates` (`2147483647`, `2147483646-2147483647`, `1-3,7`; thread + 20 s deadline) | FAILED: `attempt to add with overflow` panic in the worker (debug build; a release build wraps and loops/OOMs, as the P4 repro did) | ok |

Runs: `cargo test -p utils --test p6_ud_edit` (3 failed before, 3 passed after) and `cargo test -p libtransmission --lib p6_ud` (1 failed before, 1 passed after), in the worktree container.

## Gates

`ci-logs/ci-p6-ud.log` (main tree, not committed): CI PASSED. Tests 766 passed / 0 failed / 14 ignored over 58 binaries (baseline 762 / 0 / 14: +3 new integration tests, +1 new lib test). count-unsafe unchanged (TOTAL unsafe=4274 SAFETY=4258, 0 MISSING; no `unsafe` added or removed; `edit.rs` 31 unsafe / 30 SAFETY lines as before). fmt, clippy -D warnings, line-check all pass.

## G3: difftest-lib whole-program runs

Not run here (needs the C++ reference image). General rule for UB-edit-301: `|=` differs from `=` whenever an earlier option (`-d`, `-a`, `-r`) changed the file and a later no-op `-a` or `-s` follows (`-a Y -s S` with S already the source, `-r A B -s S`, `-d X -a/-s ...`). Expected NOT to differ from the C++ reference: `tools/difftest/lib-programs.sh` has no `-d` + `-a`/`-s` combination, and the one multi-option case that could be affected, `combo-thor` (`-a ... -s S -r ...`), is not: the Thor torrent has no `source` field (checked), so `-s S` changes the file and `changed` is true either way, and none of its `-d` cases erases the whole `announce-list` (the ubuntu torrent keeps tier 2 after `-d` of tier 1; `delete-nonexistent` changes nothing), so the re-lookup in UB-edit-300 returns the same pointer as before. The `range` cases exclude INT_MAX inputs (U9a), so UB-utils-004 is unreachable from the generated corpus. The integrator should still run `scripts/difftest-lib.sh` and `scripts/difftest-parsers.sh` per the plan; any difference there would be a real finding. Inputs that now differ from the reference by design: `transmission-edit -d <last tracker> ...` on a torrent with a `nodes`-like list after `announce-list`, `-d X -a <present>` / `-d X -s <same>` (file now saved, count 1), `tr_num_parse_range("2147483647")` (returns [2147483647] instead of never ending). Add repro cases under `tools/difftest/repro/` only as documentation; they must not enter the compared corpus.

## Rows for the integrator

DEVIATIONS.md (append):

```
DEV edit.270 | crates/utils/src/edit.rs | 328 | p6-fix | utils/edit.cc:159 | removeURL looks `announce-list` up again (announce_list = null, then tr_variantDictFindList) before the "use the next tracker as announce" block, because the `-d` removal may have erased it and the erase shifts another entry into its slot (upstream reads the stale pointer, UB-edit-300; P6 U-D)
DEV edit.271 | crates/utils/src/edit.rs | 768 | p6-fix | utils/edit.cc:389 | `changed = addURL(...)` is `changed |= addURL(...)` so an earlier removeURL/replaceURL change is not lost when the add is a no-op (UB-edit-301; P6 U-D)
DEV edit.272 | crates/utils/src/edit.rs | 788 | p6-fix | utils/edit.cc:399 | `changed = setSource(...)` is `changed |= setSource(...)`, same reason (UB-edit-301; P6 U-D)
DEV utils.020 | crates/libtransmission/src/utils.rs | 1242 | p6-fix | libtransmission/utils.cc:526 | tr_num_parse_range stops the expansion loop at range.high (`if i == range.high { break; }` before `i += 1`) so a range ending at INT_MAX terminates instead of overflowing the int counter (UB-utils-004; P6 U-D)
```

UPSTREAM_BUGS.md: in each entry set `status: fixed-in-port (P6 U-D, <commit>)` and replace `translated-as`:
- UB-edit-300: `translated-as: fixed in P6 U-D (DEV edit.270): announce-list is looked up again before the block reads it; regression test crates/utils/src/tests/p6_ud_edit.rs edit_remove_last_tracker_does_not_read_erased_announce_list. The upstream defect is a stale pointer after the erase (it can alias the next map entry), not only a dangling read; the uninitialised-pointer path is covered too (re-lookup gives null).`
- UB-edit-301: `translated-as: fixed in P6 U-D (DEV edit.271, edit.272): both assignments are |=; regression tests edit_remove_then_noop_add_still_saves and edit_remove_then_noop_source_still_saves in crates/utils/src/tests/p6_ud_edit.rs.`
- UB-utils-004: `translated-as: fixed in P6 U-D (DEV utils.020): loop breaks at range.high; regression test utils::p6_ud_tests::num_parse_range_int_max_terminates (crates/libtransmission/src/utils.rs).` Also update docs/phase4/U9a-replaced-libs.md section 1 note if the integrator keeps it in sync (the repro `lib-range-int-max.range.cases` now terminates in the Rust driver only).

LEDGER.csv: no row changes (no new translated file; test files carry no upstream marker).
