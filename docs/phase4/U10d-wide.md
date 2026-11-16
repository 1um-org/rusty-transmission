# Phase 4 U10d: fix F-U10c-1 (`shim::wide::powm` 20x slower than upstream)

Tool input for the coordinator. Fixes `docs/phase4/U10c-cpu.md` F-U10c-1. DEV `shim.wide.001`.

## 1. Algorithm

`crates/libtransmission/src/shim/wide.rs`. The `UintWide<BITS>` type, its API and `powm`'s signature are unchanged (still Vec-backed, DEV peer_mse.005/.006 still hold); only the helpers behind `powm` changed.

* `rem_in_place(u, m, v)` (wide.rs:230) replaces the bit-serial `rem`: Knuth Algorithm D (TAOCP 4.3.1), as `eval_divide_knuth` of upstream `third-party/wide-integer` (`uintwide_t.h:4864`), on `u64` limbs with `u128` intermediates. D1 normalisation shift (`leading_zeros` of the divisor's top limb), D3 quotient-digit estimate from the top two limbs of the running dividend (`num / v[n-1]`) corrected with the third limb (at most two decrements, `rhat` overflow check), D4 multiply-subtract with signed borrow, D5/D6 add-back when the estimate was one too large, D8 un-normalise. The quotient digits are not stored (only the remainder is needed). A single-limb divisor uses plain short division.
* `mul_into(a, b, out)` (wide.rs:209) writes the schoolbook product into a caller buffer (was a fresh `Vec` plus `trim`).
* `powm` (wide.rs:315): four buffers allocated once per call (`x`, `y` of `n` limbs where `n` is the trimmed modulus length, the `2n+1`-limb product, the `n`-limb normalised divisor), then no allocation in the 160 square/multiply steps. The base is first reduced modulo `m` (one Knuth division; or copied when it has fewer limbs than `m`), which does not change `(b^p) mod m`. `p == 0` and zero-modulus behaviour are unchanged. Old per-step: two `Vec` allocations in `mul`, one clone plus one `Vec` in `rem`, 240 times per exponentiation. Fixed-size arrays are not possible for the const-generic widths on stable (array length from `BITS` is not allowed), so the one-time `Vec`s remain; they are 4 allocations per `powm`, not a measurable part of the cost.
* Removed: `ge`, `sub_assign`, the bit-serial `rem`. `trim` is kept.
* `// [deviation: shim.wide.001]` sits above `rem_in_place`; row appended to `DEVIATIONS.md` (replaced-library, locator `uintwide_t.h:4864`). `tools/devcheck/devcheck.py`: `shim.wide` added to the allowed id prefixes (as `shim.conc`, `shim.random`).
* No `peer_mse.rs` change, no `// <original line>` comment touched.

## 2. Timings (release, aarch64 Docker VM, `tools/u10d`, n = 200 per call kind; second run n = 500)

`DH::publicKey` / `DH::setPeerPublicKey`, each one `powm::<768, 160>`:

| | publicKey | setPeerPublicKey |
|---|---|---|
| before (HEAD wide.rs), run 1 / run 2 | 4.114 / 4.100 ms | 4.403 / 4.404 ms |
| after, run 1 / run 2 / n=500 | 0.1647 / 0.1642 / 0.1664 ms | 0.1707 / 0.1694 / 0.1708 ms |

About 25x faster, and 0.17 ms against upstream's measured 0.21 ms (U10c section 3, g++ -O2): at or below upstream. Per handshake: 8.5 ms to 0.34 ms. (The p2a soak-state CPU window was not rerun here; expected rs1 about 0.64 to about 0.1 s/min per U10c.)

Repeat: `scripts/dev.sh env CARGO_TARGET_DIR=/w/target/linux-u10d cargo build --release --manifest-path tools/u10d/Cargo.toml` then `target/linux-u10d/release/u10d-wide bench 200` (dev container).

## 3. Correctness evidence (bit-identical)

* `tools/u10d` `emit` prints random `powm` tuples (widths 768/160, 768/768, 256/64, 128/128, 64/64, 192/16; modulus 1 to 12 limbs; limbs biased to 0, 1, 2^63, 2^63 +- 1, 2^64-1) and `tools/u10d/check.py` verifies each against Python `pow`. Seeds 7, 11, 12, 13, 99 at 3000 rounds: 5 x 18000 cases, 0 mismatches. A temporary counter showed the add-back path (D6) hit 64 times in the 18000 seed-7 cases, all correct (counter removed).
* Old and new binaries emit byte-identical output for the same seed (150 rounds, 900 cases).
* Existing known-answer tests `dh_known_answers`, `powm_small_cases` (incl. the 70-bit odd width) pass.

## 4. Check results (`CARGO_TARGET_DIR=/w/target/linux-u10d`)

| check | result |
|---|---|
| `cargo test --workspace` (after `cargo build --workspace --all-targets`) | 752 passed, 0 failed, 14 ignored (as before) |
| `cargo fmt --all --check`, `tools/u10d` fmt | clean |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| line-check on all translated files | all OK |
| `scripts/count-unsafe.sh` | no MISSING (no `unsafe` added) |
| `python3 tools/devcheck/devcheck.py .` | 1433 rows, findings 0 |
| handshake tests (7), wide tests (4) | pass |

## 5. What the regression test should cover

1. Speed bound, release only (`#[cfg(not(debug_assertions))]` or an `#[ignore]` test run in release): 200 `DH::publicKey` plus 200 `setPeerPublicKey` calls well under 1 s (now about 70 ms; the old code took 1.7 s). Debug builds are slower, do not time them.
2. Differential against an independent reference, with the known answers embedded (computed by Python `pow`, not by the shim): the DH prime with several exponents (done: `dh_known_answers`), plus structured limb patterns for the Knuth corner cases: modulus top limb with only the top bit set (shift 0), top limb 1 (shift 63), modulus `2^k - 1`, `2^k + 1`, `2^(64n-1) + 1`, all-ones limbs, base larger than the modulus, base smaller than the modulus limb count, modulus of 1 limb (short-division branch) and 2 limbs (`v[n-2]` is the lowest limb), exponent 1, exponent with a single high bit, exponent wider than the base (E = 768 over B = 256), modulus 1.
3. The add-back step: tuples that trigger it (e.g. seed 7 of `u10d-wide emit`, 64 hits in 18000 cases) so the rare branch stays covered; in a unit test, call `rem_in_place` directly on dividends/divisors chosen to force `t < 0` (for example divisor limbs `[0xFFFF_FFFF_FFFF_FFFF, 0x8000_0000_0000_0000]` with dividends whose top three limbs make `qhat` overestimate, as in Hacker's Delight `divmnu` test vectors) and compare with a `u128` or Python reference.
4. Round trip of the MSE exchange: two `DH` instances agree on `secret()` for many random private keys (existing handshake tests cover a few).
