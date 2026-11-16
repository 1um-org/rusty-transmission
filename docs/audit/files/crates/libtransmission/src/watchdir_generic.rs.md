# crates/libtransmission/src/watchdir_generic.rs
lines: 136 | unsafe: 5

## BUG?
- crates/libtransmission/src/watchdir_generic.rs:66,73 — `rescan_timer_.as_mut().unwrap()` panics if `timer_maker.create()` returned `None` (same pattern as watchdir_base.rs:80).
- crates/libtransmission/src/watchdir_generic.rs:68 — the rescan callback calls `base.scan()` through a raw pointer while `rescan_timer_`, the timer invoking it, is a field of the same object; aliasing hazard.

## UNSAFE
- crates/libtransmission/src/watchdir_generic.rs:65,68,73,76,79 — removable-with-refactor (hold the object in `Rc<RefCell<Self>>` and give each timer a `Weak` in its closure, dropping `into_raw`/`from_raw`) — the raw pointer exists only so the rescan timer callback and the construction-time scan can reach the object.

## RUSTIFY
- crates/libtransmission/src/watchdir_generic.rs:91 — `rescan_timer_: Option<Box<dyn Timer>>` forces the unwraps at lines 66 and 73; a checked constructor path would remove them.
- crates/libtransmission/src/watchdir_generic.rs:59-62 — manual `Box::into_raw(Box::new(...))` construction is C++-style raw ownership; a Rc/Weak design avoids it.

## DRY / YAGNI / KISS
- crates/libtransmission/src/watchdir_generic.rs:108-118 — `create_generic` wraps an always-`Some` value in `Option` and uses an explicit `return`; the `Option` is only needed if the trait signature requires it.
- crates/libtransmission/src/watchdir_generic.rs:89-92 — `#[repr(C)]` on `GenericWatchdir` has no FFI use in this file (YAGNI).
- crates/libtransmission/src/watchdir_generic.rs:90 — `base: Box<BaseWatchdir>` inside an already-boxed `GenericWatchdir` is a second heap allocation; it is needed for the base timer's stable address (D-046), so it is indirection with a stated reason rather than a bug.

## COMPLEXITY
- none

## REWRITE?
no — the file is short and its only real issue (raw self-pointer for timer callbacks) is the same local refactor as watchdir_base.rs.
