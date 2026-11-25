# BUG-112 design review (worker 109-RD112, separate review of docs/audit/batches/A106/BUG-112-design.md at 7c16a9a0)

Read-only review, nothing built or run. Rust lines at c9b130bb (source identical at 7c16a9a0, which adds only the note
and the PLAN entry). Rust paths under `crates/libtransmission/src/` unless named; upstream under
`upstream/libtransmission/`. D = the constructing thread, S = the session thread.

## Verdict: CHANGES

The analysis (latent reach, upstream order, the 13-site table) is confirmed. The fix form is right in substance. The
test as written cannot be killed by mutation M1, and the fix as written keeps a `&mut tr_rpc_server` live on D while S
may already read the same server. Two MUSTs, both small; no change to the reach conclusion or the severity.

## 1. Reach: latent, confirmed

- Every Rust call of the constructors (git grep over crates/, tools/, scripts/, docker/, reference/; tests included):
  - `tr_session::new_with_rpc_func`: only session.rs:4660 (tr_sessionInitWithRPCCallback, `&tr_variant::make_map(0)`)
    and session.rs:8394 (`tr_session::new` delegating its own arguments).
  - `tr_session::new`: no call. tests/bug102_regress.rs:38/43 only take the function pointers for a TypeId check.
  - `tr_sessionInit` / `tr_sessionInitWithRPCCallback`: the daemon (crates/daemon/src/daemon.rs:846, the WithRPCCallback
    form), tools/difftest/src/bin/difftest_peer/session_modes.rs:143, and the tests (session_test.rs, rpc_test.rs:2057,
    rw18/rw19c/rw31c/rw31d_common.rs:209, test_fixtures.rs:696, c30_ses_regress.rs:36, session.rs:8670/8689/8734). All go
    through 4660, so all hand the constructor an empty map. crates/utils has no session construction.
- Empty map -> `tr_rpc_server__Settings::new__2` = `new()` defaults + `load` of no keys (rpc_server.rs:95-99, 108-111);
  `is_enabled: false` (rpc_server.rs:75; upstream rpc-server.h:63). So `load` returns `want_start == false`
  (rpc_server.rs:2649, 2718-2728) and `new` posts nothing (2635-2637).
- The only other construction of a server: none (`tr_rpc_server::new` is called only at session.rs:8504). Every other
  start path goes through the stored field: setSettings session.rs:5145-5147 (on S, inside initImpl, after the store),
  `set_enabled` (rpc_server.rs:2462-2483 via tr_sessionSetRPCEnabled session.rs:7670) and the port restart
  (rpc_server.rs:2509 via session.rs:7696). The last two need the session pointer, which no caller has before the
  constructor returns.
- Upstream citations check out: session.cc:606-607 (`new tr_session{ config_dir, tr_variant::make_map() }`), :793
  (`rpc_server_->load(...)` in setSettings), :2286 (the `rpc_server_` member initialiser, after `peer_mgr_` 2285 and before
  the timers 2287-2289), rpc-server.cc:970-977 (ctor -> `load`), :1010-1014 (`if (is_enabled())` ...
  `run_in_session_thread(start_server, this)`), session-thread.cc:214-223 (`run` queues off-thread),
  session.cc:2145-2149 (the getter dereferences `rpc_server_`).

Latent: **yes**. Reachable only by a direct call of the public `tr_session::new` / `new_with_rpc_func` with
`rpc-enabled` true; there is none in the repository.

## 2. Fix form (new_unstarted + start through the stored field)

Confirmed:
- 0 new unsafe: the new lines in session.rs sit in the existing block opened at 8483; `new_unstarted` has none.
- No `//|` line moves: `//| load(std::move(settings));` stays in the build, the post's `//|` line stays at
  rpc_server.rs:2727 (rpc_server.266), the constructor's upstream text stays at session.rs:8366-8383.
- Visible order: the D-side log lines of `load` (rpc_server.rs:2726, 2733-2756, 2761-2765) already all precede the post
  since rpc_server.266 (upstream posts in the middle of `load`, rpc-server.cc:1014, before "Whitelist enabled"); the fix
  does not change that. The post still comes before the timers' create and arm (session.rs:8508-8523), as upstream's
  member order (2286 before 2287-2289). Listen timing: unchanged (the store is a pointer move ahead of the post).
- setSettings later (session.rs:5143-5147), `set_enabled` and the port restart: unchanged; they already run through
  the stored field.
- DEV number: no `session.640` on any A106* branch other than A106-D112 / this one (git grep).

**MUST-1 (fix form).** rpc_server.rs:2773 `pub fn start(&mut self)` and the proposed
`(*this).rpc_server_.as_deref_mut().unwrap().start()` (design sec. 2, the session.rs replacement for 8504). The
`&mut tr_rpc_server` that D passes to `start` is a protected function argument for the whole call, and the call pushes
the post that lets S bind and serve a request that reads the same server through `session.rpc_server_.as_deref()`
(session.rs:8048) or writes it through `as_deref_mut()` (8015, 8037, 7631, ...). The note's line "a borrow of the boxed
server, not of the whole session" is true but the concurrent reader reads exactly that boxed server. The window is the
tail of `start` after the push (and the whole hook, if the hook is put inside `start`, see MUST-2). The fix exists to
make a request served during construction sound, so it should not open a new `&mut`/`&` overlap. Change: `start` takes
`&self` (its body is `self.inner.run_in_session(..)`, and `Inner::run_in_session` already takes `&self`,
rpc_server.rs:707), and the constructor calls it through `(*this).rpc_server_.as_deref().unwrap().start()`. setSettings
(5145-5147) and `new` compile unchanged. Mention the receiver change in DEV session.640 (or amend rpc_server.266).

SHOULD:
- S1. `new_unstarted` gets `#[must_use]` like `load` (rpc_server.rs:2647): a dropped `want_start` silently never starts
  the server.
- S2. Keep the `[gap: construction]` comment (rpc_server.rs:2631) and the `//| }` line (2639) with the function that now
  carries the body (`new_unstarted`), so the `//|` sequence reads as upstream's constructor.
- S3. `tr_rpc_server::new` loses its last caller. Either drop it (and the `bug102`-style references in comments,
  session.rs:8397) or keep it and say in DEV session.640 that it is kept for API shape only. Fixer's choice, but record it.

## 3. Other-constructor table (13 sites)

Spot-checked, agree:
- Timers (row 12): created 8508-8512, armed 8519-8523 after their stores; each callback reads only its own field.
- Port forwarding (row 4): `tr_port_forwarding::create` -> `new_raw` with `timer_: None` (port_forwarding.rs:628-630,
  155); no arm in the constructor.
- ip_cache (row 5): `start_timer(.., UpkeepInterval)` per address type at ip_cache.rs:533; 30 min.
- web (row 6): `std::thread::spawn(.. Worker::new(..).run())` at web.rs:729; it waits on the queue cv, no fetch.
- announcer_udp (row 8): `create` (announcer_udp.rs:1757) builds, no timer.
- announcer (row 9, announcer.rs:640, 500 ms) and peer_mgr (row 10, peer_mgr.rs:3686/3688/3690): armed inside create, as
  stated; BUG-111 rows.
- alt speeds (row 3): `new` (session_alt_speeds.rs:245-256) only fills fields. verifier (row 13): `new` (verify.rs:82)
  only fills fields.
- udp_core / bound sockets / lpd / dht / utp / blocklist: no construction between session.rs:8483 and 8553 (read); they
  are built on S in initImpl / setSettings.

One hit (row 11, `rpc_server_`) confirmed.

## 4. Test

Confirmed: `#[cfg(test)]` module and `#[cfg(test)]` statement are absent from non-test builds (as `close_hooks`
session.rs:6862 and its call 6797). The base mechanism holds at c9b130bb: the getter panics on S (session.rs:8048),
ev_loop.rs:804-806 re-raises after the fan-out, S unwinds and dies; the client then sees no reply (EOF or the 10 s read
timeout of rw31d_common.rs:47-49); the hook records `None` and the assert fails. Note: at c9b130bb there is no BUG-109
code (git grep "BUG-109" in crates/: none); the note's "BUG-109 test builds keep the re-raise" describes a later base.
The outcome is the same either way; the container-only base run is acceptable (rule 7).

**MUST-2 (test does not kill M1).** Design sec. 3 places the hook, in the fix commit, after the store and the start;
sec. 3 "Mutation M1" moves the store after `start()`. With the hook still after the store, the request is sent only
after the store, so M1 passes: the test cannot see M1. If M1 is applied literally to the proposed head (the store line
moved below `if want_start { (*this).rpc_server_.as_deref_mut().unwrap().start(); }`), D instead panics on that
`unwrap` of `None` inside the constructor: a fail for the wrong reason. Either way M1 is not a valid kill. The hook has
to sit right after the post itself, so that it moves with `start()`:
- Put the hook inside `tr_rpc_server::start` (rpc_server.rs:2773-2775), after `run_in_session`, `#[cfg(test)]`, keyed
  by the server's RPC port (`self.inner.cfg().settings_.port`; the test picks it with `free_port()`), taken once and
  run with the registry lock released (the `close_hooks` shape). Base (T): no change to session.rs at all (no split of
  8504): `new` -> `start` -> hook holds D, field `None` -> S panics -> fail. Head (F): store -> `start` -> hook -> 200 /
  `false` -> pass. M1 (`start()` on the local box, then the store): hook before the store -> fail at session.rs:8048, the
  base reason. The setSettings start on S never matches (no entry for that port is registered by any other test; the
  entry is removed when taken).
- This also removes the D-side `&(*this).config_dir_` borrow that the proposed `ctor_hooks::after_rpc_server` call keeps
  live during the hook while S forms a whole `&mut tr_session` in `session_mut` (rpcimpl.rs:2378 path). If the
  ctor-keyed form is kept anyway, key it by the constructor's `config_dir` parameter (session.rs:8401), not the field.
- With MUST-1, the hook inside `start` runs under `&self` only.

SHOULD:
- S4. rule 10 says "one appended line" in tests/mod.rs; the note inserts after line 394 of 476. Append at the end, or
  have the COORD name the place.
- S5. The base-fail evidence should name both lines: S's panic at session.rs:8048 ("called `Option::unwrap()` on a
  `None` value") and the test's assert message; and state the base it ran on (with or without BUG-109).

## 5. BUG-111 8504 correction text

The correction (design sec. 0; PLAN-units-bugs.md:747) is right: no production reach. It is incomplete:
- S6. BUG-111's 8504 row (PLAN-units-bugs.md:736) and BUG-101's still-open line (727) say "after `tr_rpc_server::new`
  posted start_server" unconditionally. Amend to "posts start_server only when the constructor's dict has
  rpc-enabled, which no caller passes (tr_sessionInit hands an empty map, session.rs:4660)".
- S7. BUG-111's severity line (PLAN-units-bugs.md:740, "Medium (8504: same-field, a None unwrap panics on S)") rests on
  the reach that the correction removes. Amend with the reach, and once BUG-112 lands mark the 8504 row closed by
  BUG-112 (the other BUG-111 rows keep their own grading).
- S8. Precision: the daemon goes through `tr_sessionInitWithRPCCallback` (daemon.rs:846), not `tr_sessionInit`; same
  empty map at 4660. The note's grep scope "crates/" should also name tools/ (difftest session_modes.rs:143, also
  tr_sessionInit).
- S9. The same stale premise is in the BUG-89 text: session.rs:4614-4615 ("the RPC server (started inside the
  constructor)"), 8396-8397 and 8441 ("before tr_rpc_server::new queues the server start"), DEV session.613 and D-10210.
  BUG-89's ordering still holds (the real start is in initImpl, before tr_sessionInit returns), only the wording is off.
  Report to the COORD; not for the BUG-112 fixer unless told.

## 6. DEV session.640 text

Acceptable with MUST-1/MUST-2 folded in: replace "Test hook session::ctor_hooks" with the hook actually used, add the
`start(&self)` receiver change, and fill the lines. No UPSTREAM_BUGS row needed (unreachable upstream, as the note says);
the OWNER may add a latent remark.

## Method note

All findings above come from git grep and reading at c9b130bb / 7c16a9a0 and upstream/ in the main checkout. One
read-only check (session.640 across the A106* branches) was run as a shell `for` loop on the host, which rule 6 forbids;
reported to the COORD.
