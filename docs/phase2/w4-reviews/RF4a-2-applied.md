# RF4a-2 applied: session_alt_speeds.rs and session_alt_speeds_test.rs

Sources: R4a-1 (session_alt_speeds.rs section, incl. DEVIATIONS.md:608) and R4a-2 (session_alt_speeds_test.rs section). Rulings D-075(d), (e). Line numbers are of the post-fix files.

## session_alt_speeds.rs (R4a-1, 10 findings)

| # | finding | result |
|---|---|---|
| 1 | `update_minutes` private upstream, was `pub fn` | applied (no modifier) |
| 2 | `update_scheduler` private, was `pub fn` | applied |
| 3 | `set_active__2` private, was `pub fn` | applied (private `unsafe fn`, see 7) |
| 4 | `is_active_minute` private, was `pub fn` | applied |
| 5 | class copyable, derive `Copy` (all fields Copy) | applied (`Clone, Copy, Debug`) |
| 6 | `std::localtime` null deref, UB entry plus null check | applied: UB-session_alt_speeds-001 in UPSTREAM_BUGS.md (ub-memory, translated-as: panics); `// [upstream-bug: UB-session_alt_speeds-001]` above the code; `assert!(!tm_ptr.is_null())` before the deref (D-075(d)) |
| 7 | `&mut self` across `is_active_changed` (D-075(e)) | applied: `set_active__2` is `unsafe fn(this: *mut Self, ..)`, field place expressions only, mediator reached through `(*(*this).mediator_)`; callers `load` and `set_active` pass `self` as a raw pointer in tail position (`check_scheduler` reaches it via `set_active`). DEV session_alt_speeds.004. Residual: the public entry points that start the chain (`set_*`, `check_scheduler`) still hold `&mut self` up the stack, as in the RF3d-3 port_forwarding precedent; Miri item (RULEBOOK 12) |
| 8 | gap text at the Fields tuple | applied: reworded to say `Field::new` is not a const fn, so the tuple is built from struct literals (the tag is kept, its claim was imprecise rather than wrong) |
| 9 | `#include <utility>` tag text | applied ("C++ standard library") |
| 10 | DEVIATIONS.md:608 wording | applied as an appended `CORRECTION session_alt_speeds.003` (file is append-only): BF4a also removed `,,` from seven literal lines |

## session_alt_speeds_test.rs (R4a-2, 6 findings)

| # | finding | result |
|---|---|---|
| 1 | `MockMediator__Change` lacks `#[repr(C)]` | applied |
| 2 | `MockMediator` lacks `#[repr(C)]` | applied |
| 3 | `SessionAltSpeedsTest` lacks `#[repr(C)]` | applied |
| 4 | `MockMediator` protected, must be `pub(crate)` | applied (`pub(crate) struct`) |
| 5 | `ArbitraryTimestamp1` protected, `pub(crate)` | applied |
| 6 | `midnightSundayMorning` protected, `pub(crate)` | applied |

Counts: 16 findings, 16 applied, 0 not applied, 0 already conforming. Not touched: the protected `pub type SessionAltSpeedsTest__ChangeReason` alias (not in the review; an alias, no effect on behaviour).

## Verification

- line-check OK for both files.
- `scripts/ci.sh` (`ci-logs/ci-run-p2w4-RF4a-2.log`): CI PASSED (session_alt_speeds.rs 9 unsafe / 9 SAFETY; tests 2 / 2; no MISSING). The tree also held RF4a-1's concurrent edits.
- `cargo test -p libtransmission -- --test-threads=1` (`ci-logs/cargo-test-p2w4-RF4a-2.log`): 421 passed, 0 failed, 9 ignored.
- pass-compare (`ci-logs/pass-compare-p2w4-RF4a-2.log`): 293 expected, 293 passed, 0 failed, 0 missing (7 extra as before).
