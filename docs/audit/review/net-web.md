# A10 net-web — area review

Modules: net, web, web_utils, webseed, ip_cache, blocklist, mime_types, and their tests (net_test, web_test, web_utils_test, ip_cache_test, blocklist_test). All paths are under `crates/libtransmission/src/` unless stated otherwise. Target platform is Linux x86_64/arm64 only (`PLAN.md:22`), which decides several of the rejections below.

## Summary

- Confirmed bugs: 11 (critical 0, high 0, medium 4, low 7). Two of them are already in `review/ledger-bugs.md` and are only cited here: UB-web-002 (medium) and UB-blocklist-002 (low). New: 9 (medium 3, low 6).
- Rejected haiku claims: 33. The section also has 3 more lines that point to other items: 2 claims merged into NW-B1/NW-B2 and 1 already in the ledger.
- `unsafe` in the area today: 481. That is 404 in production code (web 168, net 111, webseed 91, ip_cache 14, blocklist 11, web_utils 9, mime_types 0) and 77 in tests (web_utils_test 54, net_test 17, blocklist_test 4, ip_cache_test 1, web_test 1). Estimated removable: about 290 in production (webseed ~88, web ~100, net ~70, blocklist 11, ip_cache 9, web_utils 5). Another ~45 libcurl `setopt`/`getinfo` sites stay FFI but can move into one typed curl wrapper. In tests about 75 of 77 can go.
- Rewrite candidates: 3. They are the web.rs core (Impl, curl thread and Task), webseed.rs, and the `tr_address`/compact-codec core of net.rs. web_utils, ip_cache, blocklist and mime_types need fixes, not rewrites.

## Confirmed bugs

| id | sev | where | what | fix sketch | regression test idea | upstream-inherited |
|---|---|---|---|---|---|---|
| NW-B1 | medium | `net.rs:942-966`, `:2163-2182`, `:2280-2324` (`from_compact*`), `:2247-2265` (`display_name(out,outlen) -> &[u8]`), `:1688-1704` (`tr_netSetCongestionControl(*const c_char)`), `blocklist.rs:371-406` (`save(path,*const,len)`); same shape in `peer_mgr.rs:4311,4350` (A01) | These safe `pub fn`s dereference caller-supplied raw pointers that carry no length. Safe code can therefore read or write arbitrary memory. `display_name` also ties the returned slice to `&self` when the bytes really live in `out`, so the slice can outlive the buffer. Every current caller checks lengths (`announcer_http.rs:825`, `peer_msgs.rs:3038-3046,3075-3097`), so no live OOB access exists, but the API is unsound. | Use `&[u8]` input and return the rest of the slice (`from_compact_ipv4(&[u8]) -> Option<(tr_address, &[u8])>`). `display_name(&self, out: &mut [u8]) -> &[u8]` should be tied to `out`, or drop the buffer form and keep only `display_name__2`. `tr_netSetCongestionControl(&CStr)`. `save(&[address_range_t])`. | Unit test: `from_compact_ipv4(&[1,2,3])` returns None (short input). A compile-fail doc test shows that the `display_name` slice cannot outlive `out`. | n |
| NW-B2 | medium | `web.rs:899-915` (Task::new sets `easy_ = null` when `tr_urlParse` fails), `:1340-1342` (`curl_easy_init` unchecked), `:1923-1931` (null handle passed to `initEasy`/`curl_multi_add_handle`); reached from `rpcimpl.rs:2911-2925` (`blocklist-update` fetches the unvalidated `blocklist-url`, settable via session-set `rpcimpl.rs:3912`) | A task whose URL does not parse (empty, contains a space, `http://[x`) or whose `curl_easy_init` fails gets a null easy handle. libcurl rejects that handle, so the task sits in `running_tasks_` and nothing ever completes it until the shutdown deadline times it out. The `blocklist-update` RPC never answers, and `is_idle()` stays false, so session close waits the full deadline. `curl_multi_init` (`:1844`) is also unchecked. When it fails, every multi call errors, and `curl_multi_wait` returns at once, which turns the loop into a 100 ms poll with all tasks stuck. | In `Impl::fetch` (`:851-876`), when the new task has a null `easy_`, complete it at once (`status 0`, `did_connect false`) through `mediator.run` and do not queue it. If `curl_multi_init` returns null, log and fail every task the same way. | web_test: fetch `"not a url"` with a mediator whose `run` records the call. Expect `done` with status 0 and `is_idle()` true within one iteration. | y |
| NW-B3 | medium | `session.rs:4310-4371` (`WebMediator::bind_address_V4/V6`, `proxyUrl`), called on the curl thread from `web.rs:initEasy` (`:1666` and the bind-address branch); `session.rs:5214-5216` swaps `settings_` under the session lock | The curl thread reads `settings_.proxy_url` (a `Vec<u8>` clone) and the bind addresses without the session lock. Meanwhile `setSettings__2` (an RPC session-set) `mem::swap`s the whole `settings_` and frees the old vectors. This is a data race and can be a use-after-free of the proxy URL buffer. `clamp` (`:4350`) already takes the lock. Owner of the code: A04 session. Listed here because the race lives in the web mediator contract. | Take `tr_session::unique_lock(self.session_)` in these three methods, as `clamp` does. Better still, have `initEasy` receive a snapshot `{proxy, bind_v4, bind_v6}` that the session thread captures when it calls `fetch`. | TSan or loom-style: one thread loops `setSettings__2` with alternating `proxy_url` while another calls `WebMediator::proxyUrl`. | y |
| UB-web-002 | medium | `web.rs:884-889` | `is_idle` reads the task lists without `tasks_mutex_`. See `review/ledger-bugs.md` §1 (row UB-web-002); not repeated here. | as ledger | as ledger | y |
| NW-B4 | low | `mime_types.rs:2433-2441` (same order in the `//|` mirror at `:1188-1196`); lookup `utils.rs:1735-1743` (`partition_point`) | The table is not sorted bytewise: `x_b` and `x_t` (`_` = 0x5F) come before `x32`/`x3d*` (`3` = 0x33). For `x32` the predicate is monotonic and lands on `x_b`, so `.x32` always gets no MIME type. For `x_b`, `x_t` and `x3d*` the predicate is not monotonic, so the result depends on the bisection. The upstream generator sorts with `localeCompare` while the lookup is bytewise. | Reorder the rows bytewise. Add a `const`/unit check that `MimeTypeSuffixes` is strictly sorted under `<` on bytes. | `utils_test`: every table suffix maps to its own MIME type, and the table is sorted. | y |
| NW-B5 | low | `blocklist.rs:925-928` (`ensureLoaded` uses `rules_.is_empty()` as the loaded flag), called from `contains` `:1122` | A `.bin` that is unsupported with no source, unreadable, or valid with zero records is re-stat'ed, re-opened and re-read on every `contains()` call, which happens for every peer address check. A zero-record file also logs "has 0 entries" each time. | Add `loaded_: Cell<bool>`, set on the first attempt whatever the outcome, and reset it in `setContent`/`saveNew`. | blocklist_test: write a header-only `.bin` and call `contains` twice. Expect one open (count it via a log capture). | y |
| NW-B6 | low | `blocklist.rs:760` (`read_until(..).unwrap_or(0)`), `:1021` (`let _ = read_exact`), `:1074` (any `read_exact` error ends the loop) | I/O errors are treated as EOF or as an unsupported format. A blocklist is then loaded silently truncated, or rebuilt from source, with no warning. | Use `for line in reader.split(b'\n')` and log and stop on `Err`. In the record loop, stop quietly only on `ErrorKind::UnexpectedEof` and warn on other errors. Log the prefix-read error. | Inject a reader that fails mid-file (the parse helpers take `impl BufRead`). Expect a warning and the rules read so far. | y |
| UB-blocklist-002 | low | `blocklist.rs:1037-1038`, `:1205-1206` | Slicing panics when the path is shorter than the suffix. See `review/ledger-bugs.md` §1. | as ledger | as ledger | y |
| NW-B7 | low | `net.rs:2445-2450` (`to_interface_index`) | When `if_nametoindex` returns 0 (failure) the function still returns `Some(0)`, and callers treat 0 as a valid interface index. | `if ret == 0 { log; return None }` | Unit test is hard (needs an interface race); a code review check is enough, plus a debug assert `ret != 0`. | y |
| NW-B8 | low | `webseed.rs:447-457` (`tor: tor_in as *mut`, then `tor_in.bandwidth()` takes `&mut self`, `torrent.rs:492`), caller `peer_mgr.rs:2734` (`&mut *self.tor`, then later accesses through `self.tor`); `ip_cache.rs:496` vs `:503` (`mediator_in as *mut`, then `mediator_in.timer_maker()` takes `&mut self`) | A raw back-pointer is derived from a `&mut` parameter, and then the parent `&mut` is reborrowed mutably or reused. Under Stacked Borrows and Tree Borrows that invalidates the stored pointer, so the later derefs are UB (`webseed.rs:656,689,765,795,1190`; `ip_cache.rs:618,735`). Miri F-07 reported the ip_cache deref sites (`ip_cache.rs:617/734`). Only the test side was changed (`docs/phase4/U2-memcheck.md:65,92`). | Pass `*mut tr_torrent` / `*mut dyn Mediator` into the constructors and do all field initialisation through that pointer, or (preferred) take ids. This item goes away with the webseed rewrite and an owned mediator in ip_cache. | `scripts/miri.sh` on a webseed construction test and on `ip_cache_test` with the production-shaped mediator (field of an owner struct). | n |
| NW-B9 | low | `tests/ip_cache_test.rs:42-45` (`fn ip_cache_mut(&SharedPtr) -> &mut tr_ip_cache`, safe) | A safe helper turns a shared handle into `&mut`. Any two live results alias, and the re-entrant path N-01 (`ledger-bugs.md` MIRI-N-01) already nests them. The unsoundness is in test code. | Make it `unsafe fn` with a SAFETY contract, or give the fixture an owned `Box<tr_ip_cache>` and take `&mut` from it. Follows the ip_cache mediator ownership fix. | Covered by the Miri `ip_cache_test` run above. | n |

## Unsafe removal

| where | removable | enabling refactor | dependencies |
|---|---|---|---|
| `net.rs:476-747` (16 `is_ipv4_*` + 7 IPv6 predicates), `:670`, `:1164,1171`, `blocklist.rs:360,364,676-686` | ~35 + 5 | Replace the `tr_address__addr` union with a safe representation. Either an `enum { V4([u8;4]), V6([u8;16]) }` or `std::net::IpAddr`, with an `octets()`/`segments()` accessor, and the predicates use `Ipv4Addr`/`Ipv6Addr` methods. | blocklist `.bin` stores the raw C++ layout of `tr_address` (`AddressRangeMirror`, D-166 cross-compat). That needs an explicit 20-byte encode/decode (type byte, 3 pad bytes, 16 address bytes), not a transmute. peer_mgr, tr_dht, announcer_* read `addr.addr4` in places (A01/A06/A11). |
| `net.rs:2164-2324`, `:942-966`, `:338-378,974-1035` (compact read/write through `shim::OutputIt`/raw cursors), `tests/net_test.rs:131-320` | ~25 + 15 test | Use slice codecs: `from_compact(&[u8]) -> Option<(T, &[u8])>` and `to_compact(&self, out: &mut Vec<u8>)` (or `&mut [u8] -> usize`). | `shim::OutputIt` (A13), `peer_mgr` pex codec (A01), tr_dht (A11), announcer_http/udp (A06). |
| `net.rs:2104,2217,2228,2593-2652,2673-2698`, `ip_cache.rs:410`, `tests/net_test.rs:68,74` | ~20 + 2 test | Type the sockaddr views: `from_sockaddr(&libc::sockaddr_storage)` matches on the family once. `to_sockaddr` builds a typed `sockaddr_in`/`sockaddr_in6` and copies it in with one write. | tr_udp, tr_lpd, port_forwarding (A11) call these. |
| `net.rs:848`, `:2485` | 2 | Use `in6_addr { s6_addr: [0;16] }`, and compare byte arrays instead of `memcmp`. | none |
| `web.rs:714-910, 1163-2217` raw `this: *mut tr_web__Impl` / `*mut Task` receivers (≈100 sites), `:654`, `:1062-1080`, `:1127,1312,1421,1666` | ~100 | web core rewrite (below). Share the state through `Arc<Shared>` (mutex-guarded task queue plus atomics). The curl thread owns its multi handle, paused map, easy pool and running tasks. Tasks are `Box<Task>` in a `Vec`/slab, and CURLOPT_PRIVATE holds the box address. The mediator is an `Arc<dyn Mediator + Send + Sync>`. | session owns the mediator today (A04 `session.rs:3644-3645,8120`). |
| `web.rs:1504-1712` (≈55 `curl_easy_setopt`), `:2018-2051` getinfo | 0 removed, ~45 consolidated | A small typed wrapper (`Easy::set_long/set_str/set_ptr`) with one SAFETY argument. The FFI stays, so these are counted as not removable. | none |
| `webseed.rs` 91 sites | ~88 | webseed rewrite (below): owned tasks, id-based session callbacks, `&mut self` methods that return events. | peer_mgr `tr_peer__virtual` and callback shape (A01), web `FetchOptions.user_data` (this area). |
| `web_utils.rs:78,85-99` + `tests/web_utils_test.rs` 54 sites | 1 + 54 test | `tr_url_parsed_t<'a>` with `&'a [u8]` fields. | announcer.rs:1062 `announce_parsed` keeps a parse of an owned string (A06): store the offsets or re-parse. rpcimpl `isCurlURL`, webseed `:572`, magnet_metainfo. |
| `web_utils.rs:135,173,185,188`, `webseed.rs:1173,1180` | 6 | `tr_urlPercentEncode(&mut Vec<u8>, ..)` with no `OutputIt`. | `shim::OutputIt` users (A13). |
| `web_utils.rs:259` | 1 | Function has no caller (see TEST-ONLY). Remove it in the final unit, or make it take `&[u8]`. | none |
| `ip_cache.rs:496,508,510-536,618,719,735` | 9 | Store the mediator as an owned `Box<dyn Mediator>` passed in by the session, or an `Arc`. Build the object with `Rc::new_cyclic`-style construction so `weak_this` needs no raw write. Timer callbacks capture `WeakPtr` (as `update_global_addr` already does, `:712-721`). | session.rs mediator ownership (A04). |
| `blocklist.rs:390,426,745,987` (`tr_strerror(errno)`), `:406`, `:1072` | 6 | Use `std::io::Error::last_os_error()` or the error already returned by `File::open`. `save(&[..])`. Decode a `[u8; 40]` record with an explicit decoder (pairs with the union refactor). | net union refactor. |
| `tests/blocklist_test.rs:66,92,167,217` | 4 test | A safe `SessionTest::session()` accessor. | test_fixtures (A13). |
| `tests/web_test.rs:83` | 1 test | `std::thread::scope` plus `recv_timeout`. | none |
| `tests/ip_cache_test.rs:44` | 1 test | Owned cache in the fixture (NW-B9). | ip_cache mediator fix. |

## Rewrite candidates

1. **web.rs core (Impl, curl thread, Task; `web.rs:640-2219`).** Why: about 100 `unsafe` sites exist only because `*mut Impl`, a leaked `Box<Option<JoinHandle>>` cell, `AssertSend`, a transmuted `'static` mediator and raw Task pointers are shared between the session thread, the curl thread and libcurl callbacks. Patching keeps the lifetime contract implicit. The data race UB-web-002 and NW-B2/NW-B3 all come from this shape. Target:
   - `tr_web { shared: Arc<Shared>, thread: Option<JoinHandle<()>> }`. `Shared { queue: Mutex<VecDeque<Task>>, cv: Condvar, deadline: AtomicI64, running: AtomicUsize, mediator: Arc<dyn Mediator> }`.
   - The curl thread owns a `CurlLoop { multi, share, easy_pool, paused, running: Vec<Box<Task>> }`. CURLOPT_PRIVATE/WRITEDATA hold the `Box<Task>` address, which stays stable inside the Vec.
   - `fetch` validates the URL and completes invalid URLs at once (NW-B2). `is_idle` reads queue length under the lock plus the `running` atomic.
   - The mediator snapshot (proxy, bind addresses, cookie file) is taken by the caller on the session thread (NW-B3).
   - A thin `curl` module with typed `setopt`/`getinfo` holds the remaining FFI.
   Risk: medium. It is timing-sensitive (pause/resume, deadline, connection reuse). What keeps behaviour identical: web_test, announcer/webseed swarm runs (`scripts/swarm.sh` u8-*, tracker-smoke), docker real-torrent smoke, rpc-diff for blocklist-update/torrent-add-by-URL, plus a new test for invalid URLs and shutdown with pending tasks.
2. **webseed.rs (`webseed.rs:150-1272`).** Why: 91 `unsafe` sites. Raw `tor`/`webseed_`/`session_` back-pointers, tasks owned through `Box::into_raw` in a `BTreeSet<*mut Task>`, a `void*` user-data round trip through web, and a reentrancy guard built on raw `this` (D-075(e)). NW-B8 is one result. Target:
   - `tr_webseed_impl { tor_id, tasks: Slab<Task>, .. }`.
   - Fetch callbacks capture `(session ptr or handle, tor_id, webseed key, task key)`, look everything up again on the session thread, and drop out cleanly if it is gone. A dead flag is no longer needed because the slab entry is removed on `stop()`.
   - `got_piece_data`/`on_rejection`/`request_blocks` take `&mut self` and return `Vec<tr_peer_event>`, which the caller publishes after the borrow ends. That removes the reentrancy hazard.
   - The data-received callback (curl thread) sends `(task key, n_bytes)` and resolves it under the session lock.
   Risk: medium (webseed throughput and accounting). Same behaviour: `scripts/swarm.sh` webseed scenarios, torrent_metainfo/torrent_magnet tests (webseed paths), peer_mgr webseed tests, a Miri run on a new webseed unit test.
3. **net.rs address core (`net.rs:270-1260`, `:2160-2324`, `:2470-2700`).** Why: the C union with byte-pointer reads drives about 70 `unsafe` sites and 23 near-identical predicates. Raw-cursor compact codecs (NW-B1) and raw-sockaddr conversions add to it. Fixing them one at a time leaves the union in place. The socket/setsockopt FFI half (`net.rs:1550-2130`) is a thin wrapper and stays as is. Target:
   - `pub enum tr_address { V4([u8;4]), V6([u8;16]) }` (or a wrapper around `std::net::IpAddr`), keeping the existing method names.
   - Predicates delegate to `Ipv4Addr`/`Ipv6Addr` or compare octet prefixes from one const table.
   - Slice compact codecs. `From<&sockaddr_storage>`/`to_sockaddr` through typed `sockaddr_in`/`sockaddr_in6`.
   - An explicit `encode_bin_layout`/`decode_bin_layout` for the blocklist `.bin` (20-byte C++ layout, D-166).
   Risk: medium-high, because the change ripples into peer_mgr, tr_dht, tr_udp, announcer_*, blocklist and port forwarding. Same behaviour: net_test (all predicate tables), blocklist_test, disk-compat (`ci-logs/disk-compat-*`, blocklist .bin both directions), difftest-peer, swarm runs.

## Rustification

- `net.rs:275-281` `tr_address_type` is a u8 newtype with sentinel consts, and `NUM_TR_AF_INET_TYPES` doubles as the invalid value. Use `#[repr(u8)] enum` (or it folds into the address enum). Same for `ip_cache.rs:201-218` `is_updating_t`.
- `net.rs:1526-1545`, `:1489-1517` sentinel returns (`NUM_TR_AF_INET_TYPES`, `&[]`, 0) become `Option`. `net.rs:1554` `-1` convention becomes `io::Result<()>`. `net.rs:1734-1745` `TR_BAD_SOCKET` becomes `Option<tr_socket_t>`. `net.rs:2067` and `ip_cache.rs:372-448` `err_out: &mut i32` become `Result<_, i32>`.
- `net.rs:86,91` `sockerrno!`/`set_sockerrno!` macros can be `io::Error::last_os_error()`.
- `net.rs:2401-2457` walks the getifaddrs list with `while` and a labelled block standing in for `continue`. Wrap it in a safe `IfAddrs` iterator that owns the list (Drop frees it).
- `net.rs:1749-1752` log-once `AtomicBool` can be `std::sync::Once`.
- `web.rs:1749-1776` and `:1930-1941`: index loops with `.iter().nth(i)` over a BTreeMap/LinkedList are O(n²). Collect the expired keys first and iterate directly.
- `web.rs:1810-1812` LinkedList erase via `split_off/pop_front/append` becomes `Vec<Box<Task>>::swap_remove` in the rewrite.
- `web.rs:1427-1430` `contains_key`+`insert` can be `entry().or_insert`.
- `web.rs:63,185`, `webseed.rs:445,876-877` `void*` user data plus a fn pointer can be a closure that captures its state (done_func is already a `Box<dyn FnMut>`, so drop `user_data`).
- `web.rs:2185-2187`, `webseed.rs:1262-1269` `create` returns `Option` but is always `Some`. Return the box directly.
- `web_utils.rs:265-526` `tr_webGetResponseStr` returns `*const c_char`, which forces `CStr::from_ptr` at `announcer_http.rs:1400` and `show.rs:712`. Return `&'static CStr` (or `&'static str`).
- `web_utils.rs:732-1049` `usize::MAX` npos from `shim::sv_find*` can be `Option<usize>`, as can `blocklist.rs:472-627`.
- `web_utils.rs:1016-1026`, `:1042-1056` can use `split`/`split_once`, keeping the empty-query guard.
- `blocklist.rs:697-712` can be `find_map` over the three parsers. `:823-831` can be `sort_unstable_by_key` once `tr_address: Ord`. `:866-886` can be `windows(2).all(..)`.
- `blocklist.rs:192` `&Vec<u8>` can be `&[u8]`.
- `mime_types.rs:26-30,1278`: `&'static str` fields and a `&'static [..]` slice in place of a hand-counted `[_; 1243]`. Drop `#[repr(C)]` (no FFI consumer).
- `webseed.rs:872`, `ip_cache.rs:249`, `blocklist.rs:212,233`: `#[repr(C)]` on Rust-only structs. Drop it (grep shows no FFI use).
- All modules: `is_some()`+`unwrap()` pairs become `if let`/`let-else`. `let mut this = Self{..}; this` becomes a plain literal. `return x;` tails become plain expressions. Mechanical, so do it with the rewrites.

## Simplification (DRY/YAGNI/KISS, complexity)

- `net.rs:473-660` 16 `is_ipv4_*` predicates repeat `self.is_ipv4() && unsafe{..add(0)..}`. Use one `ipv4_octets()` plus prefix checks (part of rewrite 3). `net.rs:2502` `is_global_unicast` (21 `&&` terms) can be a const slice of predicates.
- `net.rs:186-196,434-444,1067-1077` three hand-written `partial_cmp`, and `:181-217,429-458,1062-1082` `operator_lt/eq/ne/le/gt` duplicate the trait impls. Derive `Ord` for `tr_port`. Remove the unused `operator_le/gt` in the final unit (see TEST-ONLY).
- `net.rs:336-357` `to_compact_ipv4/ipv6` are the same copy. `:942-966` the two `from_compact` on `tr_socket_address` differ only in the callee. Make each generic over the address length.
- `net.rs:1561-2031` seven `setsockopt` and two `getsockopt` int sites can share one `set_int_opt(fd, level, name, v) -> io::Result<()>` helper.
- `net.rs:1925` `tr_netBindTCPImpl` repeats the socket and nonblocking setup of `createSocket` (`:1713`) without the EAFNOSUPPORT filter. Share it.
- `net.rs:2079` `TR_ASSERT!(session != null)` on a `&mut` can never fail. Remove it.
- `net.rs:2137` single-fn module `is_valid_for_peers_helpers` can be a private fn.
- `web.rs:429-571` three curl handle guards (`shared/multi/easy_unique_ptr`) and their deleters are identical. Use one generic `CurlHandle<T, F: cleanup>`.
- `web.rs:1539-1596` the SSL-verify/CA-bundle branches for direct and proxy are copied line for line. Use one helper taking the option ids.
- `web.rs:1129` redundant `done_func = None` after `take()`. `:1883-1884` `owns_lock()` is always true. `:908-913` double null assignment. `:659,667` extra `Box` around the `Mutex` and `JoinHandle` (gone with the rewrite).
- `web.rs:1841` `curlThreadFunc` (~14 branches, depth 6) and `:1496` `initEasy` (~14 branches, 220 lines) are both split by the rewrite into `drain_queue`, `poll`, `reap_done`, `expire_paused`, and `configure_tls`/`configure_proxy`/`configure_range`.
- `web_utils.rs:591-594` vs `:979-984` duplicate the http/https/udp scheme list. `:621` calls `psl_builtin()` directly instead of the existing `psl_builtin_ctx()` (`:612`). `:734`, `:846-848`, `:1015`, `:1057`, `:1067` have redundant `min`/`wrapping_add`/casts/conditions.
- `web_utils.rs:268-526` 60 match arms with `return c"..".as_ptr();` can be one match expression.
- `web_utils.rs:767` `tr_urlParse` (~22 branches, depth 4): split it into `parse_scheme`, `parse_authority` (bracketed host / port) and `parse_path_query_fragment`.
- `webseed.rs:374-428` manual `new()`+`Default` for `ConnectionLimiter` and `RequestLimit` can be `#[derive(Default)]`. `:451-452,884-885` the base URL is stored twice (`Vec` and `CString`). `:1089-1154` the free-task triple is repeated three times (gone with the rewrite).
- `ip_cache.rs:113-131` `global_addr`/`source_addr` accessors are copies. `:113-992` nearly every method sits in its own `impl` block; merge them. `:908-923` two layers for one unset call. `:372-443` `get_source_address` (depth 5) can use `?` on a `Result`.
- `blocklist.rs:385-429,740-748,949-990,1227-1234` six copies of the "Couldn't read/save {path}: {error}" block can share one `warn_io(path, err)` helper. `:496-652` the parse-address-or-None block appears four times (`parse_addr` helper). `:1302,1344` the folder is scanned twice per load. `:340-345` `AddressRangeMirror` goes with the explicit record decoder.
- `blocklist.rs:925` `ensureLoaded` (~13 branches, depth 4) can be split into `open_bin`, `check_header`, `rebuild_from_source` and `read_records` (pairs with NW-B5/B6).
- Tests: `tests/net_test.rs:350-1818` 14 predicate tests copy the same 20/26-row address tables. Use one shared table with a per-predicate expected column and a `check_predicate` helper, keeping every case. `tests/web_utils_test.rs:43-398` 357 lines of straight-line part checks can be a table. `tests/ip_cache_test.rs:269-545` four near-identical local mediators can be one parameterised mediator. `tests/blocklist_test.rs:92,167,217` triple path construction can be a helper, and `:111-153` 21 asserts can be a table. `tests/web_test.rs:135-171` manual loops can be `for`. Don't drop any case.

## TEST-ONLY candidates

For the final dead-code unit only (user clarification). Evidence: `grep -rnw <name> crates tools --include='*.rs'`, which excludes `//|` comment lines and definition lines and splits test (`src/tests/`, `crates/libtransmission/tests/`) from non-test hits. Script: `bash /private/tmp/claude-501/-Users-amartins-Desktop-1um-rusty-transmission/96768dc3-05a5-40b3-a7a5-4a509df7d704/scratchpad/testonly.sh`. No FFI export (`#[no_mangle]`/`extern "C"`) uses any of these names.

| item | where | production callers | test callers |
|---|---|---|---|
| `tr_urlIsValidTracker` | `web_utils.rs:970` | 0 | `tests/web_utils_test.rs:535` (one `EXPECT_FALSE` line inside `urlIsValid`; only that assertion goes, the test stays) |
| `tr_socket_address::to_compact__4` (sockaddr_storage form) | `net.rs:1031` | 0 | `tests/net_test.rs:171,295` (the `sockaddr_storage` legs of `compact4`/`compact6`) |
| `tr_address::operator_le`, `operator_gt` | `net.rs:449`, `:458` | 0 | 0 (no caller at all) |
| `tr_addressIsIP` | `web_utils.rs:256` | 0 | 0 (no caller at all) |

The haiku tag on `tr_web__Mediator__Default` (`tests/web_test.rs:208`) is rejected: it is a test fixture type, not production code.

## Rejected haiku claims

- net.rs.part1:BUG `net.rs:1173,1175` hash differs from libstdc++ — the hash is only used for in-memory buckets, never persisted or compared across processes (DEV net.023).
- net.rs.part1:BUG `net.rs:1175` `as usize` truncation on 32-bit — targets are 64-bit Linux only (`PLAN.md:22`), and truncation is harmless for a hash anyway.
- net.rs.part1:BUG `net.rs:714,725` alignment of `addr6` reads — libc's `in6_addr` is `#[repr(align(4))]` (`libc-0.2.191/src/unix/mod.rs:257`), so the u32/u16 reads are aligned. The unsafe goes with rewrite 3 anyway.
- net.rs.part1:BUG `net.rs:1102,1106` `wrapping_add` in consts — the values are 4+2 and 16+2. No overflow is possible; style only.
- net.rs.part2:BUG `net.rs:1695` and `:2031` unguarded `TCP_CONGESTION`/`TCP_FASTOPEN` — Linux only (`PLAN.md:22`), and libc defines both on linux_like. Not a runtime bug. A `#[cfg(target_os="linux")]` would only document it.
- net.rs.part2:BUG `net.rs:1695` `strlen+1` narrowed to `socklen_t` — the algorithm name is a short settings string (Linux `TCP_CA_NAME_MAX` 16), so it cannot exceed u32. It goes away with the `&CStr` signature (NW-B1).
- net.rs.part2:BUG `net.rs:1752` log-once race — the flag is an `AtomicBool`, so there is no UB. `createSocket` runs on the session thread only, and the worst case is one duplicate debug log.
- net.rs.part2:BUG `net.rs:2316` missing static assert for Addr6Len — `Addr6Len` is the const 16 and `s6_addr` is `[u8;16]`, so the copy is in bounds. A `const _` assert is a nicety, listed under Simplification.
- net.rs.part1/part2:BUG `net.rs:942,957,2164,2248,1688` — merged into NW-B1 (confirmed), not separate bugs.
- web.rs.part1:BUG `web.rs:654` mediator transmute dangles — `tr_session` declares `web_` before `web_mediator_` (`session.rs:3644-3645`), so Rust drops the web (and joins the curl thread) first and the contract holds. The unsafe is still listed for removal.
- web.rs.part1:BUG `web.rs:812` `join().unwrap()` in the destructor — a panicked curl thread is already fatal: panics inside the `extern "C"` callbacks abort, and upstream would have called `std::terminate`. Re-raising at join is the correct report, not a new bug.
- web.rs.part1:BUG `web.rs:872` Task moved into LinkedList without Pin — `initEasy` (which stores the task address in CURLOPT_PRIVATE/WRITEDATA) runs on tasks already in `queued_tasks_` (`:1923-1931`), and `append` moves nodes, not contents. The address is stable.
- web.rs.part1:BUG `web.rs:888` is_idle race — already ledger UB-web-002. Cited, not duplicated.
- web.rs.part1:BUG `web.rs:925` range wrap / 32-bit — the only producer is webseed (`webseed.rs:1231`), whose `this_chunk>0` invariant gives `last >= first`. Even `this_chunk==0` gives `last+1-first == 0`. 64-bit only.
- web.rs.part1:BUG `web.rs:1098` null data with n_bytes 0 — `shim::slice_from_raw_parts` returns `&[]` for `len == 0` without touching the pointer (`shim/slice.rs:20-25`).
- web.rs.part2:BUG `web.rs:2034` CURLINFO_PRIVATE null — every handle added to the multi went through `initEasy`, which sets CURLOPT_PRIVATE (`:1525`) before `curl_multi_add_handle` (`:1929`).
- web.rs.part2:BUG `web.rs:1340-1342`, `:1844` unchecked `curl_easy_init`/`curl_multi_init` — merged into NW-B2 (confirmed).
- web.rs.part2:BUG `web.rs:1383,2028,2034` `i64` vs `long` on Windows — Linux LP64 only. Same reasoning as ledger UB-web-001 (NOT-A-BUG).
- web.rs.part2:BUG `web.rs:1362,1456` OnceLock unwrap in `extern "C"` — the id is set as the first statement of the curl thread (`:782`), and these callbacks run only inside `curl_multi_perform` on that thread.
- web_utils.rs:BUG `web_utils.rs:720` lowercase offset — ledger NOT-A-BUG UB-web_utils-001 (ASCII-only host, pinned by `p6_ue_regress.rs:77`).
- web_utils.rs:BUG `web_utils.rs:755` `host.len()-1` underflow — the only caller passes a bracketed host built as `remain[0..=pos]` with `]` at `pos >= 1` (`:836-844`), so `len >= 2`.
- webseed.rs:BUG `webseed.rs:1010,1014` UAF of webseed in the session closure — `use_fetched_blocks` runs in the done callback, which `WebMediator::run` delivers on the session thread. There `run_in_session_thread` runs the closure synchronously (`session_thread.rs:567-580`), while the task is not dead and the webseed is alive.
- webseed.rs:BUG `webseed.rs:976,997-1001` block_buf leak — same reasoning: the closure always runs synchronously, so `Box::from_raw` always executes.
- webseed.rs:BUG `webseed.rs:263-265` `n_tasks_` wrapping — `task_started` (`:1202`) and `task_finished` (`:1084`) pair one-to-one per fetch, and every fetch reaches its done callback (completion or the deadline `timeout_task`). Upstream shares the invariant.
- webseed.rs:BUG `webseed.rs:1065` `as u32` — a write-callback chunk is bounded by CURL_MAX_WRITE_SIZE (16 KiB).
- webseed.rs:BUG `webseed.rs:174-176` empty span — spans come from the wishlist and are never empty. Better as a debug assert (Simplification).
- webseed.rs:BUG `webseed.rs:1205,1208,1231` wrapping byte deltas — `file_offset` is always below the file size by construction (`file_piece_map`), and `loc < end` is checked before `request_next_chunk` (`:1131`).
- webseed.rs:BUG `webseed.rs:603-608` stop() leaks tasks — ownership moves to the done callback, which always runs (completion or the deadline timeout, upstream `web.cc:734-741`) and frees dead tasks (`:1086-1089`).
- ip_cache.rs:BUG `ip_cache.rs:618,735` `&self` to `&mut` mediator — the mediator is a different object from the cache, so this is no aliasing of `self`. The real hazard is the stored-pointer derivation, kept as NW-B8.
- blocklist.rs:BUG `blocklist.rs:1002,1067` `as usize` — 64-bit only.
- blocklist.rs:BUG `blocklist.rs:1208` remove before copy — the old `.bin` (the authoritative rules) is untouched when the copy fails, and the in-memory list is unchanged. Only the source copy, used to rebuild a bad `.bin`, is lost.
- blocklist.rs:BUG `blocklist.rs:1367` empty `folder_` — `Blocklists::load` runs in `initImpl` (`session.rs:5156`) before any RPC or API call can reach `update_primary_blocklist`.
- net_test.rs.part1:BUG `tests/net_test.rs:135-271` `offset_from as usize` — a wrong offset still fails the EXPECT. The test-side raw pointers go with NW-B1.
- web_test.rs:BUG `tests/web_test.rs:84` panic waits for the budget — the test still fails (watchdog abort). It only reports later, so no product or test-validity bug.
- ip_cache_test.rs:BUG `tests/ip_cache_test.rs:289` dangling mediator after the closure — the mediator is never dereferenced after the body: `try_shutdown` (`ip_cache.rs:580-606`) and `Drop` (`:554-575`) do not touch `mediator_`.
- ip_cache_test.rs:BUG `tests/ip_cache_test.rs:420` GTEST_SKIP fallthrough — `GTEST_SKIP!` expands to `return` (`shim/gtest.rs:560-564`).

## Module-level observations (missed by the per-file pass)

- **Ownership graph.** Session owns `web_`, `web_mediator_` and `ip_cache_mediator_`. web and ip_cache keep raw `*mut dyn Mediator` with an erased lifetime (`web.rs:654`, `ip_cache.rs:496`). The mediators keep a raw `*mut tr_session`. Webseed keeps raw `tor`, `session_` and `webseed_` and passes tasks as `void*` through web. Every cross-object call is a raw deref under an "as upstream" contract, so the compiler checks none of it. The rewrites replace these with ids or `Arc`s, and the session-owned mediators should become `Arc<dyn Mediator + Send + Sync>` (A04 dependency).
- **Thread-safety.** The curl thread calls into the session through the web mediator: `clamp` (locked), `proxyUrl`/`bind_address_*` (unlocked, NW-B3), `now`, `cookieFile` (config dir is immutable). Webseed `on_data_received` runs on the curl thread and takes the session lock (`webseed.rs:1046-1053`). The `Mediator` trait has no `Send + Sync` bound, so none of this is checked. Adding the bound is the cheapest guard.
- **Funnel accessors.** `shim::OutputIt` and `shim::copy_n` (A13) carry the raw-writer contract into net, web_utils and webseed. Removing `unsafe` there means changing the writer API, not adding more wrappers.
- **Cross-file duplication.** The compact peer codec exists in `net.rs` (socket address) and again in `peer_mgr.rs:4311-4370` (pex). The `tr_strerror(errno)` warning pattern repeats in blocklist, net and ip_cache. Raw `from_sockaddr` callers are in `ip_cache.rs:410` and in A11 modules.
- **Global state.** It is small and acceptable: `net.rs:1749` log-once flag, `web.rs:1222,1234` `LazyLock` curl version checks, and the static MIME table.
- **API shape.** Overload suffixes (`display_name__2`, `to_compact__2/__4`, `new__2((x,))` tuple arguments) and `operator_*` methods leak into callers and tests. Rename them during the rewrites, keeping old names only where the RPC/FFI surface needs them (none in this area).

## Coverage

Finding files read (all of them, in full):
- `docs/audit/files/crates/libtransmission/src/net.rs.part1.md`
- `docs/audit/files/crates/libtransmission/src/net.rs.part2.md`
- `docs/audit/files/crates/libtransmission/src/web.rs.part1.md`
- `docs/audit/files/crates/libtransmission/src/web.rs.part2.md`
- `docs/audit/files/crates/libtransmission/src/web_utils.rs.md`
- `docs/audit/files/crates/libtransmission/src/webseed.rs.md`
- `docs/audit/files/crates/libtransmission/src/ip_cache.rs.md`
- `docs/audit/files/crates/libtransmission/src/blocklist.rs.md`
- `docs/audit/files/crates/libtransmission/src/mime_types.rs.part1.md`
- `docs/audit/files/crates/libtransmission/src/mime_types.rs.part2.md`
- `docs/audit/files/crates/libtransmission/src/tests/net_test.rs.part1.md`
- `docs/audit/files/crates/libtransmission/src/tests/net_test.rs.part2.md`
- `docs/audit/files/crates/libtransmission/src/tests/web_test.rs.md`
- `docs/audit/files/crates/libtransmission/src/tests/web_utils_test.rs.md`
- `docs/audit/files/crates/libtransmission/src/tests/ip_cache_test.rs.md`
- `docs/audit/files/crates/libtransmission/src/tests/blocklist_test.rs.md`

Ledgers swept by grep: `UPSTREAM_BUGS.md` (UB-web-001/002, UB-web_utils-001, UB-ip_cache-001, UB-blocklist-001/002), `DEVIATIONS.md`/`DECISIONS.md` (net, web, web_utils, webseed, ip_cache, blocklist rows), `docs/phase4/U2-memcheck.md` and `miri-list.md` (F-03, F-07, F-08, F-09, N-01, M-06, M-10, M-25), and `review/ledger-bugs.md` (cited ids: UB-web-002, UB-blocklist-002, MIRI-N-01, UB-web-001, UB-web_utils-001, UB-ip_cache-001).
