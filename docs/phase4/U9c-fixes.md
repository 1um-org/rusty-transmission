# Phase 4 U9c: fixes for U9a class A (fmt NaN, `tr_clientForId`) and regression tests for U5b's fixes

Tool input for the coordinator. Run 2026-11-16, branch `port`, aarch64 Docker. Sources: `docs/phase4/U9a-replaced-libs.md` section 1 (A1, A2), `docs/phase4/U5b-fixes.md` (F-U5-1, F-U5-2), D-170.

## 1. Fixes

### A1: `shim::fmt_locale_float` printed `NaN`

`crates/libtransmission/src/shim/fmt.rs:201` (`fmt_locale_float`). `{fmt}` prints `{:.NLf}` of a NaN as `nan` / `-nan` (sign bit) and of an infinity as `inf` / `-inf`, never grouped and without a decimal point. Rust's `format!("{:.*}", prec, x.abs())` printed `NaN` and the sign test excluded NaN. Now NaN and infinity return early with the `{fmt}` text (same spelling as `fmt_float` in the same file, which was already right for NaN, inf and -inf; checked). Finite values go through the unchanged path (the sign test no longer needs `!x.is_nan()`). Visible effect: `transmission-remote -f` on a torrent with a zero-length file prints `nan%` like the C++ build.

A second use site of the same root cause was found by the rerun of `difftest-lib pct` (case 56, input `-NaN`): `tr_truncd` (`utils.rs:1267`, tag `utils.009`) formatted the double with Rust's `{:.*}` straight inside `format_to_n`, so the text was `NaN`, parsed back to +NaN, where upstream's `-nan` parses to -NaN. The printed percent was already equal, only the returned bit pattern differed. New `shim::fmt_fixed(x, prec)` (`shim/fmt.rs`, `{:.Nf}` with fmt's `nan` / `-nan` / `inf` / `-inf`, re-exported in `shim/mod.rs`) is used at that one site (`format_args!("{}", fmt_fixed(x, f64::DIGITS as usize))`; the `//|` lines are unchanged).

DEV: there is no new tag (the shim is not a translated file; its use sites carry `utils.009`, `utils.010`, `utils.011`, `utils.012` and the `Values::to_string` rows). `DEVIATIONS.md` gets `CORRECTION utils.010 | ...` (new NaN/inf behaviour of `fmt_locale_float`, which the three `tr_strpercent` rows use) and `CORRECTION utils.009 | ...` (`fmt_fixed` at the `tr_truncd` row). No new DEV id was added because the existing rows already cover every use site and a second tag on the same lines would be a duplicate.

Not fixed, for the coordinator: other places format a double with Rust's `{}` / `{:.N}` where fmt would print `nan` / `-nan`, e.g. `variant_benc.rs:711` (`write_real`, `{:.6}`) and the `{:.0}` rows in `remote.rs:1698,1712` (floored values, finite in practice). Not exercised by U9a's cases; a NaN reaching `write_real` would print `NaN` instead of `-nan`.

### A2: `tr_clientForId` table search

`crates/libtransmission/src/clients.rs:1248-1249` (tag `// [deviation: clients.015]`), upstream `clients.cc:668`. Cause (U9a): `Clients` is sorted but not partitioned with respect to the truncating `Compare` for keys under the prefix pairs `-WT`/`-WT-`, `M`/`Mbrst`, `Q`/`QVOD`, so two independent `partition_point` calls return other entries than libstdc++'s mid-point `std::equal_range`. Fix: new `crate::shim::equal_range(slice, key, comp_it_val, comp_val_it) -> (begin, end)` in `crates/libtransmission/src/shim/slice.rs:86` (re-exported in `shim/mod.rs`), a literal port of libstdc++'s `std::equal_range` (`bits/stl_algo.h`): the mid-point loop (`comp(middle, val)` advance, `comp(val, middle)` shrink to the left half), then on the first equivalent element `__lower_bound` on `[first, middle)` and `__upper_bound` on `[middle + 1, first + len)` (private helpers `lower_bound_range`, `upper_bound_range`, ported the same way). The original `//|` lines and the surrounding code are untouched; only the one statement that built `(eq_begin, eq_end)` changed.

DEV: `DEV clients.015` (category `replaced-library`: `std::equal_range` is a C++ standard-library algorithm replaced by a shim, rulebook section 5; it is the equal_range row that U9a found missing). The other `std::equal_range` sites (`cache.rs:489`, `torrents.rs:381,440`, `file_piece_map.rs:488`) keep their `partition_point` mapping: their comparators are strict weak orders over sorted unique keys, so both algorithms agree; only `clients.cc` compares on truncated keys. Not changed here.

### UPSTREAM_BUGS.md

`UB-utils-004` appended (`tr_num_parse_range`, `utils.cc:526`, `for (auto i = range.low; i <= range.high; ++i)` with `high == INT_MAX`: endless loop and undefined overflow), `translated-as: faithful behaviour (reproduced in Rust (P4 U9a, D-170))`, `status: open`. Anchor `// [upstream-bug: UB-utils-004]` added above `let mut i = range.low;` in `crates/libtransmission/src/utils.rs:1236`.

## 2. Tests added

| Test | File | What it checks |
| --- | --- | --- |
| `tr_strpercent_nan_prints_like_fmt` (un-ignored) | `tools/difftest/tests/lib_regress.rs` | `tr_strpercent(NaN)` is `nan`, `tr_strpercent(-NaN)` is `-nan` |
| `client_for_id_finds_bitlet_and_mainline` (un-ignored) | `tools/difftest/tests/lib_regress.rs` | `-WT1386-...` is `BitLet 1.3.8.6`, `Mi'Yv7pB...` is `BitTorrent` |
| `Client_phase4_clientForId_equal_range_prefix_pairs` | `crates/libtransmission/src/tests/clients_test.rs` (Rust-only section at the end, marked "not translated from upstream") | the two ids above plus the `Q...` id that C++ does not match (raw `QWEvn_P]`; the old code said "Queen Bee") |
| `Utils_phase4_strpercent_nan_and_inf_print_like_fmt` | `crates/libtransmission/src/tests/utils_test.rs` (Rust-only section) | `nan`, `-nan`, `inf`, `-inf` through `tr_strpercent` |
| `Utils_phase4_truncd_keeps_nan_sign` | `crates/libtransmission/src/tests/utils_test.rs` (Rust-only section) | `tr_truncd(+NaN)` stays positive, `tr_truncd(-NaN)` keeps the sign bit, `tr_truncd(1.239, 2) == 1.23` |
| `shim::fmt::tests::locale_c_has_no_grouping` (extended) | `shim/fmt.rs` | `fmt_locale_float` of NaN, -NaN, inf, -inf; `fmt_fixed` of NaN, -NaN, inf, -1.5, -0.0 |
| `shim::slice::tests::equal_range_matches_partition_point_on_partitioned_input` | `shim/slice.rs` | the new helper equals two `partition_point` calls on a partitioned input, empty slice gives `(0, 0)` |
| `Phase4Regress_bandwidth_cross_thread_raw_speed_read_does_not_panic` (F-U5-1) | `crates/libtransmission/src/tests/phase4_regress.rs` (new, no upstream counterpart, no `//@ upstream`, listed in the regenerated `tests/mod.rs`) | `root -> child -> leaf` bandwidth objects, limited both ways; one thread loops `get_raw_speed` and `get_piece_speed` (both directions) on the root, as `report_status` does, while the test thread loops `clamp`, `notify_bandwidth_consumed` on the leaf and `allocate` on the root for 2 s; no panic in either thread, `clamp <= n` |
| `SessionTest_phase4_ltep_handshake_v_is_static_text` (F-U5-2) | `crates/libtransmission/src/tests/peer_msgs_test.rs` (Rust-only section) | the real seam: a `tr_peerMsgsImpl` is created (on the session thread via `run_in_session_thread`) over an incoming `tr_peerIo` whose socket is one end of a `socketpair` and which has `set_supports_ltep(true)`; the constructor sends the extended handshake and allocates afterwards (bitfield, buffers). The test reads the first length-prefixed message off the other end, finds `1:v<n>:` in the bencoded dict and asserts the value equals `TR_NAME " " USERAGENT_PREFIX` (`Transmission 4.1.4`). 25 iterations, each with a fresh peer, so a freed temporary has every chance of being reused |

`tools/difftest/tests/lib_regress.rs` header comments updated (no longer "ignored").

## 3. Pre-fix failure evidence

Checked in a scratch copy of the repo (`git show 7a83ee1~1:<file>` copied over the current file, the new tests kept), so no other worker's file was touched.

- F-U5-1: with `bandwidth.rs` from `7a83ee1~1` (RefCell `band_`): `Phase4Regress_bandwidth_cross_thread_raw_speed_read_does_not_panic` FAILED within 10 ms, with `bandwidth.rs:1011:23: RefCell already mutably borrowed` (test thread, in `clamp`) and `bandwidth.rs:237:48: RefCell already borrowed` (reader thread, in `get_raw_speed`). Log: `ci-logs/u9c-prefix-bandwidth.log`. With the current code: passes (2 s).
- F-U5-2: with `peer_msgs.rs` from `7a83ee1~1` (temporary `Vec` as the view): `SessionTest_phase4_ltep_handshake_v_is_static_text` FAILED 25 of 25 iterations; `v` was 18 bytes of garbage (`[3, 128, 249, 255, 15, 0, 0, 0, 60, 29, ...]`, the first bytes vary, the rest is stale heap). Log: `ci-logs/u9c-prefix-ltep.log`. With the current code: passes (all 25 equal `Transmission 4.1.4`).
- A1/A2: the two un-ignored tests were ignored because they failed on the pre-fix code (U9a); they pass now (see below).

## 4. Check results

Environment note: other workers' uncommitted untracked directories `tools/realtorrent/` and `tools/soak/` (no `Cargo.toml`) match the workspace member glob `tools/*`, so every cargo command in the shared tree fails with "failed to read tools/realtorrent/Cargo.toml". I did not edit the root `Cargo.toml` (not my file; U9a added `tools/swarm` to the `exclude` list for the same reason). All cargo checks therefore ran on a synced scratch copy of the repo without those two directories (`target` seeded from a copy of `target/linux-u9a`, so nothing in the repo's `target/` was touched). The coordinator should add `tools/realtorrent` and `tools/soak` to `exclude` (or give them a `Cargo.toml`) when those units commit.

### Results (all on the final tree)

| Check | Result |
| --- | --- |
| `cargo fmt --all --check` | clean (two files I touched, `shim/mod.rs` and `shim/slice.rs`, needed `cargo fmt`; the translated and test files are `rustfmt::skip`) |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean, difftest included |
| `cargo test --workspace --no-fail-fast` (after `cargo build --workspace --all-targets`, which builds the `subprocess-test` helper binary the Subprocess tests need) | **752 passed, 0 failed, 14 ignored** (libtransmission lib 692 / 0 / 14, `lib_regress` 5 / 0 / 0, the rest as before). The earlier figure 741/0/14 was with `--exclude difftest` and before this unit; the same selection now gives 747 (new libtransmission tests: clients, utils x2, bandwidth, ltep, shim `equal_range`: +6 over 686, plus the `fmt` test extended) and `lib_regress` adds 5 (2 un-ignored). |
| line-check as `scripts/ci-inner.sh` step e | 163 translated files, all OK, exit 0, self-tests pass (the test files with a Rust-only tail still check clean) |
| `scripts/count-unsafe.sh` | no MISSING; totals unsafe=4273, SAFETY=4257 (+10 unsafe and +10 SAFETY, in `peer_msgs_test.rs` and `phase4_regress.rs`) |
| `python3 tools/devcheck/devcheck.py` | 1432 DEV rows (+`clients.015`), findings 0 |

### difftest-lib rerun (`scripts/difftest-lib.sh`, seed 20261115, run from the scratch copy with its own `target/linux-u9a`; the script runs all modes and hard-codes `rs=/w/target/linux-u9a`, it has no mode or target-dir switch) 

Log: `ci-logs/difftest-lib-p4-u9c.log` (the U9a log `ci-logs/difftest-lib-p4.log` is untouched).

| Mode | Before (U9a) | After (U9c) |
| --- | --- | --- |
| `pct` | 6485 / 6488 (3 differ, class A fmt-nan) | **6488 / 6488** |
| `clients` | 1808 / 1819 (11 differ, class A equal_range) | **1819 / 1819** |
| all other driver modes | all agree | all agree (ratio 2990, values 3908, addr 556, num 6829, range 401, utf8 5277, dh 137, observable 888, mime 908, transports 302, fpm 627, dht 82) |
| Rust debug vs release | 0 differ | 0 differ |
| whole programs | show 442, create 20, edit 21 agree | same |
| `transmission-remote` | 580 runs, the fmt-nan runs (6) and `list-tie-order` (3) differ | 577 of 580 agree; only `list-tie-order` (A-low, U9a A3, not part of this unit) differs |
| unclassified driver differences | 1 before the `tr_truncd` change (pct case 56), see section 1 | **0** |

Intermediate state worth knowing: after only the `fmt_locale_float` change, `pct` was 6487 / 6488 (case 56, `tr_truncd(-NaN)` bit pattern), which led to the `fmt_fixed` change above.

## 5. Left for the coordinator

- A3-low (`print_torrent_list` tie order of `std::sort`) is unchanged and still the only difference left in the lib difftest.
- Add `tools/realtorrent` and `tools/soak` to the root `Cargo.toml` `exclude` (or give them manifests); until then every cargo command in the shared tree fails.
- Other double-formatting sites (see section 1) are candidates for the same `fmt_fixed` treatment if a later unit wants them.
- Commit contents: see `git log` (one commit for code, tests, DEV/UB rows and this doc; the three `ci-logs/u9c-*` files are the evidence logs).
