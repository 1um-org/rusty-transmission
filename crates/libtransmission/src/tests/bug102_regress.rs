// The session's drop sequence (cell A106; not translated from upstream; no line format, no ledger row). Design:
// docs/audit/batches/A106/BUG-100-101-102-drop-design.md, review BUG-100-101-102-drop-review.md.
// - BUG-101: the constructor returns the raw pointer its timers hold (no Box round trip after the timers started).
use crate::session::*;
use crate::transmission::*;
use crate::variant::*;
use std::any::TypeId;

// BUG-101 (DEV session.619): `tr_session::new` and `new_with_rpc_func` hand tr_sessionInit the raw pointer that the
// constructor created and gave to its timers, not a `Box` rebuilt from it after the timers were started (a second
// pointer lineage for the session's life). The unsound part is a Stacked Borrows retag that no run-time check sees;
// this test pins the shape of the fix (the return type). The SB evidence is the model case pair ctor_roundtrip /
// ctor_raw (docs/audit/batches/A106/BUG-100-miri-model.rs).
fn returns<R: 'static, A, B>(_: fn(A, B) -> R) -> TypeId {
    TypeId::of::<R>()
}
fn returns4<R: 'static, A, B, C, D>(_: fn(A, B, C, D) -> R) -> TypeId {
    TypeId::of::<R>()
}

#[test]
fn bug101_constructor_returns_the_raw_session_pointer() {
    let raw = TypeId::of::<*mut tr_session>();
    assert!(
        returns::<_, &[u8], &tr_variant>(tr_session::new) == raw,
        "tr_session::new does not return the constructor's raw pointer"
    );
    assert!(
        returns4::<_, &[u8], &tr_variant, tr_rpc_func, *mut std::ffi::c_void>(tr_session::new_with_rpc_func) == raw,
        "tr_session::new_with_rpc_func does not return the constructor's raw pointer"
    );
}
