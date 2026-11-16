# tools/difftest/src/bin/difftest-peer.rs
lines: 507 | unsafe: 6

## BUG?
- tools/difftest/src/bin/difftest-peer.rs:155-157 — when `with_f` is false, `fptr` is null but `fbytes.len()` is still passed to `tr_pex::from_compact_ipv4/ipv6`, so the callee gets a non-zero length with a null pointer unless it ignores the length.
- tools/difftest/src/bin/difftest-peer.rs:172-177 — the `PORT` record calls `tr_port::from_compact(compact.as_ptr())`, reading the first two address bytes rather than the port that follows the address; the test likely never exercises the port location (verify against cpp/driver_peer.cc, not read).
- tools/difftest/src/bin/difftest-peer.rs:464-469 — the `dup(1)` result is unchecked before `File::from_raw_fd`, same defect as difftest-lib.rs:414-419.
- tools/difftest/src/bin/difftest-peer.rs:483 — `std::fs::read(path).unwrap_or_default()` turns an unreadable input file into empty input, which then yields a plausible-looking record instead of an error.
- tools/difftest/src/bin/difftest-peer.rs:500-502 — `write_all`/`writeln!`/`flush` results are discarded with `let _`, so output errors are invisible.
- tools/difftest/src/bin/difftest-peer.rs:481 — the `== {name}` header uses only the file basename, so two inputs with the same basename in different directories are indistinguishable in the record stream.

## UNSAFE
- tools/difftest/src/bin/difftest-peer.rs:90,92 — removable-with-refactor (have `to_compact__2` take `&mut [u8]` and return the written length, removing the pointer and `offset_from` bookkeeping) — both are raw-pointer calls into the library's socket-address API.
- tools/difftest/src/bin/difftest-peer.rs:163,169,175 — removable-with-refactor (have `from_compact_ipv6`, `from_compact_ipv4` and `tr_port::from_compact` return consumed length instead of a pointer, so `offset_from` is not needed) — identical pointer-difference pattern in three places.
- tools/difftest/src/bin/difftest-peer.rs:464 — FFI-required — `libc::dup`/`dup2` and `File::from_raw_fd` on the standard fds at start-up.

## RUSTIFY
- tools/difftest/src/bin/difftest-peer.rs:201-209 — `Reader::bytes` is a manual `while` loop pushing one byte at a time; a bounded slice copy (`self.d[self.pos..min(self.pos + n, self.d.len())]`) with the position advanced is idiomatic.
- tools/difftest/src/bin/difftest-peer.rs:325-330 — `do_clientid` copies the id with an index-tested loop; `id[..d.len().min(20)].copy_from_slice(&d[..d.len().min(20)])` is the direct form (the lib binary already does this for `do_clients`).
- tools/difftest/src/bin/difftest-peer.rs:286,293,306,155-157,365-368 — raw pointer plus length pairs passed to methods (`set_raw`, `set_from_bools`, `encrypt`, `decrypt`, `from_compact_*`) with no unsafe marker at the call sites; the slice-taking form would make the length invariant the type system's job.
- tools/difftest/src/bin/difftest-peer.rs:332-338,363-368 — C-style out-buffers (`buf.as_mut_ptr()` plus `buf.len()`, `enc.as_mut_ptr()`) in `do_clientid` and `do_mse`; slice-taking signatures would remove the casts.
- tools/difftest/src/bin/difftest-peer.rs:446 — `static PANIC_MSG: Mutex<String>` global used to carry the panic message out of the hook (same as difftest-lib.rs:389).

## DRY / YAGNI / KISS
- tools/difftest/src/bin/difftest-peer.rs:24-36 — `esc` duplicates tools/difftest/src/bin/difftest-lib.rs:31-43 (`write!` here, `format!` there).
- tools/difftest/src/bin/difftest-peer.rs:50-52 — `hex` duplicates difftest-lib.rs:45-50 minus the `"-"` empty sentinel.
- tools/difftest/src/bin/difftest-peer.rs:446-453 and 464-469 — panic hook and fd split duplicated from difftest-lib.rs:389-396 and 414-419.
- tools/difftest/src/bin/difftest-peer.rs:354-358 — DH setup sequence repeats tools/difftest/src/bin/difftest-lib.rs:265-278.
- tools/difftest/src/bin/difftest-peer.rs:325-330 — id-copy loop duplicates the copy in tools/difftest/src/bin/difftest-lib.rs:155-157.
- tools/difftest/src/bin/difftest-peer.rs:212-243 and 127-178 — `do_compact` and `do_clientid` each build a `STATUS OK` header by hand; a shared helper would be marginal, so this is noted only.

## COMPLEXITY
- tools/difftest/src/bin/difftest-peer.rs:245 `do_bitfield` — roughly 18 branches: a `while` loop, a 9-arm `match` on `op`, an inner `if`/`else if`/`else` for `sub`, and an `if`/`else if`/`else` chain for `op` 8/9/10; nesting depth 3.

## REWRITE?
no — the file is a linear differential-test driver; the issues are local (slice APIs, duplicated scaffolding), and `do_bitfield` is large but flat.
