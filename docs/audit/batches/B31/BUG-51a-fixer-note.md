# BUG-51a fixer note (B31-S): transmission-edit/show/create (A14-B1, A14-B2, A14-B11, UB-utils-003, UB-show-300)

Base: B31-S after `git cherry-pick 804fb883 5ba21c6d` (BUG-34 from B31-V; the raw-NUL key compare needs it).

## What changed
- edit.rs (A14-B1): `-r ""` is rejected in `parseCommandLine` (error on stderr, return 1 = exit 1, file untouched); `replaceSubstr` returns the input unchanged for an empty needle (defence in depth). DEV edit.301.
- show.rs (UB-utils-003, A14-B2): scrape response travels over `std::sync::mpsc` (callback sends, `tr_main` does `recv()`); the condvar/mutex and both raw-pointer `unsafe` blocks are gone (show.252). The inverted `otop` check is fixed: `otop.is_none()` prints "error parsing scrape response" and continues, then `let Some(mut top) = otop else { continue }` (show.253). The info hash is compared against the raw quark bytes; with BUG-34 the view keeps embedded NULs, so hashes containing 0x00 match (show.254, no code change beyond the comment).
- show.rs (UB-show-300): `compareSecondField` uses `<` instead of `<=` (show.255); the sort comparator stays Less/Greater/Equal built from it, now a strict weak order.
- create.rs (A14-B11): `-s` scaling uses `checked_mul` into u64 (also for the `M` suffix), the result must fit u32 and be 0 or a power of two, else "ERROR: piece size must be at least 16 KiB and must be a power of two." and exit 1 (create.251). `-s 2M` unchanged.
- crates/utils/tests/bug51a.rs (new, auto-discovered; Cargo.toml untouched): 7 binary tests, each child process wall-clock bounded (5-30 s, killed on timeout); `--scrape` tests use an in-process tracker stub on 127.0.0.1 (random port, HTTP/1.0 reply), no public network.

## Tests (GR) and evidence
Logs: ci-logs/gr-B31-BUG-51a-before.log (4 failed, 3 passed), ci-logs/gr-B31-BUG-51a-after.log (7 passed). Run: `cargo test -p utils --test bug51a`.
- bug51a_edit_empty_needle_is_rejected: FAIL before ("hung (killed after 5 s)"), ok after.
- bug51a_create_piece_size_overflow_is_rejected: FAIL before (`-s 4194304` accepted), ok after.
- bug51a_scrape_valid_body_with_nul_hash_prints_counts: FAIL before (no "12 seeders, 34 leechers", inverted check), ok after.
- bug51a_scrape_bad_body_prints_error_without_panic: FAIL before (panic at show.rs:734 unwrap of None), ok after.
- bug51a_show_bytes_sort_with_ties_is_deterministic (200 equal-size files, `--bytes`): passes before AND after. The tie-induced `sort_unstable_by` panic of UB-show-300 could not be provoked with this toolchain; it is a regression guard, not a failing-before GR. The `<` change is by code inspection.
- bug51a_create_piece_size_not_power_of_two_is_rejected and bug51a_create_piece_size_2m_still_works: pass before and after (the later `set_piece_size` check already rejected non-powers of two; controls).
Also green: whole `cargo test -p utils`, `cargo check --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`, line-check on edit.rs, show.rs, create.rs.

## Suggested DEV ids (checked free on port, C30, C30-SES, C30-TOR; show.187 is a WITHDRAWN id, not reused)
edit.301 (empty -r needle rejected), show.252 (mpsc channel), show.253 (scrape parse check), show.254 (raw hash compare), show.255 (`<` in compareSecondField), create.251 (checked -s).

## UPSTREAM_BUGS
Upstream-inherited (yes): A14-B1 (infinite loop), A14-B11 (wrap), UB-utils-003 / A14-B2 (inverted check, condvar without predicate), UB-show-300 (`<=`; fixed in upstream 4.1.x d1d752341). The NUL-truncation half of A14-B2 was a port defect fixed by BUG-34. Anchors `[upstream-bug: UB-utils-003]` and `[upstream-bug: UB-show-300]` were replaced by deviation anchors; paperwork should move them in the rows.

## unsafe (grep -c unsafe), base -> branch
show.rs 14 -> 12; create.rs 4 -> 4; edit.rs 2 -> 2.

## DEFERRED
none.
