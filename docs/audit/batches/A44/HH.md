# A44 HH: host-hash vendor coverage and UB status checks (base 0fb5bae0)

## 1. host_hash covers vendor/
Log: `ci-logs/hosthash-A44-HH.log` (scratch copy from `git archive 0fb5bae0`, `docker-ci.sh` lines 45-52 sourced verbatim; no real vendor/ touched; scratch deleted).
- `host_hash` (copy-sources.txt includes `vendor`): before 5297c5cc..., after appending a line to `vendor/regex/Cargo.toml`: 12933e8e... DIFFERENT. A cached PASS keyed on the source hash is invalidated.
- Image side: the Dockerfile line 30-31 hash command, run on the same tree, gives the identical value before (5297c5cc...) and after (12933e8e...). Its COPY list takes `vendor` (Dockerfile:21) and the dockerignore allows `!vendor` and `!vendor/**` (Dockerfile.dockerignore:8,51), so the image-side hash sees vendor/ the same way.
- Known blind spot (same on both sides, so it never causes a false mismatch): both commands use `-not -path '*/target/*'`, so files under a `target/` directory inside vendor/ (e.g. `vendor/cc/src/target/generated.rs`) are not hashed; editing one leaves the hash unchanged (shown in the log). Not a fix needed for the owed question; mention only. (The `bfs: error: upstream/web/public_html` lines in the log are the missing submodule in the git-archive copy; harmless, both hashes see the same tree.)
No "Proposed fix" needed.

Status line for UPSTREAM_BUGS/DECISIONS paperwork: `- docker-ci host/image source hash (A44 HH): covers vendor/ (edit of vendor/regex/Cargo.toml changes host and image-side hash; log ci-logs/hosthash-A44-HH.log); files under vendor/**/target/ are excluded from both hashes (same on both sides).`

## 2. Status of UB-quark-001, UB-session-552, UB-utils-004 on port
Run (dev container, slot heavyA2): `ci-logs/ub-A44-HH-tests.log`: 4 passed, 0 failed, 1067 filtered out.
- UB-quark-001: code site `quark.rs:3094-3097` (`tr_quark_get_string_view`, anchor in place). Safe indexing, bounds-checked: an invalid quark panics, no memory UB; ids come from `quark_new_locked` which holds one lock over lookup, id and push (`ret - TR_N_KEYS < len()`). Matches ledger-bugs.md:99 "not a bug". UPSTREAM_BUGS.md entry (line 116) still says `status: open`; the note at line 912 already says "UB-quark-001 is the unchecked index only".
- UB-session-552: fixed. Code `session.rs:3930,3940` (DEV session.555). Test `tests::session_test::SessionTest_p6BandwidthGroupLimitsSurviveRestart` exists and passes.
- UB-utils-004: fixed. Code `utils.rs:1412-1414` (`if i == range.high { break; }`, DEV utils.020). Test `utils::p6_ud_tests::num_parse_range_int_max_terminates` exists and passes.

Ready status lines:
- UB-quark-001: not a bug in the port (checked A44 HH, ledger-bugs.md:99). `tr_quark_get_string_view` (quark.rs:3094) indexes with bounds checks, so an unknown quark panics (correct precondition failure) and there is no out-of-bounds read; every id comes from `tr_quark_new`, which computes the id and pushes under one lock. No test needed; the QUARK-RACE stress tests `bug34_concurrent_new_quark_is_consistent` and the BUG-70 test cover the mapping.
- UB-session-552: fixed in P6 (U-A, 92b19b8), re-checked on port 0fb5bae0 (A44 HH): `session.rs:3930,3940`; test `SessionTest.p6BandwidthGroupLimitsSurviveRestart` passes (ci-logs/ub-A44-HH-tests.log). DEV session.555.
- UB-utils-004: fixed in P6 (U-D, 526ddde), re-checked on port 0fb5bae0 (A44 HH): `utils.rs:1412-1414`; test `utils::p6_ud_tests::num_parse_range_int_max_terminates` passes (ci-logs/ub-A44-HH-tests.log). DEV utils.020.

## 3. UB-announce_list-001 and UB-crypto_utils_openssl-001
- announce_list-001: fix in f4c00e4 (u15): `next_unique_id` is a function-local `AtomicU32::fetch_add` (`announce_list.rs:584-588`). Existing tests: only the single-threaded uniqueness check in announce_list_test (upstream port). BUG-34/BUG-70 (quark_test.rs) cover the quark table only, not this. New test added.
- crypto_utils_openssl-001: fix in f4c00e4 (u15): the `strings_loaded` flag is gone; `log_openssl_error` calls `openssl::init()` (a `std::sync::Once`) (`crypto_utils_openssl.rs:82-101`). The function is private and runs only after a failing OpenSSL call, which no test can induce without library edits. BUG-34/70 do not touch it. New test added: concurrent first use of the public openssl paths (SHA-1, SHA-256, RAND_bytes) from 8 threads with exact digest checks. It does not reach `log_openssl_error` itself (state this limit).
- Tests in `crates/libtransmission/src/tests/a44_ub_regress.rs` (+ one `pub mod` line in tests/mod.rs): `a44_ub_announce_list_001_concurrent_lists_get_unique_tracker_ids` (8 threads x 200 trackers, all ids unique), `a44_ub_crypto_utils_openssl_001_concurrent_first_use_is_correct`. Both pass. Neither can fail before a fix on safe Rust (the race is gone by construction); they pin the property and give Miri/TSan a concurrent path (reduced sizes under `cfg!(miri)`).
- Note: tests/mod.rs is marked `@generated` by gen_mods.py, but the other hand-written regress files (bug67_regress etc.) are plain `pub mod` lines in it too; I followed that pattern (gen_mods.py has no regress rule, so a regeneration check should be run by the COORD).

Ready status lines:
- UB-announce_list-001: fixed in P6 (u15, f4c00e4): `next_unique_id` is an `AtomicU32::fetch_add` (announce_list.rs:584). Stress test added in A44 (HH): `tests::a44_ub_regress::a44_ub_announce_list_001_concurrent_lists_get_unique_tracker_ids` (8 threads x 200 trackers, ids unique); cannot fail before on safe Rust, the race was removed by construction.
- UB-crypto_utils_openssl-001: fixed in P6 (u15, f4c00e4): `log_openssl_error` uses `openssl::init()` (std::sync::Once) instead of the unsynchronised flag (crypto_utils_openssl.rs:82-101). Stress test added in A44 (HH): `tests::a44_ub_regress::a44_ub_crypto_utils_openssl_001_concurrent_first_use_is_correct` (8 threads, public SHA-1/SHA-256/RAND paths, exact digests); it does not reach the private `log_openssl_error` (needs a failing OpenSSL call), cannot fail before on safe Rust.
