# BUG-112: the constructor posts the RPC start before `rpc_server_` is stored (design note, worker 109-D112)

Docs only, nothing built or run. Lines are at c9b130bb (A106-J3 head = fdbc0fde + BUG-101 H1). Rust paths are under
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
  daemon goes through tr_sessionInit (daemon.rs), so that reach does not exist. The row is latent: it needs a direct call
  to the public `tr_session::new` / `new_with_rpc_func` with `rpc-enabled` true. No such call exists in `crates/`
  (grep: session.rs:4660 is the only call). The COORD or OWNER should amend BUG-111. This worker does not edit BUG-111
  (rule 2).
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

## 2. The fix form

Option (a), "store the field before the start is posted", and option (b), "split new/start", come to the same code.
`tr_rpc_server::new` posts from inside, so the only way to store first is to build without starting, store, then start.
The chosen shape (b) mirrors the shape that `setSettings` already has (session.rs:5143-5147, DEV rpc_server.266).

rpc_server.rs, `impl tr_rpc_server` at 2632-2640:

```rust
// [deviation: rpc_server.266] BUG-112: the build without the start; tr_session's constructor stores the server before it starts it
pub fn new_unstarted(session_in: *mut tr_session, settings: tr_rpc_server__Settings) -> (Box<Self>, bool) {
    let mut this = Box::new(Self { inner: Inner::new(session_in, tr_getWebClientDir(session_in)) });
//|     load(std::move(settings));
    let want_start = this.load(settings);
    (this, want_start)
}
pub fn new(session_in: *mut tr_session, settings: tr_rpc_server__Settings) -> Box<Self> {
    let (mut this, want_start) = Self::new_unstarted(session_in, settings);
    if want_start {
        this.start();
    }
    this
}
```

(`new` keeps its behaviour for any other user. It has no caller in `crates/` after the change; it is `pub`, so there is
no dead-code warning. Dropping it is the fixer's choice; the note keeps it so the diff stays small.)

session.rs, constructor, the single line 8504 becomes:

```rust
// [deviation: session.640] BUG-112: the server is stored before its start is posted (upstream's member initialiser
// posts start_server from load, rpc-server.cc:1014, before rpc_server_ is assigned, session.cc:2286)
let (rpc_server, want_start) = tr_rpc_server::new_unstarted(this, tr_rpc_server__Settings::new__2(settings_dict));
(*this).rpc_server_ = Some(rpc_server);
if want_start {
    (*this).rpc_server_.as_deref_mut().unwrap().start();
}
#[cfg(test)]
ctor_hooks::after_rpc_server(&(*this).config_dir_);
```

- Unsafe: 0 new blocks. The lines sit inside the existing block that starts at 8483. The `&mut tr_rpc_server` that
  `start()` forms is a borrow of the boxed server (the setSettings shape), not of the whole session.
- The post inside `start()` takes the loop's state lock after the store, so the store happens-before start_server and
  every request it enables.
- Visible order of effects: the same. Upstream's D-side effects (load's log lines "Serving RPC and Web requests on ...",
  "Whitelist enabled", ...) still come before the post. The post is still the last thing the server's construction
  does. Only the field store, which no one can see, moves in front of the post.
- `//|` lines: none move. The constructor's upstream text is the comment block at session.rs:8366-8383 (the
  `rpc_server_{ ... }` initialiser line 8379 stays). rpc_server.rs keeps `//| load(std::move(settings));` inside the
  build. The post's `//|` line (`session->run_in_session_thread(start_server, this);`, 2727) stays in load, as under
  rpc_server.266. The relative order of the upstream statements still changes (assign before the queued start), so
  under D-695 a DEV row is written (section 5). The next free session.6xx number on the A106 branches is 640 (639 =
  H1). The integrator renumbers if it is taken.
- The tr_sessionInit path is unchanged in effect: the empty map gives `want_start == false`, so nothing is posted
  either way.

Rejected forms: storing a half-built server through a raw pointer before `load` (more unsafe); passing a flag into
`tr_rpc_server::new` (changes its signature for every caller); posting the start from the end of the constructor
(moves the start after the timers, a larger order change).

## 3. Test first

New file `crates/libtransmission/src/tests/bug112_regress.rs`, plus one appended line `pub mod bug112_regress;` in
`src/tests/mod.rs` (after 394 `bug101_h1_regress`). It is not translated from upstream: no line format, no ledger row.

Hook `session::ctor_hooks` (`#[cfg(test)]`, next to `bwgroup_hooks` 6833 and `close_hooks` 6862; absent from a non-test
build):

```rust
#[cfg(test)]
pub(crate) mod ctor_hooks {
    use std::sync::{Mutex, PoisonError};
    type Hook = Box<dyn FnOnce() + Send>;
    static HOOKS: Mutex<Vec<(Vec<u8>, Hook)>> = Mutex::new(Vec::new());
    /// Runs `f` once, on the constructing thread, right after the constructor's rpc_server_ step, for the session whose
    /// config dir is `config_dir` (tests run in parallel; the session address is not known yet).
    pub(crate) fn set_after_rpc_server(config_dir: &[u8], f: Hook) { HOOKS.lock().unwrap_or_else(PoisonError::into_inner).push((config_dir.to_vec(), f)); }
    pub(crate) fn after_rpc_server(config_dir: &[u8]) {
        let f = { let mut all = HOOKS.lock().unwrap_or_else(PoisonError::into_inner);
                  all.iter().position(|(k, _)| k == config_dir).map(|i| all.remove(i).1) };
        if let Some(f) = f { f(); } // the registry lock is released before the hook runs
    }
}
```

Hook site:
- In the **test commit** (on the base), line 8504 is split with no behaviour change:
  `let rpc_server = tr_rpc_server::new(..);` (start already posted), then `#[cfg(test)] ctor_hooks::after_rpc_server(..)`,
  then `(*this).rpc_server_ = Some(rpc_server);`. The hook holds D between the post and the store.
- In the **fix commit**, the hook follows the store and the start (section 2).

Test `bug112_session_get_while_constructor_holds_after_rpc_start`:
1. `Sandbox::new()`. Settings = `tr_sessionGetDefaultSettings()` with `rpc-enabled` true, `rpc-port` =
   `rw31d_common::free_port()`, `peer-port` from free_port, port forwarding, DHT and LPD off, message level error
   (the `RpcSession::start` map, rw31d_common.rs:191-205).
2. Register the hook for the sandbox path. On D, the hook:
   - gets the CSRF id: `roundtrip(port, http11("GET","/transmission/rpc",..))`, expecting 409.
     `connect` retries for up to 5 s while S binds.
   - posts `{"method":"session-get","arguments":{"fields":["anti-brute-force-enabled"]}}` with
     `X-Transmission-Session-Id`. `fields` is honoured by rpcimpl.rs:2175, so the first getter is the 1835 one.
   - stores the parsed response (or `None` on EOF or the 10 s read timeout) in an `Arc<Mutex<Option<..>>>`.
3. Call `tr_session::new(sandbox.path(), &settings)` **directly**. This is the only way to have the constructor post
   the start (section 1). tr_sessionInit cannot reach it.
4. Assert: status 200, `"result":"success"`, `arguments["anti-brute-force-enabled"] == false`.
   - On failure: `panic!` **without** closing. S is dead, so `tr_sessionClose` would hang on the close post (BUG-109
     test mode). The session is leaked on that path only.
   - On success: `tr_sessionClose(session, 15)`. Every field the close path unwraps (`announcer_`, `ip_cache_`,
     `web_`, `announcer_udp_`: session.rs:6537-6660) is set by the constructor, so a constructor-only session
     closes. The fixer confirms this on the head run. If it does not close, report it; do not add an init step to the
     test without asking.
5. Hold `shim::gtest::global_state_lock()` only if the fixer finds that `tr_session::new` writes process-global state.
   As far as read here, it does not (tr_sessionInit's log-level write is outside the constructor).

How the base failure shows. BUG-109's test builds keep the re-raise unless a child test sets the cfg(test) abort flag;
this test does not set it.
- S panics in the getter. stderr has `thread '...' panicked at crates/libtransmission/src/session.rs:8048:..:
  called `Option::unwrap()` on a `None` value`.
- S dies holding the request, so the client gets no reply: EOF, or the 10 s read timeout.
- The hook records `None`, the constructor then returns, and the test fails on its assert
  (`no reply to session-get while the constructor held after the RPC start`).
- If the abort flag were on (BUG-109 production form), the base run would instead end in SIGABRT with the BUG-109 line
  and the same panic location. Both count as a base fail.
- Either way, the base run is **container only** (RULEBOOK-OPS "No deliberate crash"; rule 7).

Head: the hook runs after the store and the post, so the request is served: 200, `false`. Pass.

Mutation M1 (container, a one-line patch recorded like C100-M1): the head with the store moved back after `start()`
(i.e. `start()` before `rpc_server_ = Some(..)`) must fail as on the base.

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
| 11 | `tr_rpc_server::new` 8504 (rpc_server.rs:2632-2638) | **posts start_server, at once (no interval)**, only when `rpc-enabled` is in the ctor dict | start_server reads only the registry (2250) and its own Inner. The requests it enables read `rpc_server_` (session.rs:7631-8048 getters and setters, 4437, 5145) | **yes: `rpc_server_`, the only hit (this unit).** Unreachable through tr_sessionInit (section 1) |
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

## 5. Records

PLAN entry: BUG-112 in docs/audit/PLAN-units-bugs.md (this commit, after BUG-111).

DEV row text (fix commit; lines to be filled by the fixer):

> DEV session.640 | crates/libtransmission/src/session.rs, crates/libtransmission/src/rpc_server.rs | session.rs
> <8504-8511>, rpc_server.rs <2632-2645> | p6-fix | libtransmission/session.cc:2286, libtransmission/rpc-server.cc:977,
> libtransmission/rpc-server.cc:1014 | BUG-112 (A106): tr_session's constructor builds the RPC server with
> tr_rpc_server::new_unstarted (load without the start, the build of rpc_server.266), stores it in rpc_server_, and
> only then starts it. Upstream's member initialiser `rpc_server_{ std::make_unique<tr_rpc_server>(..) }` queues
> start_server from load (rpc-server.cc:1014) before the member is assigned, so a request served by S in between reads
> a null rpc_server_. Here that is an `Option::unwrap` panic on S at tr_sessionGetAntiBruteForceEnabled (session.rs:8048);
> session-set writes through the same field. The relative order of the upstream statements changes (assign before
> the queued start, D-695); no `//|` line moves and the D-side log lines keep their order. Unreachable through
> tr_sessionInit, which passes an empty map (session.cc:607, rpc-enabled defaults false, rpc-server.h:63) and starts
> the server from setSettings on S (session.cc:793); reachable only through a direct call of the public constructor
> with rpc-enabled. tr_rpc_server::new keeps its behaviour (new_unstarted + start). 0 new unsafe. Test hook
> session::ctor_hooks (test builds only), test tests::bug112_regress. Record: docs/audit/batches/A106/BUG-112-design.md.

Amend DEV rpc_server.266's caller list: "tr_rpc_server::new, tr_session's constructor (BUG-112, through new_unstarted),
tr_session::setSettings".

## 6. Run plan (container only; heavy slot as named by the COORD; fixer = sonnet)

Commits on the unit branch:
- T: the test, the hook, the split of 8504 (base shape).
- F: the fix.
- R: the records (DEV session.640, amended rpc_server.266, PLAN status).

The repeat runs as a committed in-container script.

```
# base fail: at commit T, in the swa container, plain build
cargo test -p libtransmission --lib tests::bug112_regress -- --nocapture --test-threads=1 \
  > docs/audit/batches/A106/BUG-112-base-fail.log 2>&1; echo rc=$?   # expect rc!=0, panic at session.rs:8048, "no reply to session-get"
# head pass: at commit F
cargo test -p libtransmission --lib tests::bug112_regress -- --nocapture > docs/audit/batches/A106/BUG-112-head.log 2>&1   # rc 0
# mutation M1 (start() before the store, one-line patch BUG-112-M1.patch): expect rc!=0 as on base
# repeat: 20 runs of tests::bug112_regress via a committed script docs/audit/batches/A106/bug112-repeat.sh: 20 of 20 pass
# touched modules: tests::rw31d_web_listener tests::rw18_regress rpc_server:: session:: tests::bug101_h1_regress tests::bug102_regress
# ASan (container, scripts/asan.sh, the test filter only): rc 0 at F
# fmt on the two touched files, scripts/count-unsafe.sh (production unsafe delta 0), devcheck
```

Base fail = T fails (panic line plus the assert, or SIGABRT if the abort flag were on). Head pass = F passes, 20/20
repeats pass, and M1 fails.
