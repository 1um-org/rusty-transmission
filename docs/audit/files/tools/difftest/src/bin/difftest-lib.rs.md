# tools/difftest/src/bin/difftest-lib.rs
lines: 454 | unsafe: 1

## BUG?
- tools/difftest/src/bin/difftest-lib.rs:160 — `do_clients` passes the case-file `buflen` to `tr_clientForId` while `buf` is a fixed 128-byte array (line 159), so a case line with buflen > 128 writes out of bounds through a safe function.
- tools/difftest/src/bin/difftest-lib.rs:414-419 — the `libc::dup(1)` result is not checked, so `-1` goes into `File::from_raw_fd`, violating its safety contract; `dup2(2, 1)` is also unchecked.
- tools/difftest/src/bin/difftest-lib.rs:423 — `read_to_string(...).unwrap_or_default()` turns a missing or unreadable case file into zero records with exit status 0, hiding the error.
- tools/difftest/src/bin/difftest-lib.rs:56-64 — `unhex` never validates input: non-hex bytes are mapped arithmetically (`c - b'0'` underflows for bytes below `'0'`, panicking in debug builds) and an odd-length string silently drops its last nibble.
- tools/difftest/src/bin/difftest-lib.rs:451-452 — `writeln!`/`flush` results are discarded with `let _`, so a broken stdout pipe produces a silently truncated record stream.

## UNSAFE
- tools/difftest/src/bin/difftest-lib.rs:414 — FFI-required — `libc::dup`/`dup2` and `File::from_raw_fd` on the process's standard fds at start-up; a safe `OwnedFd::try_clone` could replace only the `dup` half, `dup2` still needs libc.

## RUSTIFY
- tools/difftest/src/bin/difftest-lib.rs:56-62 — hand-rolled ASCII hex decoder; `u8::from_str_radix` on each 2-char chunk (or `char::to_digit(16)`) would validate input and remove the arithmetic.
- tools/difftest/src/bin/difftest-lib.rs:159-162 — C-style out-parameter (`*mut c_char` plus explicit length) to `tr_clientForId`; the buffer length should come from `buf.len()` as the peer binary already does.
- tools/difftest/src/bin/difftest-lib.rs:111-116 — manual index loop with a trailing-comma flag; `(0..5).map(|i| dbits(v.count(unit_of(i)))).collect::<Vec<_>>().join(",")` expresses it directly.
- tools/difftest/src/bin/difftest-lib.rs:202-206 — `tr_num_parse` out-param `Option<&mut &[u8]>` used to recover consumed length; the callee's C-style signature is the source, so this only goes away with a library refactor.
- tools/difftest/src/bin/difftest-lib.rs:389 — `static PANIC_MSG: Mutex<String>` global used to pass the panic message out of the hook; acceptable for a harness but a global static.

## DRY / YAGNI / KISS
- tools/difftest/src/bin/difftest-lib.rs:31-43 — `esc` is duplicated almost verbatim in tools/difftest/src/bin/difftest-peer.rs:24-36 (this one uses `format!`, the peer one `write!`).
- tools/difftest/src/bin/difftest-lib.rs:45-50 — `hex` duplicates tools/difftest/src/bin/difftest-peer.rs:50-52, differing only by the `"-"` empty sentinel.
- tools/difftest/src/bin/difftest-lib.rs:389-396 and 414-419 — panic-hook/`PANIC_MSG` and the fd-1 split scaffolding in `main` are duplicated in tools/difftest/src/bin/difftest-peer.rs:446-453 and 464-469.
- tools/difftest/src/bin/difftest-lib.rs:124-129 and 141-146 — the three-way `mem/sto/spd` format block is written out twice, once in `values_all` and once in the `"u"` arm of `do_values`.
- tools/difftest/src/bin/difftest-lib.rs:307-308 — `let ret = ...; ret` let-and-return; can be the tail expression.
- tools/difftest/src/bin/difftest-lib.rs:265-278 — DH setup (`new`, `publicKey`, `setPeerPublicKey`, `secret`) repeats the sequence in tools/difftest/src/bin/difftest-peer.rs:354-358.

## COMPLEXITY
- none

## REWRITE?
no — this is a flat dispatch harness with one function per mode; the issues above are local fixes, not structural.
