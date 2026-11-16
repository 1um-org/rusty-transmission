# Phase 4 U10e: regression tests and verification for U10d (F-U10c-1)

Tool input for the coordinator. Tests for the U10d fix in `shim::wide` (`docs/phase4/U10d-wide.md`). No change to `crates/libtransmission/src/shim/wide.rs` or any other translated code. Commit on branch `port`, not pushed. Build dir `target/linux-u10e` (`CARGO_TARGET_DIR=/w/target/linux-u10e`); `target/linux/release` was not touched.

## 1. Tests added

File: `crates/libtransmission/src/tests/phase4_regress.rs` (the existing Phase 4 regression file: not translated from upstream, no line format, no ledger row). New module `wide_regress`, marked "Phase 4 regression, F-U10c-1" in its header comment. Added 376 lines, existing tests unchanged.

| test | what | cases |
|---|---|---|
| `wide_divmod_property_fixed_seed` | fixed-seed xorshift64* pairs at widths 160 and 768; limbs biased to 0, 1, 2, 2^63 +- 1, 2^63, 2^64-1, 2^64-2; divisor 2..=W bits (top limb 1 and top limb max arise from the bit counts). Checks `r < m`, `a == q*m + r` (oracle), `powm(a,1,m) == a mod m`, `powm(a,2,m) == a^2 mod m` | 2000 per width, 4000 total |
| `wide_divmod_edge_pairs` | zero and one dividends, dividend equal to / one below / above the divisor, all-ones dividends, divisors 2, 2^64, 2^64-1, 2^64+1, single-limb primes, all-ones and all-ones-minus-one divisors | 16 per width, 32 total |
| `wide_powm_768_160_known_answers` | `powm::<768,160>` against Python `pow`: MSE prime with 160-bit exponents, base 0, base P-1 and P (exponents with a single high bit, all ones), base above P, all-ones base, exponent 0, 1, 2, modulus 2^768-1, 2^767+1 (top limb 2^63), 2^704+9 (top limb 1), 2^768-2^700-1 (top limb max), single limb 2^64-59 and 1000003, two limbs 2^127-1 and 2^65+3, powers of two 2^64 and 2^200, modulus 1 | 31 rows + exponent-0 check |
| `wide_powm_160_160_known_answers` | `powm::<160,160>`: 2^160-1 (top limb shift 32), 2^159+1, 2^128+1 (top limb 1), 10^9+7, 2^127-1, 2^160-47, exponents 1 and 2, base above modulus | 9 rows |
| `wide_powm_256_768_known_answers` | `powm::<256,768>`: exponent wider than the base (U10d section 5 item 2) | 4 rows |
| `wide_powm_addback_vectors` | operands that take the Knuth D6 add-back step: found with a Python mirror of `rem_in_place` that counts add-back events (6 vectors at 768 bits with 3-, 4- and 5-limb divisors, two each; 1 vector at 160 bits with a 3-limb divisor). Each checked with exponents 1 and 2 | 7 vectors |
| `wide_powm_768_160_release_speed_guard` | 200 `powm::<768,160>` calls must take under 0.5 s. `#[cfg(not(debug_assertions))]`: compiled and run only under `cargo test --release`, absent from debug builds (comment in the test says so). Inputs built before the timer starts | 200 calls |

Reference values: Python 3 `pow(b, e, m)` and `divmod`, pasted as hex. The Knuth D mirror was used only to find D6 inputs; expected values never come from it or from the shim.

Limit (stated in the file): `rem_in_place`, `mul_into` and the `UintWide` internals are private to `shim::wide`, and changing that file was not allowed. So the division checks go through the public `powm` (`powm(a,1,m)` is `a mod m`; `powm(a,2,m)` is `a^2 mod m`). The identity `a == q*m + r` and `r < m` are checked with a test-side oracle (bit-serial division and schoolbook mul/add on `Vec<u64>`), not with the shim's own mul/add. The add-back vectors are fixed inputs. The Python mirror counted at least one add-back event for each when they were chosen; the shim has no counter, so the coverage claim rests on that mirror.

## 2. Results

Run on the Docker dev image, aarch64 Linux, `CARGO_TARGET_DIR=/w/target/linux-u10e`.

| check | result |
|---|---|
| `cargo test -p libtransmission --lib -- wide_` (debug) | 6 passed, 0 failed (`1.66 s` run) |
| `cargo test --release -p libtransmission --lib -- wide_` | 7 passed, 0 failed (incl. `wide_powm_768_160_release_speed_guard`; all seven ran in 0.19 s) |
| `cargo test --workspace` (debug, after `cargo build --workspace --all-targets`) | 758 passed, 0 failed, 14 ignored (U10d: 752 passed; +6 new debug tests) |
| `cargo fmt -p libtransmission -- --check` | clean (exit 0) |
| `cargo clippy -p libtransmission --all-targets -- -D warnings` | clean (exit 0) |

Note on the workspace run: the first `cargo test --workspace` gave 4 failures in `Subprocess_SubprocessTest_SpawnAsync*` because the `subprocess-test` helper binary had not been built (it is a bin target, built by `cargo build --workspace --all-targets`, as U10d section 4 states). After that build the run is clean. Not a code issue.

## 3. Differential test (`scripts/difftest-lib.sh`, wide-integer `dh` mode)

The script hardcodes `rs=/w/target/linux-u9a`, so it was run from a copy with `rs=/w/target/linux-u10e`, container names `u10e-*`, output `ci-logs/difftest-lib-u10e.log` (copy deleted afterwards; `scripts/difftest-lib.sh` is unchanged). Default count 3000, seed 20261115, release and debug Rust drivers. The copy also set `work=target/difftest-lib` (the same work dir as U9a, because `compare_lib.py` normalises the hard-coded path `/w/target/difftest-lib/prog-*`; with another dir the whole-program outputs differ by one byte in the printed path). U9a work files under `target/difftest-lib/` were therefore regenerated (not committed).

| mode | cases | agree | differ |
|---|---|---|---|
| `dh` (wide-integer powm, public key and secret) | 137 | 137 | 0 |
| all 10 driver modes | 29 293 (pct 6488, ratio 2990, values 3908, clients 1819, addr 556, num 6829, range 401, utf8 5277, dh 137, observable 888) | all | 0 |
| `dh` release vs debug (Rust) | 137 | 137 | 0 |
| whole programs: transmission-show / -create / -edit | 442 / 20 / 21 | all | 0 |
| transmission-remote vs canned server | 580 | 577 | 3 (class A-low `list-tie-order`, known: std::sort mapping, same as U9a) |

Unclassified driver differences: 0. Log: `ci-logs/difftest-lib-u10e.log`. The 3 remote differences match the U9a run (`ci-logs/difftest-lib-p4-final.log`, same 577/580 and same class).

## 4. Swarm (`scripts/swarm.sh`, Rust daemon = `target/linux-u10e/release`)

`scripts/swarm.sh` hardcodes `RS_BIN=$root/target/linux/$PROFILE`, so it was run from a copy with `RS_BIN=$root/target/linux-u10e/$PROFILE`, `SWARM_OUT=target/swarm/out-u10e`, `PROJ=u10e`, `LOG_SUFFIX=-u10e` (copy deleted afterwards). Built from `transmission-daemon` 3 883 216 bytes (release, `cargo build --release -p daemon -p utils`). Network `u10e_swarm internal=true` in every log. Logs: `ci-logs/swarm-p4-<scenario>-u10e.log`.

| scenario | what | rounds | result | duration (s) |
|---|---|---|---|---|
| `u7-enc-mixed` | encryption 3x3 (required/preferred/allowed = tolerated), leecher dials, rs1>ref1 and ref2>rs2 | 18 | PASS 18/18 | 121 |
| `u7-enc-control` | same, reference pairs only | 18 | PASS 18/18 | 162 |
| `u7-enc-mixed-seeddial` | same, seeder dials | 18 | PASS 18/18 | 260 |
| `u7-enc-control-seeddial` | same, seeder dials, reference pairs | 18 | PASS 18/18 | 280 |
| `mixed` | U5 mixed scenario | 5 | PASS 5/5 | 87 |

Each scenario ran once. Result: 5 of 5 PASS, 77 of 77 rounds (the scenario's own checks, `RESULT ... PASS`). Cell-level outcomes were not re-compared with U7 section 3.2.

## 5. Open issues

None in U10e. No test failed. The swarm's `RS_BIN` and difftest `rs`/`work` are hardcoded in the scripts (both overridable only by editing the scripts); a `RS_BIN`/`CARGO_TARGET_DIR` variable in each script would avoid the copies (not changed here, as the task said not to touch shared tooling).
