# tools/difftest/src/main.rs
lines: 283 | unsafe: 1

## BUG?
- tools/difftest/src/main.rs:266 — `std::fs::read(path).unwrap_or_default()` turns an I/O error into empty input, so a missing file produces the same record as an empty file.
- tools/difftest/src/main.rs:255-257 — dup(1) and dup2(2, 1) return values are unchecked; a failed dup yields -1, which is passed to File::from_raw_fd at L257 and violates its safety contract.

## UNSAFE
- tools/difftest/src/main.rs:253-258 — FFI-required — libc dup/dup2 and File::from_raw_fd on a raw fd; redirecting fd 1 has no std equivalent (only the OwnedFd::try_clone half could move to std).

## RUSTIFY
- tools/difftest/src/main.rs:32-84 — integer-as-enum: `v.index()` is matched against magic 0..7 (L34-66) with `_` (L66) meaning map; match on the typed variant if tr_variant exposes one.
- tools/difftest/src/main.rs:53-63,74-81 — manual comma-separator loops; collect and join would replace them.
- tools/difftest/src/main.rs:237-244 — global static PANIC_MSG Mutex carries the panic message out of the hook; return it from the catch_unwind payload or a thread-local instead.

## DRY / YAGNI / KISS
- tools/difftest/src/main.rs:14-26 — esc duplicates tools/difftest/src/lib_dht.rs:193-205 and tools/difftest/src/bin/difftest-lib.rs:31; tools/difftest/src/main.rs:28-30 hex duplicates difftest-lib.rs:45 and difftest-peer.rs:50.
- tools/difftest/src/main.rs:110-113,176-182,189-195 — the `STATUS ERR / ERRCODE / ERRMSG` record is written three times; one helper would serve all three.
- TEST-ONLY: none.

## COMPLEXITY
- tools/difftest/src/main.rs:32 dump — about 11 branch points (8 match arms, two `if i > 0`, the loops) with nesting depth 3 (match, for, if).
- tools/difftest/src/main.rs:239 main — about 7 branch points, including the 5-arm mode match at L268-274 inside the catch_unwind closure.
- tools/difftest/src/main.rs:86 do_variant — about 6 branch points.

## REWRITE?
no — the record format is fixed by the C++ driver; fix the unchecked fds and the swallowed read error in place.
