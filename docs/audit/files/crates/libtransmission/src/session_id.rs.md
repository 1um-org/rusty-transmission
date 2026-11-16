# crates/libtransmission/src/session_id.rs
lines: 437 | unsafe: 6

## BUG?
- crates/libtransmission/src/session_id.rs:424 — `sv()` returns a `&[u8]` into a `Cell` array that a later `sv()` call overwrites on rotation (`Cell::set` at :408-415), so a slice held across another call observes changed bytes.
- crates/libtransmission/src/session_id.rs:434 — `c_str()` returns a pointer derived from the same slice, with the same hazard: a pointer held past the next rotation sees the new session id.
- crates/libtransmission/src/session_id.rs:403 — `self.get_current_time_.unwrap()` panics if constructed with `None`; upstream takes a non-null function pointer, so the `Option` only defers a crash to runtime.
- crates/libtransmission/src/session_id.rs:211 — `libc::fchmod` has no `cfg(unix)` guard here; upstream wraps it in `#ifndef _WIN32` (L206), so this compiles only if the whole module is unix-gated elsewhere.
- crates/libtransmission/src/session_id.rs:294 — `(*chr as i32) as usize % Pool.len()` with a 62-char pool and 256 byte values gives indices 0-7 five hits each and the rest four (256 mod 62 = 8), a 25% bias toward '0'-'7'; upstream L293 has the same bias.
- crates/libtransmission/src/session_id.rs:111-118 — fields are declared in a different order than the C++ members (upstream L94-105) under `#[repr(C)]` (deviation session_id.004); layout matters only if this struct is read across FFI.

## UNSAFE
- crates/libtransmission/src/session_id.rs:211 — removable-with-refactor (own the lockfile as `std::fs::File` and call `File::set_permissions`) — raw-fd `libc::fchmod` call.
- crates/libtransmission/src/session_id.rs:311,314 — removable-with-refactor (store the session id as owned bytes or `Box<str>` instead of NUL-terminated `Cell` arrays, so Drop reads no raw memory) — builds a slice from a raw pointer into a Cell.
- crates/libtransmission/src/session_id.rs:406,415,424 — removable-with-refactor (return owned values, e.g. `Rc<[u8]>`, from `sv()` instead of a view into a `Cell`) — raw-pointer slices into interior-mutable storage; also removes the aliasing hazard at :424.

## RUSTIFY
- crates/libtransmission/src/session_id.rs:41-42 — `TR_BAD_SYS_FILE` sentinel stored in a `Cell<tr_sys_file_t>`; `Option<File>` would replace the sentinel checks at :202, :259, :365 and :420.
- crates/libtransmission/src/session_id.rs:220,261,366 — manual `tr_sys_file_close` calls on a raw handle; an owned `File` closes on drop.
- crates/libtransmission/src/session_id.rs:197,205,341,357 — error out-params (`&mut error` plus `if (error)` checks) where `Result<_, tr_error>` would carry the error.
- crates/libtransmission/src/session_id.rs:175 — hand-built path string via `bformat!` into `tr_pathbuf`; `PathBuf::join` expresses the same thing.
- crates/libtransmission/src/session_id.rs:30 — `current_time_func_t = Option<fn() -> i64>` stored as a function pointer; a generic `F: Fn() -> i64` (or `Box<dyn Fn>`) would remove the `Option` and the `unwrap` at :403.
- crates/libtransmission/src/session_id.rs:298 — NUL-terminated `[u8; 49]` convention with `-1` to strip the NUL (:421-424); storing a `[u8; 48]` or a string with its length removes the C-string handling.

## DRY / YAGNI / KISS
- crates/libtransmission/src/session_id.rs:238-245 and :380-387 — the two "Couldn't ..." warning blocks are the same three-argument `fmt_runtime` call differing only in the message; one helper would serve both.
- crates/libtransmission/src/session_id.rs:309-314 and :404-415 — `destroy_lockfile(..., cstr_to_sv(...))` and `cstr_to_sv(... as_ptr() ...)` are repeated four times for current and previous values; a single rotate helper would hold them.
- crates/libtransmission/src/session_id.rs:322 `is_local` — TEST-ONLY: its only callers are in crates/libtransmission/src/tests/session_test.rs:474-531.
- crates/libtransmission/src/session_id.rs:432 `c_str` — no caller found anywhere in crates (production or tests); dead code, not test-only; candidate for the dead-code unit.

## COMPLEXITY
- crates/libtransmission/src/session_id.rs:322 `is_local` — about 5 branches (empty check, open-result check, ENOENT check, lock-result check, error check), nesting depth 4.
- crates/libtransmission/src/session_id.rs:181 `create_lockfile` — about 5 branches (empty check, open-result check, lock-result check and else, error check), nesting depth 3.

## REWRITE?
yes — the `Cell<NUL-terminated array>` plus raw-pointer `sv()`/`Drop` design is the source of the aliasing hazard and the unsafe sites; the lockfile logic itself is small and can be rewritten around `File` and `Result`.
