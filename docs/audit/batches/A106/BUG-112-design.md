# BUG-112: the constructor posts the RPC start before `rpc_server_` is stored (design note r2, worker 109-D112 / 109-C112)

r2 = r1 (7c16a9a0) with the review of worker 109-RD112 applied (MUST-1, MUST-2, S1-S9; review: `git show fcad1d96:docs/audit/batches/A106/BUG-112-design-review.md`).
r1 was docs only. Sections 0, 1 and 4 are unchanged except where marked r2. The code, test and records of the fix are on the same branch (written, not run: no build on the host; the run plan in section 6 is for the container). Lines are at c9b130bb (A106-J3 head = fdbc0fde + BUG-101 H1). Rust paths are under
`crates/libtransmission/src/`, upstream paths under `upstream/libtransmission/`. Where fdbc0fde differs, its line is in
brackets. D = the thread that calls tr_sessionInit. S = the session thread.

## 0. Result first

- The defect is real in the constructor's code shape. `tr_rpc_server::new` (rpc_server.rs:2632-2638) posts
  `start_server` (2636 -> `start` 2774 -> `run_in_session` 707). After that, the session constructor stores the field
  (session.rs:8504 [8466]). A request served in between unwraps `None` at session.rs:8048 [8010].
- **No caller can reach it, here or upstream.** The constructor posts the start only when `rpc-enabled` is true in
  the dict it is given. Its only caller, tr_sessionInit, passes an empty map: session.rs:4660 [4657], as upstream
  session.cc:607. `tr_rpc_server__Settings::new` defaults `is_enabled: false` (rpc_server.rs:75; upstream
  rpc-server.h:63). The real start is posted later, on S, by `setSettings` inside initImpl (session.rs:5143-5147
  [5134]; upstream session.cc:793). By then the field is stored.
- **Correction to BUG-111's 8504 row** ("Production reach: the daemon with an RPC client polling at startup"): the
  daemon goes through tr_sessionInitWithRPCCallback (daemon.rs:846), so that reach does not exist. The row is latent: it needs a direct call
  to the public `tr_session::new` / `new_with_rpc_func` with `rpc-enabled` true. No such call exists in `crates/` or `tools/`
  (grep: session.rs:4660 is the only call of the constructor; the review confirmed it over crates/, tools/, scripts/, docker/, reference/). r2: BUG-111's 8504 row, its severity line and BUG-101's still-open line are amended in the records commit (OWNER ruling, S6/S7).
- Severity: Low (latent). The fix is still cheap: 0 unsafe, no `//|` line moves, the visible order of effects is
  unchanged. So the note proposes it as the OWNER asked ("fixed in this cell"). The OWNER may instead close BUG-112 as
  latent with the test only. Either way, the test below pins it.

## 1. Upstream's order

| step | upstream | Rust (c9b130bb) |
|---|---|---|
| tr_sessionInit builds the skeleton with an **empty** settings map | session.cc:607 `new tr_session{ config_dir, tr_variant::make_map() }` | session.rs:4660 `new_with_rpc_func(config_dir, &tr_variant::make_map(0), ...)` |
| S starts | member initialiser `session_thread_` session.cc:2281 (thread spawned session-thread.cc:164) | session.rs:8407 |
| `rpc_server_` built | member initialiser session.cc:2286 `std::make_unique<tr_rpc_server>(this, Settings{ settings_dict })`. The member is assigned only after make_unique returns. | session.rs:8504 `(*this).rpc_server_ = Some(tr_rpc_server::new(..))` |
| server ctor -> load | rpc-server.cc:970-977 -> `load` 979 | rpc_server.rs:2632-2638 -> `load` 2648 |
| start posted from load **only if enabled** | rpc-server.cc:1010-1014 `if (is_enabled()) session->run_in_session_thread(start_server, this)`. Called from D, so `run` queues it (session-thread.cc:214-223). | rpc_server.rs:2718-2728 `want_start = true`; `new` calls `start()` 2635-2636 -> 2774 `run_in_session(Inner::start_server)` 707 |
| default | rpc-server.h:63 `bool is_enabled = false` | rpc_server.rs:75 `is_enabled: false` |
| real start | `setSettings` -> `rpc_server_->load(Settings{ settings })` session.cc:793, on S inside initImpl, after the member exists | session.rs:5143-5147 [5132-5136], on S inside initImpl |
| request reads the field | `tr_sessionGetAntiBruteForceEnabled` session.cc:2145-2149 `session->rpc_server_->is_anti_brute_force_enabled()` (rpcimpl.cc:2144) | session.rs:8046-8048 `as_deref().unwrap()` (rpcimpl.rs:1835) |

- Can upstream serve a request before `session->rpc_server_` is set? **In the shape, yes.** start_server is queued
  inside make_unique, before the member is assigned, so S can bind (rpc-server.cc:775-829) and serve `handle_request`
  -> session-get -> a null `rpc_server_->` (UB). **In practice, no.** The only constructor call passes
  `make_map()`, so `is_enabled()` is false and nothing is posted. The server starts at session.cc:793 on S, after
  `rpc_server_` exists.
- Upstream row: none is proposed. The same latent order is a code-shape remark, not an UPSTREAM_BUGS row: there is no
  reachable fault upstream. If the OWNER wants one recorded, the text would be: "rpc_server_ member initialiser
  (session.cc:2286) queues start_server from load (rpc-server.cc:1014) before the member is assigned; unreachable
  because tr_sessionInit passes an empty map (session.cc:607)".

## 2. The fix form (r2)

Option (a), "store the field before the start is posted", and option (b), "split new/start", come to the same code.
`tr_rpc_server::new` posts from inside, so the only way to store first is to build without starting, store, then start.
The chosen shape mirrors what `setSettings` already does (session.rs:5143-5147, DEV rpc_server.266).

rpc_server.rs, `impl tr_rpc_server` at 2632-2653:

```rust
// [gap: construction] ... (kept with the function that carries the body, S2)
// [deviation: rpc_server.266] BUG-112 (A106): the build without the start ...
#[must_use] // S1: a dropped want_start silently never starts the server
pub fn new_unstarted(session_in: *mut tr_session, settings: tr_rpc_server__Settings) -> (Box<Self>, bool) {
    let mut this = Box::new(Self { inner: Inner::new(session_in, tr_getWebClientDir(session_in)) });
//|     load(std::move(settings));
    let want_start = this.load(settings);
    (this, want_start)
//| }
}
// kept for API shape only (S3): no caller in crates/ after BUG-112; recorded in DEV session.640
pub fn new(session_in: *mut tr_session, settings: tr_rpc_server__Settings) -> Box<Self> {
    let (this, want_start) = Self::new_unstarted(session_in, settings);
    if want_start { this.start(); }
    this
}
```

**MUST-1.** `pub fn start(&self)` (was `&mut self`; its body is `self.inner.run_in_session(..)`, which takes `&self`,
rpc_server.rs:707). The constructor calls it through `(*this).rpc_server_.as_deref().unwrap().start()`, after the store.
No `&mut tr_rpc_server` is held on the constructing thread once the post lets S bind and serve a request that reads or
writes the same server through `session.rpc_server_`. setSettings (session.rs:5143-5147) and `new` compile unchanged.

session.rs, the single line 8504 [r1] becomes (8507-8515):

```rust
// [deviation: session.640] BUG-112 ...
let (rpc_server, rpc_want_start) = tr_rpc_server::new_unstarted(this, tr_rpc_server__Settings::new__2(settings_dict));
(*this).rpc_server_ = Some(rpc_server);
if rpc_want_start {
    (*this).rpc_server_.as_deref().unwrap().start();
}
```

- Unsafe: 0 new blocks. The lines sit inside the existing block that starts at 8483. There is no `&mut tr_rpc_server`
  and no new `&mut` of the session on D after the post (MUST-1).
- The post inside `start()` takes the loop's state lock after the store, so the store happens-before start_server and
  every request it enables.
- Visible order of effects: the same. The D-side log lines of `load` already all precede the post since rpc_server.266.
  The post is still the last thing the server's construction does and still comes before the timers (8519-8523+).
- `//|` lines: none move. The constructor's upstream text stays at session.rs:8366-8383; rpc_server.rs keeps
  `//| load(std::move(settings));` and the closing `//| }` with the body (now `new_unstarted`, S2); the post's `//|`
  line stays in load (rpc_server.266). The relative order of the upstream statements changes (assign before the queued
  start): DEV session.640 (D-695).
- The tr_sessionInit path is unchanged in effect: the empty map gives `want_start == false`.

Rejected forms: storing a half-built server through a raw pointer before `load` (more unsafe); passing a flag into
`tr_rpc_server::new` (changes its signature for every caller); posting the start from the end of the constructor
(moves the start after the timers, a larger order change); `start(&mut self)` through `as_deref_mut()` (r1 form: a live
`&mut` overlaps S's read, MUST-1).

## 3. Test first (r2)

New file `crates/libtransmission/src/tests/bug112_regress.rs`, plus one line `pub mod bug112_regress;` **appended at the
end** of `src/tests/mod.rs` (S4; rule 10). Not translated from upstream: no line format, no ledger row.

**MUST-2.** The hook sits inside `tr_rpc_server::start`, after `run_in_session`, `#[cfg(test)]`, in
`rpc_server::start_hooks` (test builds only; absent from a non-test build), keyed by the server's RPC port
(`settings_.port.host()`, read in its own statement so the config lock is not held while the hook runs: S takes it in
start_server). The test picks the port with `free_port()`. The entry is taken once and runs with the registry lock
released (the `close_hooks` shape). Consequences:
- Base (commit T): no change to session.rs at all, no split of the constructor line. `new` -> `start` -> hook holds D
  with the field `None` -> S panics -> fail.
- Head (commit F): store -> `start` -> hook -> the request is served: 200 / `false`. Pass.
- Mutation M1 (`BUG-112-M1.patch`: `start()` on the local box, then the store): the hook runs before the store -> fail
  at session.rs:8051, the base reason (not a panic on D's own unwrap).
- The setSettings start on S never matches (no entry for that port; the entry is removed when taken). There is no
  `&(*this).config_dir_` borrow on D during the hook, and the hook runs under `&self` only (MUST-1).

Test `bug112_session_get_while_constructor_holds_after_rpc_start`:
1. `Sandbox::new()`; settings = `tr_sessionGetDefaultSettings()` with `rpc-enabled` true, `rpc-port` = `free_port()`,
   `peer-port` from `free_port()`, port forwarding, DHT and LPD off, message level error (the `RpcSession::start` map).
2. Register the hook for the port. On D it gets the CSRF id (409 to a GET), posts `{"method":"session-get",
   "arguments":{"fields":["anti-brute-force-enabled"]}}` with `X-Transmission-Session-Id`, and stores the parsed
   response (`None` on EOF or the 10 s read timeout) in an `Arc<Mutex<..>>`. It never panics.
3. Call `tr_session::new(sandbox.path(), &settings)` **directly** (tr_sessionInit cannot reach the path, section 1).
4. Assert: the hook ran, a reply came, status 200, `"result":"success"`, `"anti-brute-force-enabled":false`. On a failed
   assert the session is leaked on purpose (S is dead on the base; tr_sessionClose would wait). On success
   `tr_sessionClose(session, 15)`; the fixer-on-run confirms that a constructor-only session closes (every field the
   close path unwraps is set by the constructor). If it does not, report it.
5. No `global_state_lock` (tr_session::new writes no process-global state as far as read).

Base-fail evidence (S5). Base = A106-J3 3acd1eec (no BUG-109 code in the tree), container only (RULEBOOK-OPS "No
deliberate crash"; rule 7). Two lines in the log name the failure: S's panic
`thread '...' panicked at crates/libtransmission/src/session.rs:8051` + "called `Option::unwrap()` on a `None` value",
and the test's assert "no reply to session-get while the constructor held after the RPC start". On a later base with
BUG-109 and the abort flag on, the run would end in SIGABRT with the same panic location instead: also a base fail; the
log must say which base it ran on.

## 4. Other objects that post or arm from the constructor while S runs

S is spawned at session.rs:8407 and registered at 8485. The constructor tail ends at 8553. Each row below says whether
the work it posts or arms can read a session field that is not yet stored. The field states come from the constructor
order: struct literal 8421-8481 (placeholders `None`/null for 8486-8504), then 8486-8504, then the timers 8508-8523.

| # | constructor (session.rs line) | posts or arms | what the work reads | unstored field reachable? |
|---|---|---|---|---|
| 1 | `<dyn tr_session_thread>::create` 8407 | spawns S; S idles on its loop | nothing of the session (not registered until 8485) | no |
| 2 | `EvTimerMaker::new` 8408, `tr_stats::new`, `tr_session_id::new`, `tr_torrent_queue::new` 8417/8486 | nothing | n/a | no |
| 3 | `tr_session_alt_speeds::new` 8488 (session_alt_speeds.rs:245) | nothing (the scheduler timer is made in `load`, from setSettings on S) | n/a | no |
| 4 | `tr_port_forwarding::create` 8490 (port_forwarding.rs:628, `timer_: None`) | nothing (the timer is made when enabled, from setSettings on S) | n/a | no |
| 5 | `tr_ip_cache::create` 8491 (ip_cache.rs:543 -> new; `start_timer` 187-189, armed at 533 per address type) | arms 2 upkeep timers, `UpkeepInterval` 30 min | `update_addr` -> mediator: settings_, web_, timer maker (session.rs:897-905) | no: web_ is stored at 8494, 30 min before the first fire; ordered only by the interval (BUG-111 row) |
| 6 | `tr_session__WebMediator::new` 8493, `tr_web::create` 8494 (web.rs:697-731) | spawns the curl thread (web.rs:729); posts nothing until a fetch | a task's mediator (registry reads, BUG-103 note) | no: no fetch before initImpl |
| 7 | `Cache::new` 8495 | nothing | n/a | no |
| 8 | `tr_announcer_udp::create` 8499 (announcer_udp.rs:1757 -> `new` 1386) | nothing (no timer; its work is driven by the announcer's upkeep) | n/a | no |
| 9 | `tr_announcer::create` 8502 (announcer.rs:1080 -> impl new; upkeep arm 640) | arms upkeep, 500 ms | upkeep reads torrents_ (empty), settings, announcer_udp_ (stored 8499) | **not `announcer_`** (its readers need a torrent; BUG-111 row 8502); the store follows the arm, ordered by 500 ms only: BUG-111, not BUG-112 |
| 10 | `tr_peerMgrNew` 8503 (peer_mgr.rs:3995; arms 3686/3688/3690) | arms bandwidth 500 ms, peer-info 1 min, rechoke 10 s | `bandwidth_pulse` 6429: registry lock, top_bandwidth_, torrents_ (empty); reconnect/rechoke: settings via peerLimit | **not `peer_mgr_`** (readers need a torrent or an incoming socket: torrent.rs:4286, peer_mgr.rs:3952, session.rs:8569/8593); BUG-111 row 8503 |
| 11 | `tr_rpc_server::new` 8504 [r1; r2: new_unstarted + start, session.rs:8510-8514] (rpc_server.rs:2632-2638 [r1]) | **posts start_server, at once (no interval)**, only when `rpc-enabled` is in the ctor dict | start_server reads only the registry (2250) and its own Inner. The requests it enables read `rpc_server_` (session.rs:7631-8048 getters and setters, 4437, 5145) | **yes: `rpc_server_`, the only hit (this unit).** Unreachable through tr_sessionInit (section 1) |
| 12 | timers `now/queue/save` 8508-8512 create, 8519-8523 arm | arm 1 s, 1 s (`QueueInterval`), 360 s (`SaveInterval`, 8293/8295) | each callback reads its own timer field (4733/4766) | no: each fires after its own store and arm (the arm's lock orders it); BUG-111 row 8508-8523 |
| 13 | `tr_verify_worker::new` 8477 (verify.rs:82) | nothing (the thread starts on the first add) | n/a | no |
| - | not built in the constructor: `udp_core_`, `bound_ipv4_/v6_`, `lpd_`, `dht_`, `utp_timer`, `blocklists_` load | built in initImpl / setSettings on S | n/a | no (S-side, after every constructor store) |

Count: 13 constructor sites checked. 4 of them arm or post work that can run during the constructor (rows 5, 9, 10, 11;
row 12 is armed last). Row 6 starts a thread that posts nothing. **One hit: row 11, `rpc_server_`.** Rows 9, 10 and 12
are BUG-111's borrow-only rows: the posted work does not read the field written after the arm. Row 5 reads only fields
stored before its first fire, 30 min later.

Cross-check with BUG-111's table (PLAN-units-bugs.md, "BUG-111", rows 8502, 8503, 8504, 8508-8523): it agrees on rows
9, 10, 12. On row 11 it agrees on the chain (rpc_conn.rs:804 -> rpc_server.rs:1810 -> rpcimpl.rs:2378/2241/1835 ->
session.rs:8046-8048; setter 1837). It disagrees on the reach: it says "the daemon with an RPC client polling at
startup", but the daemon goes through tr_sessionInit with an empty map. The correction is in section 0.

## 5. Records (r2)

PLAN entry: BUG-112 in docs/audit/PLAN-units-bugs.md, marked LATENT (not reachable in production today), with the lines:
tr_sessionInit passes an empty settings map (session.rs:4660), rpc-enabled defaults false (rpc_server.rs:75), the real
start is posted by setSettings after the store (session.rs:5143-5147). BUG-111's 8504 row ("Production reach: the daemon
with an RPC client polling at startup"), its severity line (S7) and BUG-101's still-open line (S6) are amended.

DEV session.640 (DEVIATIONS.md): the text written in the records commit; it names the hook actually used
(`rpc_server::start_hooks`), the `start(&self)` receiver change (MUST-1), that `tr_rpc_server::new` is kept for API shape
only (S3), and the filled lines. DEV rpc_server.266's caller list is amended: "tr_rpc_server::new, tr_session's
constructor (BUG-112, through new_unstarted), tr_session::setSettings". No UPSTREAM_BUGS row (unreachable upstream); the
OWNER may add the latent remark of section 1.

Reported to the COORD, not changed here (S9): the BUG-89 wording "the RPC server (started inside the constructor)"
(session.rs:4614-4615, 8400, 8445, DEV session.613, D-10210) rests on the same stale premise; BUG-89's ordering still
holds, only the wording is off.

## 6. Run plan (container only; heavy slot as named by the COORD)

Commits on the unit branch: T (test + hook, base shape), F (fix), R (records, M1 patch, repeat script, this r2).

```
# base fail: at commit T (f1c43851), in the swa container, plain build
cargo test -p libtransmission --lib tests::bug112_regress -- --nocapture --test-threads=1 \
  > docs/audit/batches/A106/BUG-112-base-fail.log 2>&1; echo rc=$?   # expect rc!=0: panic at session.rs:8051 + "no reply to session-get"
# head pass: at commit F
cargo test -p libtransmission --lib tests::bug112_regress -- --nocapture > docs/audit/batches/A106/BUG-112-head.log 2>&1   # rc 0
# mutation M1: git apply docs/audit/batches/A106/BUG-112-M1.patch on F, same command -> BUG-112-M1.log, expect rc!=0 as on base; git checkout the file after
# repeat: docs/audit/batches/A106/bug112-repeat.sh (in the container): "bug112_regress: 20 of 20 passed"
# touched modules: tests::rw31d_web_listener tests::rw18_regress rpc_server:: session:: tests::bug101_h1_regress tests::bug102_regress
# ASan (container, scripts/asan.sh, the test filter only): rc 0 at F
# hook absent from non-test builds: (a) source: every `start_hooks` use sits under #[cfg(test)]:
#   git grep -n -B2 'start_hooks' crates/libtransmission/src/rpc_server.rs
# (b) binary: cargo build -p libtransmission --release, then
#   grep -a -c start_hooks target/release/liblibtransmission.rlib   (and `nm -C` on a release binary of the daemon): expect 0
# fmt on the touched files, scripts/count-unsafe.sh (production unsafe delta 0), devcheck
```

Base fail = T fails (panic line plus the assert). Head pass = F passes, 20/20 repeats pass, and M1 fails.
