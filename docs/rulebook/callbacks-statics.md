# callbacks-statics.md

Rule IDs detailed here: R4.16 R4.17. Verbatim from RULEBOOK 1.1; the core RULEBOOK.md states each rule and points here for detail.

### R4.16 Callbacks, `void*` user data, lambdas, `std::function`

- **Function pointer types** (`using CanRead = ReadState (*)(tr_peerIo* io, void* user_data, size_t* setme_piece_byte_count);`, `peer-io.h:66`) are `pub type CanRead = Option<fn(*mut tr_peerIo, *mut c_void, *mut usize) -> ReadState>;` (parameters follow R4.13; `Option` always, so `nullptr` and `if (cb)` work; calls are `(cb.unwrap())(…)`). A function pointer that is handed to C (libevent, curl, libutp, …) is `Option<unsafe extern "C" fn(…)>` instead, and its target is `unsafe extern "C" fn`.
- **`void* user_data`** stays `*mut c_void`. The signature keeps it (`peer-io.h:88`, `session.h:844`, `timer.h:54`). The caller passes `this as *mut c_void` or `&mut x as *mut T as *mut c_void`. The callback casts it back: `static_cast<EvTimer*>(vself)` is `vself as *mut EvTimer`, then `unsafe { (*p).handleTimer() }`. Do not turn user data into closures or generics. That is Phase 6.
- **`std::function<R(A…)>`:** by value or `&&`, or stored in a field: `Box<dyn FnMut(A…) -> R>`; nullable (`if (callback_)`, a default `= {}`): `Option<Box<dyn FnMut(A…) -> R>>`, with the call `callback_()` as `(self.callback_.as_mut().unwrap())()`; by `const&` (only called): `&mut dyn FnMut(A…) -> R`. Examples: `Timer::set_callback(std::function<void()>)` `timer.h:28`; `using tr_announce_response_func = std::function<void(tr_announce_response const&)>;` `announcer.h:133` is `pub type tr_announce_response_func = Box<dyn FnMut(&tr_announce_response)>;`; `std::function<bool(std::string_view name)> const& test` `file.h:554` is `test: &mut dyn FnMut(&[u8]) -> bool`. A `std::function` that C++ copies is `// [gap: std::function copy]`.
- **Lambdas** `[caps](params) { body }` are `|params| { body }`: `[&]`/`[this]`/`[&x]` are non-`move` closures; `[=]`/`[x]`/`[x = std::move(y)]` are `move` closures that capture clones (or the moved value). A lambda in a `constexpr auto` (`session-thread.cc:238`) is `let` with the closure. A lambda that crosses threads wraps its captures in `shim::AssertSend` (R4.19). A captureless lambda handed to C as a function pointer (`session-thread.cc:238`, `ToggleLooping`) is a nested `unsafe extern "C" fn` item.
- **By-reference captures in a stored `std::function`, or in any `[&]` lambda whose captures conflict with the borrow checker** (D-040, D-047h): the lambda becomes a `move` closure over raw pointers to the captured locals, taken just before the lambda (`let called__p: *mut bool = &mut called;`). Each use inside is `unsafe { *called__p }` with the note `// SAFETY: <local> outlives every call of the closure, as in upstream`. Outside the closure the local is used directly. Variable types and the closure's parameter list stay as upstream (no `Rc<Cell>`, no added parameters). Captured `this` follows R4.4 (`self as *mut Self`). Rule-mandated, not a deviation.
- **A `std::function` member called from a `const` member function:** the calling method takes `&mut self`, and a `compile` deviation is logged (as `observable.006`).
- **`std::bind`, `std::mem_fn`**: closure with the same effect.
- **libevent callback trampolines** are in §6.3.

### R4.17 Static and global state

| C++ | Rust |
|---|---|
| namespace-scope `constexpr`/`const` with a literal or const-evaluable initialiser (`inline constexpr auto TrLogMaxQueueLength = 10000U;` `log.h:71`; `auto inline constexpr TrAnnounceTimeoutSec = std::chrono::seconds{ 45 };` `announcer-common.h:180`) | `pub const NAME: T = value;` (`std::chrono::seconds{45}` is `seconds(45)`, a `const fn` of the shim) |
| `static auto constexpr` member (`handshake.h:320` `HandshakeTimeoutSec`) | `pub const NAME: T` as an associated const in `impl Class`, (declared at the member's line, own `impl` block) |
| constants whose initialiser Rust cannot evaluate at compile time | `pub static NAME: shim::Global<T> = shim::Global::new(\|\| init);` accessed `unsafe { NAME.get() }` |
| mutable global, static member, function-local `static` (`static inline auto dh_pool = small::max_size_vector<DH, …>{};` `handshake.h:263`; `static auto* const counts = new small::map<…>{};` `log.cc:278`; `static auto map = …` function-local, `rpcimpl.cc:2058`) | `static NAME: shim::Global<T> = shim::Global::new(\|\| init);` (a generic static data member is a `shim::TypeMap`, R4.6; function-local ones are declared inside the fn; a static data member is a module-level static named `Class__NAME`, and `Class::NAME` is written `Class__NAME`); accessed `unsafe { NAME.get() }` returning `&mut T`; SAFETY: "same discipline as upstream (guarded by <mutex> / single thread)" |
| `static inline auto n_peers = std::atomic<size_t>{};` (`peer-msgs.h:177`) | `static n_peers: std::sync::atomic::AtomicUsize = AtomicUsize::new(0);` (R4.19) |
| `static std::once_flag` + `std::call_once` (`utils.cc:796`) | `static once: std::sync::Once = Once::new();` with `once.call_once(\|\| { … });` |
| `static` member function | associated fn without receiver (R4.3) |
| static data member defined out of line in another module's `.cc` (`Config::memory`, `values.h` / `utils.cc:74`) | emitted at its definition as `pub static Class__name: shim::Global<T>`; the declaration line in the class is tagged `[no-equivalent: static member; definition in <file>]` |
| constant whose type is not const-constructible | `shim::Global<T>` as above |

For static members declared `static auto constexpr Name = …;` inside a class, the Rust is an associated constant: `impl Class { pub const Name: T = value; }` (own `impl` block, emitted at the member's line). References are `Class::Name`.

Note for `Global<T>`: initialisation is lazy on first access, thread-safe (it uses `std::sync::OnceLock` inside); that mirrors C++ function-local statics and is a harmless superset for namespace-scope ones.


## 1.3 additions (D-056)

**Item 12 (R4.16/§7): mutation while iterating through a raw pointer.** The loop is an index loop that re-reads the container through the pointer at every step. No reference (in particular no `iter_mut()`) is live across the mutation. The form is a `compile` deviation.
```rust
let mut i = 0usize;
while i < unsafe { (*p).len() } {
    // SAFETY: p outlives this iteration; no reference into the container is live here
    unsafe { /* loop body re-reading (*p)[i]; may push through p */ }
    i += 1;
}
```

## 1.4 additions (D-064)

**Item 2 (R4.17): `static thread_local`.** A thread-local static is `thread_local!` with a `RefCell`, accessed through `with`. Never `shim::Global`, which would share one value across threads.
```rust
thread_local! { static URBG: RefCell<Urbg> = RefCell::new(Urbg::new()); }
let r = URBG.with(|g| g.borrow_mut().next());
```

**Item 26 (R4.16): consumed `std::function`.** A `std::function` that is moved out and invoked once is `Box<dyn FnOnce(A…) -> R>`; otherwise `Box<dyn FnMut(A…) -> R>`.
```rust
let f: Box<dyn FnOnce(i32) -> i32> = queue.pop().unwrap();
let r = f(3);
```
