# ffi-unsafe.md

Rule IDs detailed here: §6.1 §6.2 §6.3 §7. Verbatim from RULEBOOK 1.1; the core RULEBOOK.md states each rule and points here for detail.

### 6.1 Who declares `extern "C"`

Only the crates `tr-<lib>-sys` (D-008) contain `extern "C" { … }` blocks (foreign declarations). Names (assumed; §12 Q9): `tr-libevent-sys`, `tr-libutp-sys`, `tr-dht-sys`, `tr-libnatpmp-sys`, `tr-miniupnpc-sys`, `tr-libdeflate-sys`, `tr-libpsl-sys`, `tr-libb64-sys`, `tr-wildmat-sys`, `tr-crcany-sys`, `tr-openssl-sys`, `tr-curl-sys`. In Rust code the crate name has underscores (`tr_libevent_sys`).

Defining a Rust function with `extern "C"` ABI so C can call it (callbacks, §6.3) is **not** a declaration and is allowed in translated crates. The external `libc` crate (POSIX/glibc) is allowed in translated crates: using it declares nothing in our code.

### 6.2 How translated code calls C

- A kept C library's header include becomes `use tr_<lib>_sys::*;` (R4.26). C function and type names are unchanged in the `-sys` crate (bindgen keeps them), so `event_new(base, -1, EV_READ, cb, arg)` stays `event_new(…)`.
- Every call into C is inside `unsafe { }` with a SAFETY note (§7). The usual note: `// SAFETY: <pointer> is a live <type> owned by <owner>; <library> contract.`
- `struct event*`, `struct event_base*`, `curl` handles: raw pointers `*mut event`, `*mut event_base`, kept in fields as raw pointers and freed by the C++ deleters translated as `Drop` guards (R4.7: `event_unique_ptr`, `utils-ev.h:33`).
- Strings passed to C: `char const*` arguments are `*const c_char`. For a `std::string`/`std::string_view` that C++ passes via `.c_str()`/`std::data(sv)`, use `shim::c_str(&s).as_ptr()` (copies, appends NUL). Strings received from C (`char const*`) become `shim::cstr_to_sv(p)` (R4.15).
- C structs (`evbuffer*`, `sockaddr`, `sockaddr_storage`, `utp_*`, `curl_slist*`, OpenSSL `EVP_MD_CTX*`): raw pointers and `std::mem::zeroed()`-initialised values (`auto ss = sockaddr_storage{};` `net.cc:483` is `let mut ss: libc::sockaddr_storage = unsafe { std::mem::zeroed() };`).
- Errors from C (`errno`, return codes) are tested exactly as upstream.
- Which backend files are translated: OpenSSL only (`crypto-utils-openssl.cc`); calls into OpenSSL use `tr_openssl_sys`.
- Types, constants and function-like macros from system headers that the `libc` crate lacks (`fs_disk_quota`, `Q_XGETQUOTA`, `S_ISDIR`, …) are hand-written in `shim::sys` (`#[repr(C)]` copies of the header, consts with the header's value, `S_ISDIR(mode) -> bool`) and imported with `use crate::shim::sys::*;`. They declare no foreign function, so §6.1 holds (D-039).

### 6.3 libevent callback trampolines

libevent callbacks have the C signature `void (*)(evutil_socket_t, short, void*)`. Upstream registers a static member (`static void onTimer(evutil_socket_t, short, void* vself)` `timer-ev.cc:141`) and passes `this` as `void*`. The Rust form:

1. Translate the static member as an **associated function with C ABI**, in the usual own `impl` block (R4.3):

```rust
impl EvTimer {
    pub unsafe extern "C" fn onTimer(_: evutil_socket_t, _: c_short, vself: *mut c_void) {
        // SAFETY: vself is the `*mut EvTimer` that event_new() was given in the constructor.
        (*(vself as *mut EvTimer)).handleTimer();
    }
}
```

   (`static_cast<EvTimer*>(vself)` is `vself as *mut EvTimer`.) Parameter types are the bindgen types (`evutil_socket_t`, `c_short`).
2. Pass it where upstream takes `&EvTimer::onTimer`: `Some(EvTimer::onTimer)`, and `this` as `self as *mut Self as *mut c_void` (or the constructor's `this_ptr`, R4.8).
3. A lambda used as the callback (`constexpr auto ToggleLooping = [](evutil_socket_t, short, void* vself) {…}`, `session-thread.cc:238`) becomes a nested `unsafe extern "C" fn ToggleLooping(…) {…}` item defined at that point in the function.
4. Callbacks that C++ passes as `std::function` to libevent-wrapping helpers are not special: they are R4.16.

Similar trampolines for curl (`CURLOPT_WRITEFUNCTION`), libutp callbacks, and DHT callbacks follow the same pattern with their own signatures.

---

## 7. `unsafe` policy (PLAN §3 rule 6)

`unsafe` is allowed through Phase 5 wherever a safe form would change the design. These uses are the expected ones:

- calling a `tr-*-sys` or libc function;
- dereferencing, indexing or advancing a raw pointer (R4.13);
- accessing a `shim::Global` (R4.17), a `static mut`, or a union field;
- `std::mem::transmute` / `zeroed` (R4.23, §6.2);
- reaching a stored mediator/session pointer (R4.2.5);
- `unsafe impl Send/Sync` or `AssertSend` (R4.19);
- `unsafe extern "C" fn` trampolines (§6.3).

**Everything else is safe.** Do not use `unsafe` to dodge the borrow checker where a rule above gives a safe mapping. If the borrow checker rejects a faithful safe translation, use raw pointers per R4.13 and log a `compile` deviation.

**SAFETY note format.** Every `unsafe { … }` block, `unsafe fn`, `unsafe impl` and `unsafe extern "C" fn` is preceded by exactly one comment line:

```rust
// SAFETY: <one sentence: why the preconditions hold>
```

For a block that covers several statements, the note covers the whole block. Several adjacent `unsafe` expressions in one statement share one note. Notes must say why, not what ("pointer outlives the object as in upstream", "NUL-terminated string returned by tr_strerror", "bounds checked by `n > 0` above"). They are not placed on a line that starts with `//|` or `//@`.

**Counting.** The Phase 6 metric is counted by the script `scripts/count-unsafe.sh`: number of `unsafe` keyword occurrences in `crates/*/src/**` excluding `shim/` and `*-sys` crates, and the number of `SAFETY:` lines. A mismatch (an `unsafe` without a `SAFETY:`) fails CI. Do not write `unsafe` inside macro definitions meant to be silent: `unsafe` in a macro body counts once per macro definition and the macro carries the SAFETY note.

## 1.4 additions (D-064)

**Item 21 (R4.13): C-facing `T*`.** A `T*` parameter passed directly to a C function (libc, libevent, `*_sys`) stays raw per row 6; it is not converted to `&mut T`.

**Item 36 (§7): order.** Deviation tag, then `// SAFETY:`, then the code line holding `unsafe` (bugs-deviations.md, 1.4 item 36). An `unsafe` inside macro arguments is hoisted to a `let` line with its own SAFETY.
