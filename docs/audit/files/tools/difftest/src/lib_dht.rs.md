# tools/difftest/src/lib_dht.rs
lines: 205 | unsafe: 5

## BUG?
- tools/difftest/src/lib_dht.rs:96-98 — set_interval ignores its argument and forces 5 ms, while interval() still reports the inner timer, so the mock's getter and setter disagree.
- tools/difftest/src/lib_dht.rs:113 — `Some(Box::new(MockTimer(self.0.create())))` wraps a failed inner create (None) in Some, so the later unwraps at L88-106 panic instead of reporting the failure.
- tools/difftest/src/lib_dht.rs:168-171 — event_base_new() is not null-checked before the pointer reaches EvTimerMaker::new (L128) and event_base_loop (L178).
- tools/difftest/src/lib_dht.rs:174-180 — the DHT is observed for a fixed wall-clock budget (60 + 12 * lines ms), so which nodes get pinged depends on timing and can flake under load.
- tools/difftest/src/lib_dht.rs:124 — `pub fn new` is safe but accepts a raw event_base pointer, so an unchecked pointer flows into safe code.

## UNSAFE
- tools/difftest/src/lib_dht.rs:39-45 — FFI-required — writes through the C-style out-pointers that the DHT API trait mirrors; null-checked at L41.
- tools/difftest/src/lib_dht.rs:62 — FFI-required — from_sockaddr on a pointer cast from tr_dht_sys::sockaddr to libc::sockaddr; relies on layout compatibility.
- tools/difftest/src/lib_dht.rs:168,178,183 — FFI-required — libevent event_base_new, event_base_loop and event_base_free.

## RUSTIFY
- tools/difftest/src/lib_dht.rs:21-47 — out-parameters (`*mut i32` and the sockaddr out-pointers) in the port's own tr_dht__API trait; returning a tuple or struct would remove the raw writes, since this mock is the only writer.

## DRY / YAGNI / KISS
- tools/difftest/src/lib_dht.rs:193-205 — esc duplicates tools/difftest/src/main.rs:14-26 and tools/difftest/src/bin/difftest-lib.rs:31 (difftest-peer.rs:24 is a third pub copy); keep one shared copy.
- tools/difftest/src/lib_dht.rs:201 — format! allocates per escaped byte, while main.rs:22 writes into the same buffer with write!; use write! here too.
- tools/difftest/src/lib_dht.rs:187-190 — `ret += &format!(..)` loop followed by `ret + "]"` can be one collect; keep the trailing comma that lib_regress.rs:14-21 parses.
- tools/difftest/src/lib_dht.rs:85-106 — MockTimer's Option wrapper and seven unwraps exist only for the None case created at L113; a non-optional inner timer removes both.

## COMPLEXITY
- none — run() at L161 has about 4 branch points.

## REWRITE?
no — this is a small mock harness; fixing the Option-wrapped timer and the null check is enough.
