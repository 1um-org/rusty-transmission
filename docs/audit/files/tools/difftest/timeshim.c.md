# tools/difftest/timeshim.c
lines: 44 | unsafe: 2

## BUG?
- tools/difftest/timeshim.c:35-37 — the `dlsym(RTLD_NEXT, "clock_gettime")` result is not checked for NULL before `real(clk, ts)` is called at 37; a failed lookup crashes the process.
- tools/difftest/timeshim.c:38 — only `CLOCK_REALTIME` is frozen; `CLOCK_REALTIME_COARSE`, `timespec_get`, and time64 variants are not covered, so wall-clock output can still differ between runs.
- tools/difftest/timeshim.c:37-41 — `ts` is overwritten with FIXED even when `real()` failed (`r != 0`), so an error is masked as a valid time.
- tools/difftest/timeshim.c:32-36 — the lazily initialized `static real` pointer is written without synchronization; the race is benign but two threads can both call `dlsym` (low).

## UNSAFE
- tools/difftest/timeshim.c:10,19,30 — FFI-required — exported overrides of `time`, `gettimeofday`, `clock_gettime`; the signatures are fixed by the glibc ABI.
- tools/difftest/timeshim.c:35 — FFI-required — `void*` from `dlsym` cast to a function pointer type (C-level conditionally supported cast needed for `dlsym`).

## RUSTIFY
- tools/difftest/timeshim.c:32-36 — file-scope mutable static function pointer with lazy init; `OnceLock` would replace it if the shim is rewritten as a Rust cdylib.
- tools/difftest/timeshim.c:8 — `#define FIXED` used as a magic constant; a `const` would replace it.

## DRY / YAGNI / KISS
- tools/difftest/timeshim.c:14,16,24-25,40-41 — the same frozen-time assignment is repeated in four places; one helper or constant would hold it.

## COMPLEXITY
- none (`clock_gettime` at 30-44 has two branches, the rest is straight-line).

## REWRITE?
no — an LD_PRELOAD interposer must export the libc ABI; keep it in C (or a cdylib if the tooling is rewritten), fixing the NULL check and the CLOCK_REALTIME_COARSE gap.
