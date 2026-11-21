# RW-31d design review 2 (note r2, `RW-31d-design.md` at 2c5551fd)

Reviewer: worker 93-12 (opus) for COORD 93. Independent re-review, read-only. Inputs read:
- the note r2, review 1 (b645c94c);
- DECISIONS D-647, D-695, D-697, D-19029, D-19041, D-19045, D-19047, and RULEBOOK-OPS lines 15 and 68-72;
- C90-T: 582a0c62 (phase-1 notes, inventory), d192be41 (BUG-90), and the uncommitted `crates/libtransmission/build.rs` plus the W22 `cfg_attr` in the C90-T worktree;
- at 1c022e10: rpc_server.rs 560-670 and 2835-2910, timer_ev.rs 720-750, session.rs 6661-6670, rpcimpl.rs 34/206-214/1418-1426/2216-2226, torrent_ctor.rs 519-537, variant.rs 1057-1089, and the rpc_test.rs call sites;
- libevent http.c 2194-2212 and 4430-4443, evutil.c 1236-1248 and 1385-1440.

No build was run.

OWNER rulings applied:
- BUG-90: only the inserted text in 409/421 bodies is escaped; the fixed markup follows the reference.
- W22 is marked `cfg_attr(rw31d_evhttp, ignore)` and the cfg is emitted by build.rs. Phase 2 removes only the emit line.

## Verdict: ACCEPT WITH CHANGES

r2 answers all ten items of review 1 in substance. The phase-1 results are mapped correctly. The design is close to codeable.

Seven required changes remain:
- one would break an rw23 test that must pass "unmodified" (R2-1);
- one is a RULEBOOK gap: cross-track file edits need a named OWNER ruling (R2-2);
- five are precision or alignment fixes (R2-3 to R2-7).

None needs a new design direction.

## (a) Review-1 items 1-10: answered, or only listed?

| Item | Status | Evidence / remaining gap |
|---|---|---|
| 1 parser | answered | httparse dropped. 1.2 A ports the line reader, the request line, headers with continuation, body length, chunk and trailer readers, line by line. Errors surface per line, and P08 is handled without a half-close. P02, P04, P08, P11 and P18 are named acceptance tests. |
| 2 missing behaviours | answered | Items 5, 7, 9 and 10. Item 5 matches http.c 2194-2212 exactly (POST, PUT, PATCH, GET, DELETE, OPTIONS and CONNECT read a body; TRACE, HEAD and default do not). Item 7 sends 501 only after the body. |
| 3 ReplyToken | **partly** | Names and the weak count are right: a fresh `SessionWeak` gives `Rc::weak_count == 2` (rpc_server.rs:2856-2862). But the token gains `conn` and `seq`, and `reply_token()` is called with **no arguments** by all three rw23 tests (2849, 2858, 2867-2872). The note does not say where `conn`/`seq` come from. If `reply_token` takes them, the tests no longer compile unmodified. See R2-1. The seams list (1.1, end) is complete. |
| 4 white-box tests | answered | All five are in 5.1, each with a replacement assertion; `construction_starts_nothing` (2836) is included. |
| 5 D-19045 own unit | answered | RW-31d-U: one atomic commit, a site list, and the `Rw23*` tests untouched. The file count of ten is correct: `git grep -l tr_rpc_request_exec` at 1c022e10 lists exactly ten test files. The rpc_test sites at 558/658/746 use `mpsc::Sender<tr_variant>`. `tr_variant` is `Send` (`Val` holds only owned data and `&'static [u8]`), so those sites need no edit; the note says this for 558. **But** the step-1 check is already decided; see R2-6. |
| 6 close flush | answered | 3 steps 2d/2e and item 22: the budget, drain before close on both paths, and the `Poll::new` fallback. |
| 7 bridge hunk | answered | 2.1 covers all four points and the tests. Its gate set is missing; see R2-5. |
| 8 D-19047/BUG-89 | answered | 3.1: `start()` is the only entry, there is no `rpc_func_` access, and the classification rule is given. |
| 9 Q6 hook | answered | The hook is dropped, and fix A stays. |
| 10 plan | answered, now stale | The drop reviews are after S3 and S5, and the loop set and the container are named. The precondition cites 582a0c62 ("W22 failing as expected"). That is overtaken by the W22 `cfg_attr` and by BUG-90; see R2-3. |

## (b) D-695: the 1:1 evhttp parser port

The form is right:
- the parse functions are named one by one, with C lines above as `//|`;
- the error-to-reply mapping is ported from `evhttp_connection_fail_`;
- the state machine is own design under D-697;
- there is no third-party parser.

Test reuse is right as well, but the note should say where it happens. The libevent `regress_http.c` cases are reused as the phase-1 black-box tests (inventory section "regress_http.c test cases": P01-P10, C01-C15, W08). The S1 "codec-level unit tests" are additional tests, not the D-695 reuse. As now worded, S1 reads as if the reuse happens only at S1.

Two precisions on D-695 coverage (part of R2-7):
- `make_addrinfo` (http.c:4430-4443) calls `evutil_getaddrinfo`, not libc. Its native branch (evutil.c 1385 ff.) is what the ported `sys_getaddrinfo` reproduces. On Linux and macOS, `AI_ADDRCONFIG` and `AI_NUMERICSERV` exist, so the "fake it" branches (1399-1413), the `_WIN32` block and the numeric-port hack (inactive with `ai_socktype` set) drop out. The port should carry those C lines and name the dropped branches. Otherwise "1:1 port of `make_addrinfo`" really means "libc call with the same hints".
- `evbuffer_readln` comes from buffer.c and `evutil_date_rfc1123` from evutil_time.c. The `//|` sources must name those files, not http.c.

## (c) New issues r2 introduced

### session.rs line (`flush_for_close`), track A's file

- The note says "one added line in session.rs, listed (D-647 style)". The range is only partly named: `closeImplPart1` at session.rs:6661, just before `(*this).rpc_server_ = None;` at 6670 (1c022e10). The note names no owning track and no rebase order.
- RULEBOOK-OPS line 15 allows two agents in one file only "by a named OWNER ruling (different lines of one file; whoever integrates second rebases; D-647 pattern)". D-647 itself was an OWNER ruling.
- session.rs will have three editors:
  - track A, which owns the file;
  - BUG-89 on track C, which edits session.rs on the start path (D-19047 (2));
  - RW-31d, at S4.
- So the line needs the OWNER, and none of Q1/Q7/Q8 asks for it. This is R2-2.
- There is a zero-edit alternative that the OWNER should see: flush in `Drop for tr_rpc_server` with the fixed 1 s cap and no deadline. It costs that the flush may exceed the caller's remaining close deadline, which review 1 wanted to avoid. Both options belong in the question.

### `sys_getaddrinfo` (+3 unsafe) in sys_net.rs for W18

- The choice is sound. Only the platform call reproduces `AI_ADDRCONFIG` on both Linux and macOS. `ToSocketAddrs` passes no flags, and a `getifaddrs` emulation copies glibc's rule only. Neither `dns-lookup` nor `nix` is in Cargo.lock, so no crate swap is at hand.
- sys_net.rs is a shared file ("shared with tr_udp/tr_lpd/tr_utp", wide-files.md:187). It is also a PORT-02 target (D-695), and RW-31c touches its callers. The same OWNER/file-list rule applies, so it goes into R2-2.
- The count +3 (call, list walk, `freeaddrinfo`) is probably low. Copying `ai_addr` into a `socket2::SockAddr` (`SockAddr::new`/`try_init`, or `ptr::copy_nonoverlapping`) is a fourth unsafe line, unless the walk line does it. Build `hints` as a struct literal with null pointers (safe), not with `mem::zeroed` (unsafe). Recount at S1 and report any figure above +3 before merging (R2-7).
- Note for later, not this unit: announcer_udp.rs:1808 and tr_dht.rs:1428 open-code the same `getaddrinfo`/`freeaddrinfo` pattern. Once the wrapper exists, they are candidates for a later unsafe cut.

### Micro-unit RW-31b2 on timer_ev.rs

The API is right. The no-spin and ENOENT tests are right. But the hunk changes `dispatch_ready` for **every** existing source: it re-registers with a stored interest and skips `None`, where today READABLE is hard-coded at :801. Existing sources are tr_udp, tr_lpd, watchdir and the timers' bridge.

The note gives only timer_test and "bridge regress tests unchanged". A change to the shared dispatch path of the RW-31b bridge falls under D-19029 (4) just as c/d do: it needs hang loops with stacks in the container. It also needs a named track and a slot in the c/d order. This is R2-5.

### The RW-31d-U split

- The split, its placement after S5, the single commit and the site list are right.
- The step-1 "check" is already answered by the code: `tr_ctor` holds `session_: *mut tr_session` (torrent_ctor.rs:534) and `verify_done_callback_`, so `add_torrent_idle_data` is **not** `Send`.
- Under Q8 (a), the narrowed `AssertSend` is therefore certain, and the unsafe delta of RW-31d-U is 0, not −1 (sec. 6 net: 1732, not 1731).
- Q8 (b) means a separate unit that makes `tr_ctor` `Send`: `SessionPtr`, plus the callback type. Its cost should be stated (R2-6).
- RW-31d-U touches rpcimpl.rs and ten test files across several modules. It should publish its file list in `handover/wide-files.md` before it starts (RULEBOOK "Wide units and file lists"). This is a comment.

### BUG-90 and the W22 cfg (OWNER rulings after r2)

- 1.3 row 1 says the full escape is "a separate BUG-21 question, not RW-31d". BUG-90 (d192be41 on C90-T) has now ruled it:
  - `simple_response_body` escapes only the inserted text;
  - it becomes `pub(crate)`;
  - `bug90_regress.rs` is added;
  - the A/H tests will be re-pinned to the reference markup.
- RW-31d still reproduces this by construction, because the body comes from the kept seam. But the row, the R3 seams line (`simple_response_body` is now `pub(crate)`) and the S3 test list (add `bug90_regress`) must follow. rpc_server.rs line numbers after ~1181 shift by about 16 on that base.
- W22 is now `#[cfg_attr(rw31d_evhttp, ignore = …)]`, and the new `crates/libtransmission/build.rs` contains:
  - `cargo:rustc-check-cfg=cfg(rw31d_evhttp)` (line 4);
  - `cargo:rustc-cfg=rw31d_evhttp` (line 5).
- The note still says "W22 may still fail until S4" (S3) and "W22 failing as expected" (precondition). Under the ruling, W22 is *ignored* through S1-S3. S4 removes only line 5 (the emit) and keeps the `rustc-check-cfg` line, so `unexpected_cfgs` stays quiet under clippy `-D warnings`. From S4 on, W22 runs and must pass. This is R2-3.

## (d) Cross-thread drop story: complete enough for the separate review?

It is almost complete. The object table, R1-R5, the re-entrancy rules and the "every watch is dropped on the session thread before its fd" order give the reviewer what it needs. Three gaps remain:

1. **The SAFETY text of the kept `unsafe impl Send/Sync for SessionWeak` (575/577).**
   - The lines are counted as kept, but the argument behind them changes.
   - Today's doc (rpc_server.rs:572) says the Weak drops "with the last `Arc`", either on the session thread or when the server is destroyed with "no reply token alive". It also says no other thread does a count change.
   - r2 adds two kinds of holder:
     - watch closures holding `Arc<SessionWeak>`;
     - a `ReplyToken` that embeds a `SessionWeak` *by value* and becomes `Send`, so it can reach a foreign thread.
   - R1 is what keeps the second case sound. The note must give the rewritten SAFETY/doc text: which holders exist, on which thread each drops, and R1 as the off-thread rule. That text is what drop review 2 checks. Without it, "0 new unsafe" hides a changed proof obligation. This is R2-4.
2. **R1 mechanics.**
   - R1 must be active in release builds. The existing `debug_assert_session_thread` is debug-only, and the note should say that R1 is not.
   - `std::thread::current()` inside `Drop` can panic when the drop happens during a thread's TLS teardown, for example a token held by a thread-local queue.
   - Either state why no token is dropped from a TLS destructor, or compare against a `ThreadId` taken from the session thread at token creation, using a non-panicking path. This is a comment for the reviewer, not blocking.
3. **Timer closures.**
   - Row "timers (retry, pump)" does not say what the pump timer's closure captures. It presumably captures an `Arc<SessionWeak>`, the same as the watch closures.
   - Name it, so that R2/R4 visibly cover it.
   - Make R4's "watches gone before `release_base`" read "watches and the pump timer".

## (e) OWNER questions Q1, Q7, Q8

- **Q1** is well posed: three options, a recommendation and the fallback cost. Missing:
  - the micro-unit's track;
  - its gate set (R2-5).

  Q1 should also absorb the other cross-track files, or a new Q should be added. One question that rules on all three hunks fits the D-647 pattern:
  - timer_ev.rs (RW-31b2);
  - session.rs (one line, track A, alongside BUG-89 on track C);
  - sys_net.rs (shared, PORT-02).
- **Q7** is well posed. (b) is shown honestly as removal in effect, and (a) has the line-level replacements.
- **Q8** is well posed in shape but not in fact. The step-1 check is already decided (`tr_ctor` is not `Send`). So:
  - (a) is "narrowed AssertSend, unsafe delta 0";
  - (b) is "a further unit making `tr_ctor` `Send` first, cost not stated".

  The OWNER should see that, and the note should drop the "−1 if" branch. (c) "defer" sets aside D-19045's "add to RW-31d". That is the OWNER's right, but the note should say so explicitly.

## Required changes (r3)

1. **ReplyToken signature:** `reply_token()` stays zero-argument. State how `conn`/`seq` attach: a second constructor or a setter on the token, or a `ConnId::NONE` default. The three rw23 reply-token tests must then compile and pass unmodified.
2. **Cross-track files:** give a named OWNER question (fold into Q1 or add Q11) per RULEBOOK-OPS line 15 / D-647. For each file, name the owner track, the exact range (anchored by content) and the rebase order:
   - session.rs: one line in `closeImplPart1` before `(*this).rpc_server_ = None;`. Track A owns the file and BUG-89 on track C also edits it. Offer the alternative of a fixed 1 s cap in `Drop`, with no session.rs edit.
   - sys_net.rs: `sys_getaddrinfo`.
   - timer_ev.rs: RW-31b2.
3. **Align with BUG-90 and the W22 cfg:**
   - rewrite 1.3 row 1 (BUG-90 is ruled and RW-31d reproduces it by construction);
   - add the `simple_response_body` `pub(crate)` seam;
   - add `bug90_regress` to the S3/S4 tests;
   - the base for S3 is the C90-T head with BUG-90 and build.rs, and the precondition run counts are re-taken there;
   - W22 is ignored through S3, and S4 deletes only the `cargo:rustc-cfg=rw31d_evhttp` line (the check-cfg line stays).
4. **Drop-review input:** give the rewritten SAFETY/doc text for `SessionWeak` (572-577) covering the new holders and R1. State that R1 is active in release builds. Name the pump timer's capture and include it in R4.
5. **RW-31b2:** name its track and its gates. It changes `dispatch_ready` for all sources, so the gates are at least:
   - G0;
   - timer_test;
   - the bridge regress tests;
   - the existing tr_udp/tr_lpd/watchdir tests;
   - hang loops with stacks in the container (D-19029 (4)).
   - its place in the c/d order.
6. **RW-31d-U / Q8 / section 6:** record that `tr_ctor` is not `Send` (torrent_ctor.rs:534 and the verify callback). (a) is then a certain narrowed AssertSend with delta 0, and the net figure becomes 1732. Cost (b).
7. **getaddrinfo port and unsafe count:**
   - port `evutil_getaddrinfo`'s native branch (evutil.c 1385 ff.) with C lines above, and name the dropped `#ifdef` branches;
   - build `hints` without `mem::zeroed`;
   - recount the wrapper's unsafe lines at S1 (the sockaddr copy is likely a fourth) and report any figure above +3 before merging;
   - say that the D-695 test reuse is the phase-1 regress_http table, and that the S1 codec tests are additions.

Comments (not required):
- RW-31d-U publishes its file list in wide-files.md before it starts.
- The R1 `thread::current()` caveat ((d) 2).
- A later unit could move announcer_udp.rs/tr_dht.rs onto `sys_getaddrinfo`.
