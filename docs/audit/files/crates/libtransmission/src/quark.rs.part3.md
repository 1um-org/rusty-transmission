# crates/libtransmission/src/quark.rs [lines 2243-3082]
lines: 840 | unsafe: 3

## BUG?
- crates/libtransmission/src/quark.rs:3045,3054,3068 — tr_quark_new is check-then-act across three separate lock acquisitions (lookup, len read, push), so two threads interning different new strings can receive the same index and the stored string lands at a different index than the returned quark.
- crates/libtransmission/src/quark.rs:3045,3068 — two threads interning the same new string both miss the lookup and both push, leaving duplicate entries and breaking the one-quark-per-string invariant.
- crates/libtransmission/src/quark.rs:3067 — cstr_to_sv (shim/strings.rs:106, CStr::from_ptr) stores the view up to the first NUL, so a key containing 0x00 is stored as a prefix and later lookups of the full key miss and re-intern; this mirrors upstream's strlen-based `emplace_back(perma)` but is still a logic flaw.
- crates/libtransmission/src/quark.rs:3079 — out-of-range quark indexes the runtime Vec unchecked and panics, where upstream is UB (tagged UB-quark-001); the upstream-bug tag is carried over without the UB being resolved.
- crates/libtransmission/src/quark.rs:2988 — the comment says the runtime table is "unsynchronised, same discipline as upstream", but the table is now a Mutex, so the comment contradicts the code.

## UNSAFE
- crates/libtransmission/src/quark.rs:3064 — removable-trivially — the store of 0 at `perma.add(len)` is redundant because `vec![0u8; len + 1]` is already zeroed.
- crates/libtransmission/src/quark.rs:3061 — removable-with-refactor (build the buffer with `Vec::extend_from_slice` plus `push(0)` and `Box::leak` it) — no FFI need; this is a plain slice copy.
- crates/libtransmission/src/quark.rs:3067 — removable-with-refactor (return the leaked `&'static [u8]` of known length directly instead of round-tripping through a raw pointer and `cstr_to_sv`) — no FFI need; the length is already known.

## RUSTIFY
- crates/libtransmission/src/quark.rs:3057-3058 — manual raw-pointer leak via `Box::into_raw(...) as *mut u8`; `Box::leak` returns `&'static mut [u8]` directly and removes the raw pointer.
- crates/libtransmission/src/quark.rs:3067-3068 — slice to raw pointer to CStr to slice round-trip; build the slice once and keep it.
- crates/libtransmission/src/quark.rs:2989-2993 — global `static` Mutex-wrapped Vec as process-wide interner state, the C++ `new std::vector` singleton ported as a global; passing an interner handle would remove the global.
- crates/libtransmission/src/quark.rs:3013,3029 — `isize` casts to compute and convert the quark index; `tr_quark` is `usize` (line 25), so the signed round-trip is unnecessary.
- crates/libtransmission/src/quark.rs:2978,3035,3070,3079 — explicit `return` at the tail of the function; use the tail expression.

## DRY / YAGNI / KISS
- crates/libtransmission/src/quark.rs:3002-3005 — `Sbegin` is always 0 and only added as `+ Sbegin`; use `0..MyStatic.len()` directly.
- crates/libtransmission/src/quark.rs:3019-3021,3026 — `rbegin` is always 0 and only used for `[rbegin..rend]` and `wrapping_add(rbegin)`; dead offset.
- crates/libtransmission/src/quark.rs:3022,3026 — the runtime lock is taken twice in `tr_quark_lookup`; one guard held for the length read and the search would remove the second lock and the `map_or(rend, ...)` sentinel.
- crates/libtransmission/src/quark.rs:3064 — redundant NUL write (see UNSAFE); also zeroing via `vec![0u8; ...]` is paid on bytes that are immediately overwritten.
- crates/libtransmission/src/quark.rs:2968,2974,3054,3058 — `wrapping_add`/`wrapping_sub` on lengths and indices where overflow cannot occur, adding noise without effect.

## COMPLEXITY
- none

## REWRITE?
no — the interner is small and the defects are local: make `tr_quark_new` one critical section under the existing lock, and replace the raw-pointer leak with `Box::leak`. The 700-line static table is data, not logic, and stays as is.
