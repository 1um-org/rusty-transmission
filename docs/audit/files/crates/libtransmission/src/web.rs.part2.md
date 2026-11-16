# crates/libtransmission/src/web.rs lines 1110-2219
lines: 1110 | unsafe: 123

## BUG?
- crates/libtransmission/src/web.rs:2034 — `task` comes from CURLINFO_PRIVATE in the finished-message path (2018) and is dereferenced at 2034-2051 with no null check; a handle not set by initEasy makes this UB (C++ 2032-2046 has the same shape, so this is a carried-over hazard).
- crates/libtransmission/src/web.rs:1340-1342 — `curl_easy_init()` return value is not null-checked before being pooled or handed to `curl_easy_setopt` in initEasy (1504 onward).
- crates/libtransmission/src/web.rs:1844 — `curl_multi_init()` result is wrapped in `multi_unique_ptr` without a null check, and every later multi call at 1866, 1938, 1965, 1992 assumes it is valid.
- crates/libtransmission/src/web.rs:1383,2028,2034 — CURLINFO_RESPONSE_CODE, REQUEST_SIZE and RESPONSE_CODE are written through `*mut i64`, but libcurl's `long` is 32-bit on Windows (LLP64); the same `i64` typing is used for CURLOPT_* values (1510-1553 etc.), so the width is wrong on that target.
- crates/libtransmission/src/web.rs:1362,1456 — `curl_thread_id.get().copied().unwrap()` runs inside `extern "C"` callbacks, so an unset OnceLock panics across the FFI boundary and aborts rather than unwinding.

## UNSAFE
- crates/libtransmission/src/web.rs:1172,1182,1210,1342,1355,1383,1440,1451,1470,1481,1504,1507,1510,1513,1516,1519,1522,1525,1529,1532,1535,1542,1545,1550,1553,1562,1582,1585,1596,1609,1615,1618,1621,1624,1627,1636,1647,1658,1670,1677,1689,1692,1702,1712,1768,1844,1866,1938,1965,1992,2003,2018,2028,2031,2034,2037,2048,2051,2104,2107,2112,2119,2126 — FFI-required — libcurl/libc calls, the `extern "C"` write/sockopt callbacks (1355, 1451) and the `cstr_to_sv` read of libcurl's primary_ip (2048).
- crates/libtransmission/src/web.rs:1163,1175,1287,1298,1309,1321,1362,1369,1396,1413,1425,1427,1456,1466,1477,1496,1723,1726,1734,1749,1753,1765,1788,1791,1795,1823,1826,1829,1841,1854,1859,1863,1869,1881,1883,1890,1905,1912,1922,1927,1930,1932,1935,1946,1954,2009,2012,2040,2045,2054,2086,2101,2178,2197,2207,2217 — removable-with-refactor (own the Impl and task state behind `Arc<Mutex<..>>`/channels, or `Box<Task>` with safe access, instead of the raw `*mut tr_web__Impl` and `*mut tr_web__Impl__Task` that the curl thread and the callbacks share) — these are raw-pointer reads/writes of Impl fields; the deadline/shared/get_easy helpers at 1287-1321 only need `&self` if the thread is given a reference.
- crates/libtransmission/src/web.rs:1127,1312,1421,1666 — removable-with-refactor (hand the mediator to the Impl as an owned `Arc<dyn Mediator>` or a channel rather than the raw `*mut dyn tr_web__Mediator`) — each call is a bare deref of the mediator pointer under the "mediator outlives tr_web" contract.

## RUSTIFY
- crates/libtransmission/src/web.rs:1749-1776 — manual index loop over the BTreeMap using `.iter().nth(it)` (O(n) per step, O(n²) per pass); collect the expired keys first, then remove and pause each.
- crates/libtransmission/src/web.rs:1810-1812 — removing one node from a LinkedList by `split_off`, `pop_front`, `append`; `LinkedList` is load-bearing (stable task addresses stored in libcurl handles), so a replacement must keep the Task boxed (`VecDeque<Box<Task>>`).
- crates/libtransmission/src/web.rs:1930-1941 — `while i < len` with `iter_mut().nth(i)` over a LinkedList, re-walking the list on each step; iterate with `iter_mut()` (or `for` loop) instead.
- crates/libtransmission/src/web.rs:1331-1333 — `last_mut().unwrap().release()` followed by `pop()`; idiomatic form is `pop().map(|e| e.release())`.
- crates/libtransmission/src/web.rs:1107,1169-1175,1414-1421,1636,1647,1670,1696 — `is_some()` then `unwrap()`/`as_ref().unwrap()` pairs; use `if let Some(x) = ...`.
- crates/libtransmission/src/web.rs:2001-2005 — C-style `while { msg = ...; !msg.is_null() }` read loop; `loop` with an explicit break reads more simply.
- crates/libtransmission/src/web.rs:1427-1430 — `contains_key` followed by `insert` mirrors `emplace`; `entry(easy).or_insert(now)` is one lookup and the same semantics.
- crates/libtransmission/src/web.rs:2148,2154,2178 — `curl_thread: *mut Option<JoinHandle>`, `mediator: *mut dyn ...` and `impl_` raw pointers with manual `destructor` are manual memory management; owned `Option<JoinHandle<()>>`, `Box`, and a normal Drop would replace them.

## DRY / YAGNI / KISS
- crates/libtransmission/src/web.rs:1504-1712 — about 55 identical `let _ = unsafe { curl_easy_setopt(e, OPT, value) }` statements, each with the same SAFETY comment; a small `setopt` helper or macro would remove the repetition.
- crates/libtransmission/src/web.rs:1539-1562 and 1577-1596 — the SSL-verify and CA-bundle branches for the normal and proxy paths are duplicated line for line.
- crates/libtransmission/src/web.rs:1222,1234 — two `LazyLock<bool>` range checks repeat the same pattern; one helper taking the bounds would serve both.
- crates/libtransmission/src/web.rs:1129 — `self.options_.done_func = None;` repeats the `take()` at 1127; the assignment is redundant.
- crates/libtransmission/src/web.rs:1883-1884 — `lock.owns_lock()` is always true after a successful `lock()` (C++ `std::unique_lock` also always owns), so the branch is dead.
- crates/libtransmission/src/web.rs:2185-2187 — `create` returns `Option<Box<tr_web>>` but always returns `Some`; return `Box<tr_web>` directly.
- crates/libtransmission/src/web.rs:2165-2168 — `let mut this = Self {...}; this` can be the bare expression.

## COMPLEXITY
- crates/libtransmission/src/web.rs:curlThreadFunc (1841) — about 14 branch points (deadline if, while, lock owns, stop_waiting if, deadline break, queue if, queue while, repeats if/else, msg while, DONE if); nesting depth 6 at 1884-1935.
- crates/libtransmission/src/web.rs:initEasy (1496) — about 14 if/else branches across 220 lines (SSL verify, CA bundle, proxy, range, bind address, cookies), linear but long.
- crates/libtransmission/src/web.rs:onDataReceived (1355) — 5 branches (range, response code, speed-limit tag, clamp) at nesting depth 4.

## REWRITE?
yes — the core (Impl plus curl thread plus Task) shares raw pointers across the thread and the callbacks, which should become owned state behind a lock or channel; the libcurl FFI surface itself must stay.
