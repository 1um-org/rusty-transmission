# RW-31d-U record (UNS-07b rest; D-19048 Q8, D-10301 (C))

One commit on C97-U. `tr_rpc_response_func` is `Box<dyn FnMut(*mut tr_session, tr_variant) + Send>`; `Pending::session` is `SessionPtr`; `owned_done` takes `T: Send + 'static` and has no `AssertSend`; the batch closure captures `Arc<Mutex<..>>` and `AtomicUsize`.

## Unsafe

- Removed: the `AssertSend` in `torrentRenamePath` (wrapping `ManuallyDrop<Box<Pending>>`) and the general `AssertSend` in `owned_done`; added back: the one narrowed `AssertSend` on the torrent-add-by-URL caller (`tr_ctor` is not `Send`). Net total delta -1 (see commit message for before/after counts).
- The `ManuallyDrop` leak at `torrentRenamePath` is KEPT and recorded: a rename-path closure dropped unrun (torrent gone) leaks the reply, as at base.

## Changed test lines (OWNER-accepted test-edit exception, Q8/D-697). Reason for every line: Send capture

Pattern: `Rc<RefCell<T>>` -> `Arc<Mutex<T>>`, `.borrow()/.borrow_mut()` -> `.lock().unwrap()`. Every assertion is kept.

- `rpc_test.rs:44`: `let response = std::rc::Rc::new(std::cell::RefCell::new(tr_variant::new()));` -> `let response = std::sync::Arc::new(std::sync::Mutex::new(tr_variant::new()));` (Send capture)
- `rpc_test.rs:47`: `*response_cb.borrow_mut() = resp;` -> `*response_cb.lock().unwrap() = resp;` (Send capture)
- `rpc_test.rs:125`: `let response_rc = std::rc::Rc::new(std::cell::RefCell::new(tr_variant::new()));` -> `let response_rc = std::sync::Arc::new(std::sync::Mutex::new(tr_variant::new()));` (Send capture)
- `rpc_test.rs:128`: `*response_cb.borrow_mut() = resp;` -> `*response_cb.lock().unwrap() = resp;` (Send capture)
- `rpc_test.rs:1743`: `let out: std::rc::Rc<std::cell::RefCell<Vec<u8>>> = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));` -> `let out: std::sync::Arc<std::sync::Mutex<Vec<u8>>> = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));` (Send capture)
- `rpc_test.rs:1747`: `session: this.session_,` -> `session: SessionPtr::new(this.session_),` (Send capture)
- `rpc_test.rs:1752`: `*out2.borrow_mut() = serde.to_string(&resp);` -> `*out2.lock().unwrap() = serde.to_string(&resp);` (Send capture)
- `rpc_test.rs:1760`: `let text = String::from_utf8_lossy(&out.borrow()).to_string();` -> `let text = String::from_utf8_lossy(&out.lock().unwrap()).to_string();` (Send capture)
- `rpc_test.rs:1769`: `let out: std::rc::Rc<std::cell::RefCell<Vec<u8>>> = Default::default();` -> `let out: std::sync::Arc<std::sync::Mutex<Vec<u8>>> = Default::default();` (Send capture)
- `rpc_test.rs:1774`: `*out2.borrow_mut() = serde.to_string(&resp);` -> `*out2.lock().unwrap() = serde.to_string(&resp);` (Send capture)
- `rpc_test.rs:1776`: `let text = String::from_utf8_lossy(&out.borrow()).to_string();` -> `let text = String::from_utf8_lossy(&out.lock().unwrap()).to_string();` (Send capture)
- `rpc_test.rs:2089`: `let out: std::rc::Rc<std::cell::RefCell<Vec<Vec<u8>>>> = Default::default();` -> `let out: std::sync::Arc<std::sync::Mutex<Vec<Vec<u8>>>> = Default::default();` (Send capture)
- `rpc_test.rs:2099`: `out2.borrow_mut().push(serde.to_string(&resp));` -> `out2.lock().unwrap().push(serde.to_string(&resp));` (Send capture)
- `rpc_test.rs:2101`: `let calls = out.borrow();` -> `let calls = out.lock().unwrap();` (Send capture)
- `bug85_regress.rs:18`: `let out: std::rc::Rc<std::cell::RefCell<Option<Vec<u8>>>> = Default::default();` -> `let out: std::sync::Arc<std::sync::Mutex<Option<Vec<u8>>>> = Default::default();` (Send capture)
- `bug85_regress.rs:26`: `*out2.borrow_mut() = Some(serde.to_string(&resp));` -> `*out2.lock().unwrap() = Some(serde.to_string(&resp));` (Send capture)
- `bug85_regress.rs:30`: `.borrow()` -> `.lock().unwrap()` (Send capture)
- `bug86_regress.rs:445`: `let out: std::rc::Rc<std::cell::RefCell<Vec<u8>>> = Default::default();` -> `let out: std::sync::Arc<std::sync::Mutex<Vec<u8>>> = Default::default();` (Send capture)
- `bug86_regress.rs:453`: `*out2.borrow_mut() = serde.to_string(&resp);` -> `*out2.lock().unwrap() = serde.to_string(&resp);` (Send capture)
- `bug86_regress.rs:459`: `let text = String::from_utf8_lossy(&out.borrow()).to_string();` -> `let text = String::from_utf8_lossy(&out.lock().unwrap()).to_string();` (Send capture)
- `bug86_regress.rs:494`: `let out: std::rc::Rc<std::cell::RefCell<Vec<u8>>> = Default::default();` -> `let out: std::sync::Arc<std::sync::Mutex<Vec<u8>>> = Default::default();` (Send capture)
- `bug86_regress.rs:502`: `*out2.borrow_mut() = serde.to_string(&resp);` -> `*out2.lock().unwrap() = serde.to_string(&resp);` (Send capture)
- `bug86_regress.rs:508`: `let text = String::from_utf8_lossy(&out.borrow()).to_string();` -> `let text = String::from_utf8_lossy(&out.lock().unwrap()).to_string();` (Send capture)
- `bug86_regress.rs:566`: `let out: std::rc::Rc<std::cell::RefCell<Vec<u8>>> = Default::default();` -> `let out: std::sync::Arc<std::sync::Mutex<Vec<u8>>> = Default::default();` (Send capture)
- `bug86_regress.rs:574`: `*out2.borrow_mut() = serde.to_string(&resp);` -> `*out2.lock().unwrap() = serde.to_string(&resp);` (Send capture)
- `bug86_regress.rs:583`: `let text = String::from_utf8_lossy(&out.borrow()).to_string();` -> `let text = String::from_utf8_lossy(&out.lock().unwrap()).to_string();` (Send capture)
- `phase6_regress.rs:53`: `let calls: std::rc::Rc<std::cell::RefCell<Vec<tr_variant>>> = Default::default();` -> `let calls: std::sync::Arc<std::sync::Mutex<Vec<tr_variant>>> = Default::default();` (Send capture)
- `phase6_regress.rs:56`: `calls_c.borrow_mut().push(resp);` -> `calls_c.lock().unwrap().push(resp);` (Send capture)
- `phase6_regress.rs:58`: `let mut calls = calls.borrow_mut();` -> `let mut calls = calls.lock().unwrap();` (Send capture)
- `rs06_rpcimpl_golden.rs:16`: `let out: std::rc::Rc<std::cell::RefCell<Option<Vec<u8>>>> = Default::default();` -> `let out: std::sync::Arc<std::sync::Mutex<Option<Vec<u8>>>> = Default::default();` (Send capture)
- `rs06_rpcimpl_golden.rs:24`: `*out2.borrow_mut() = Some(serde.to_string(&resp));` -> `*out2.lock().unwrap() = Some(serde.to_string(&resp));` (Send capture)
- `rs06_rpcimpl_golden.rs:28`: `.borrow()` -> `.lock().unwrap()` (Send capture)
- `rs07b_sitename_golden.rs:15`: `let out: std::rc::Rc<std::cell::RefCell<Option<Vec<u8>>>> = Default::default();` -> `let out: std::sync::Arc<std::sync::Mutex<Option<Vec<u8>>>> = Default::default();` (Send capture)
- `rs07b_sitename_golden.rs:23`: `*out2.borrow_mut() = Some(serde.to_string(&resp));` -> `*out2.lock().unwrap() = Some(serde.to_string(&resp));` (Send capture)
- `rs07b_sitename_golden.rs:27`: `.borrow()` -> `.lock().unwrap()` (Send capture)
- `rs07b_trackerstats_golden.rs:19`: `let out: std::rc::Rc<std::cell::RefCell<Option<Vec<u8>>>> = Default::default();` -> `let out: std::sync::Arc<std::sync::Mutex<Option<Vec<u8>>>> = Default::default();` (Send capture)
- `rs07b_trackerstats_golden.rs:27`: `*out2.borrow_mut() = Some(serde.to_string(&resp));` -> `*out2.lock().unwrap() = Some(serde.to_string(&resp));` (Send capture)
- `rs07b_trackerstats_golden.rs:31`: `.borrow()` -> `.lock().unwrap()` (Send capture)
- `rw18_regress.rs:730`: `let out: std::rc::Rc<std::cell::RefCell<Option<Vec<u8>>>> = Default::default();` -> `let out: std::sync::Arc<std::sync::Mutex<Option<Vec<u8>>>> = Default::default();` (Send capture)
- `rw18_regress.rs:738`: `*out2.borrow_mut() = Some(serde.to_string(&resp));` -> `*out2.lock().unwrap() = Some(serde.to_string(&resp));` (Send capture)
- `rw18_regress.rs:742`: `.borrow()` -> `.lock().unwrap()` (Send capture)
- `rw22_regress.rs:18`: `let out: std::rc::Rc<std::cell::RefCell<Option<Vec<u8>>>> = Default::default();` -> `let out: std::sync::Arc<std::sync::Mutex<Option<Vec<u8>>>> = Default::default();` (Send capture)
- `rw22_regress.rs:26`: `*out2.borrow_mut() = Some(serde.to_string(&resp));` -> `*out2.lock().unwrap() = Some(serde.to_string(&resp));` (Send capture)
- `rw22_regress.rs:30`: `.borrow()` -> `.lock().unwrap()` (Send capture)
- `uns18_regress.rs:16`: `let out: std::rc::Rc<std::cell::RefCell<Option<Vec<u8>>>> = Default::default();` -> `let out: std::sync::Arc<std::sync::Mutex<Option<Vec<u8>>>> = Default::default();` (Send capture)
- `uns18_regress.rs:24`: `*out2.borrow_mut() = Some(serde.to_string(&resp));` -> `*out2.lock().unwrap() = Some(serde.to_string(&resp));` (Send capture)
- `uns18_regress.rs:28`: `.borrow()` -> `.lock().unwrap()` (Send capture)

Lines beyond the plain pattern, still Send-capture driven (listed for review):
- `rpc_test.rs` `exec_sync`: `response.take()` (RefCell::take) -> `let resp = std::mem::take(&mut *response.lock().unwrap()); resp` (a Mutex has no `take`; the binding ends the guard before `response` drops). Same value returned.
- `rpc_test.rs` (RW-A test, `response_rc.take()`): -> `std::mem::take(&mut *response_rc.lock().unwrap())`. Same value.
- `rpc_test.rs` `tr_rpc_idle_data { session: this.session_, .. }` literal (BlocklistGzipBombRejected): `session` field is now `SessionPtr`, so `crate::session::SessionPtr::new(this.session_)` (field type change).
- Formatting only: rustfmt split the multi-line `.lock().unwrap()` chains into `.lock()` / `.unwrap()` lines in bug85_regress.rs, rs06_rpcimpl_golden.rs, rs07b_sitename_golden.rs, rs07b_trackerstats_golden.rs, rw18_regress.rs, rw22_regress.rs, uns18_regress.rs (the `out
.lock().unwrap()` lines above). No other change.
