# VR3c: verification of RF3c-3 (commit 45c81ac)

Reviewer: VR3c (role R). Scope: `crates/libtransmission/src/{bandwidth,peer_common,peer_socket,cache,inout,verify}.rs` at 45c81ac, against VC3c-2.md, VC3c-1.md and RF3c-3-applied.md. Read-only except this report. Cargo not run. Tool use: `git show`, grep/awk, `target/host/debug/line-check` (not cargo).

## Verdicts

| file | verdict | residuals |
|---|---|---|
| `crates/libtransmission/src/bandwidth.rs` | **sign-off** | none open (VC3c-1 #2 closed: tag on own line, DEV bandwidth.001 now 958) |
| `crates/libtransmission/src/peer_common.rs` | **sign-off** | none open (VC3c-1 #3 closed: `pub use` replaced by `[no-equivalent: ...]`, no users in crates) |
| `crates/libtransmission/src/peer_socket.rs` | **sign-off** | none open (VC3c-1 #1 closed: tag, then SAFETY, then code) |
| `crates/libtransmission/src/cache.rs` | **sign-off**, conditional on Miri (RULEBOOK 12, Phase 4) | 1 major (Miri-deferred, see below) |
| `crates/libtransmission/src/inout.rs` | **sign-off** | none open (VC3c-2 #1 closed, item 7 closed) |
| `crates/libtransmission/src/verify.rs` | **reject** | 1 major, 1 minor |

## Checks against the residual list

- inout.rs open_files (VC3c-2 #1): closed. `open_files` is re-derived from `session` at `inout.rs:389`, inside the loop, before each `read_or_write_bytes` call (DEV inout.006). Inside `get_fd` the table pointer is not used after `add_file_created` (`inout.rs:250-257`), so no reuse within a pass.
- cache.rs read_block (VC3c-2 #2): the `&mut self` is gone. `read_block(this: *mut Cache, ...)` is an unsafe fn, fields reached through `(*this)`, and nothing uses `this` after the tail call `tr_ioRead` (`cache.rs:514-527`). Residual Miri item stays, as DEV cache.005 says.
- verify.rs thread pointer (VC3c-2 threading item): the worker thread now receives `this_send.0` from the `*mut` parameter of `add` (`verify.rs:550-568`). No `&mut self` is created in `add`/`remove`, and `verify_thread_func` takes a raw pointer (`verify.rs:486-545`). The thread-side aliasing is resolved as far as the thread goes.
- verify.rs `add`/`remove` `*mut` contract (VC3c-2 #3/#4): documented in the SAFETY line above each `pub unsafe fn` (`verify.rs:549`, `:585`) and in DEV verify.004. The contract is not enforced (see the major below).
- Item 8 (set rebuild): kept as a gap, and the rebuild itself is semantically equivalent to upstream: first match only calls `on_verify_done(true)`, all other nodes are reinserted in `Ord` order (`verify.rs:605-630`). The reason is not written down in the gap tag or the DEV entry, which only say "set rebuild unchanged". Acceptable as a gap, but the reason is incomplete (see minor).
- minors: VC3c-2 #5 (unlocked mediator read, `verify.rs:535-536`) closed; #6 (tag, SAFETY, code order at `verify.rs:566-568`) closed; #7 (stale SAFETY, inout.rs) closed; #9 (UB-inout-001 wording, `UPSTREAM_BUGS.md:603`) closed, now "stale contents".
- `//|` and `//@` lines: none added, removed or changed in the 45c81ac diff (checked per file). `line-check --upstream upstream` OK for all six files.
- SAFETY placement: an awk scan of the six files finds no `unsafe` code line without a SAFETY line within the 4 lines above (tag and attribute lines allowed).
- DEV ids: cache.005 (2 anchors, 1 entry), inout.006 (1 anchor, 1 entry), verify.004 (2 anchors, 1 entry). `grep -oE '^DEV [^ ]+' DEVIATIONS.md | sort | uniq -d` returns nothing. Superseded ids cache.004, inout.003/.004/.005, verify.001/.002/.003 still have anchors and entries.
- CI evidence: `ci-logs/ci-run-p2w3-RF3c-3.log` ends `CI PASSED`. `ci-logs/pass-compare-p2w3-RF3c-3.txt` reports `TOTAL 274 274 0 0 7` (274/274). The log's unsafe total is `unsafe=1459 SAFETY=1447`.
- UB-inout-001 wording: the "uninitialised" claim is replaced. The text is now "silently ... stale contents" and the anchor is kept. Minor: the phrase "(minor severity)" sits inside the `why-bug` field, where it does not belong.

## Residuals (`file:line — rule — what — severity`)

1. `crates/libtransmission/src/verify.rs:550-568, 585-587` — §7 / R4.13 / web.rs RF3a-3 pattern (`web.rs:647`, `Box::into_raw` inside `new`) — `tr_verify_worker::new()` (`verify.rs:81`) returns `Self` by value, so the worker is not pinned or leaked. The reason given in RF3c-3 ("no Box leak is possible without an owner") is not sound: `new()` can return `*mut Self` from `Box::into_raw`, exactly as `web.rs:647` does. The `add`/`remove` SAFETY contract ("the caller keeps the worker pinned") is therefore not enforceable, and the thread's pointer can still be invalidated by a move of the worker. No caller exists in the crate yet (grep), so the change is cheap now. Fix: make `new` return `*mut tr_verify_worker` via `Box::into_raw`, or document and gate the owner. — **major**
2. `crates/libtransmission/src/verify.rs:611-612` — §3.1 / gap accounting — the set rebuild gap tag gives no reason for keeping the O(n log n) rebuild. Semantics are equivalent to upstream, so the gap is acceptable, but record the reason (or use `BTreeSet::retain` with a `found` flag as VC3c-2 suggested). Also add the same reason to DEV verify.004. — **minor**
3. `crates/libtransmission/src/cache.rs:514, 527` — §7 / R4.13 — `read_block` raw-pointer form removes the `&mut self` overlap, but the `tor: &tr_torrent` argument is still live across `tr_ioRead`. Acceptable if `torrents` are heap-separate from `tr_session`; Miri (RULEBOOK 12) must confirm. — **major (Miri-deferred, not blocking 3c sign-off)**
4. `UPSTREAM_BUGS.md:603` — §8 / accuracy — "(minor severity)" is in the `why-bug` field. Move it to a severity field or drop it. — **cosmetic**

## Counts

- Blocking: 0 open for bandwidth.rs, peer_common.rs, peer_socket.rs, inout.rs. verify.rs has 1 major (residual 1), which blocks its sign-off.
- cache.rs: 1 major, Miri-deferred, does not block.
- Minor/cosmetic: 3 (verify.rs:611-612, UPSTREAM_BUGS.md:603, and the verify.rs:550 reason in residual 1 folded into the major).

## VR3c-2

Scope: `crates/libtransmission/src/verify.rs` at 5a1fef4 (RF3c-4), against the VR3c major and the UPSTREAM_BUGS.md:603 minor. Read-only except this section. Cargo not run.

Checks:
- Worker heap-pinned: `tr_verify_worker::new()` returns `*mut` via `Box::into_raw` (`verify.rs:81-93`), as `web.rs:647`. Closed.
- Destructor: `unsafe fn destructor(this)` (`verify.rs:636`) waits for the thread, then `Box::from_raw` (`verify.rs:661`). Closed as to reclamation. No caller exists yet (grep of `crates/`: only the definition and the web.rs destructor), so the Box is not reclaimed until an owner is added.
- No `&mut` to the worker on two threads: `add`/`remove`/`destructor` take `*mut`, and the thread takes `*mut`. Open, see residuals 1 and 2.
- SAFETY directly above each unsafe: awk scan of verify.rs finds none missing; `count-unsafe.sh` total `unsafe=1465 SAFETY=1453` as in ci-run-p2w3-RF3c-4.log. Closed.
- DEV verify.005: present once (`DEVIATIONS.md:556`); `grep -oE '^DEV [^ ]+' DEVIATIONS.md | sort | uniq -d` returns nothing. Closed.
- Set-rebuild gap reason: recorded in the gap tag (`verify.rs:608`) and in DEV verify.004. Closed (VR3c minor).
- No `//|` or `//@` original line changed: `git show 5a1fef4 -- verify.rs | grep '^-//'` returns nothing; `line-check --upstream upstream verify.rs` OK. Closed.
- UPSTREAM_BUGS.md:603: "(minor severity)" moved to `- severity: minor`. Closed.
- CI: `ci-logs/ci-run-p2w3-RF3c-4.log` ends `CI PASSED`; `ci-logs/pass-compare-p2w3-RF3c-4.txt` reports `TOTAL 274 274 0 0 7`. Closed.

Verdict: **reject** (verify.rs). The RF3c-4 pinning fix is correct, but two data races remain on the worker's fields between the detached thread and the owner. Both are in the 3c scope and need a fix before sign-off.

## Residuals (`file:line — rule — what — severity`)

1. `crates/libtransmission/src/verify.rs:654` — §7 / R4.13 / no unsynchronised shared access — `destructor` polls `(*this).verify_thread_id_.is_some()` without `verify_mutex_`, while the thread writes it under the lock at `verify.rs:517`. This is a non-atomic data race (UB in Rust), not just an upstream pattern. Fix: take the lock inside each poll iteration, or make the flag an atomic. — **major**
2. `crates/libtransmission/src/verify.rs:532` — §7 / R4.13 — the thread takes `&mut` to `current_node_`'s mediator field with no lock, while `remove()` reads `current_node_` under `verify_mutex_` at `verify.rs:591`. This is an aliasing violation and a race on the field. The raw pointer is only taken after the lock scope closes. Fix: derive the mediator pointer inside the locked block (around `verify.rs:500-520`) and reuse it, so no unlocked `&mut` to the field is formed. — **major**
3. `crates/libtransmission/src/verify.rs:81, 636` — §3 / no owner — `new()` and `destructor()` have no callers in the crate, so the pinning is untested in use and the Box is never reclaimed. Acceptable for now, but record in the gap/DEV entry that the owner is pending (Phase 3 caller). — **minor**

## VR3c-3

Scope: `crates/libtransmission/src/verify.rs` at 816f776 (RF3c-5; HEAD 46cca64 also checked), against the VR3c-2 residuals as ruled by D-071. Read-only except this section. Cargo not run.

Checks:
- (a) destructor poll (`verify.rs:656-658`): kept as upstream `~tr_verify_worker` (`upstream/libtransmission/verify.cc:202`, the while loop). `[upstream-bug: UB-verify-001]` anchor present directly above the unsafe; `UPSTREAM_BUGS.md` entry present once; `UB-verify-001` line fixed to :202 in 46cca64. SAFETY states the race accurately. Closed as ruled by D-071 (a).
- (b) thread mediator (`verify.rs:532-535`): the mediator is reached through `(*node).mediator_` and `(*this).current_node_` is read after the lock scope closes. Open, see residual 1.
- Raw place expressions: the mediator line uses a field borrow only. The node line does not (residual 1).
- SAFETY directly above each unsafe in the changed region: present (`verify.rs:531`, `534`, `536`). Closed.
- No `//|` original line changed: the `//|         verify_torrent(*current_node_->mediator_, ...)` line is unchanged; `git show 816f776 -- verify.rs | grep '^-//'` is empty. Closed.
- DEV/UB ids unique: `DEV verify.006` appears once (`DEVIATIONS.md:557`); `UB-verify-001` heading appears once (`UPSTREAM_BUGS.md:608`). Closed.
- CI: `ci-logs/ci-run-p2w3-RF3c-5.log` ends `CI PASSED`; `ci-logs/pass-compare-p2w3-RF3c-5.txt` reports `TOTAL 274 274 0 0 7`. Closed.

Verdict: **reject** (verify.rs). Destructor poll (a) is accepted as ruled. The current_node_ fix (b) still forms a whole-node `&mut` after the lock is released, which D-071 (b) forbids, and the SAFETY and DEV verify.006 text say it does not.

## Residuals (`file:line — rule — what — severity`)

1. `crates/libtransmission/src/verify.rs:532` — §7 / D-071 (b) / raw place expressions — `(*this).current_node_.as_mut().unwrap() as *mut _` forms a whole-node `&mut tr_verify_worker__Node` after the lock is released and before the cast, while `remove()` reads the node under the lock. The SAFETY at `verify.rs:531` and DEV verify.006 say no whole-node `&mut` is formed. Fix: take a raw slot pointer (`&raw mut (*this).current_node_`) and derive the node with `&raw mut **(*slot).as_mut().unwrap()` or equivalent, so no `&mut Node` exists; then correct the SAFETY and DEV text. — **major**
2. `DEVIATIONS.md:557` (verify.006) — §7 / DEV accuracy — upstream cite `verify.cc:132` is the start of `verify_thread_func`; the mediator use it describes is `verify.cc:155`. Fix: change the cite to `verify.cc:155`. — **minor**
3. `crates/libtransmission/src/verify.rs:658` — §7 / R4.13 — the unsynchronised read of `verify_thread_id_` is kept as upstream and logged as UB-verify-001 per D-071 (a). The SAFETY comment states the race but gives no soundness argument, which is accurate and accepted by ruling. — **minor (accepted)**

## VR3c-4

Scope: `crates/libtransmission/src/verify.rs` at 6bf1343 (RF3c-6), against the VR3c-3 residuals. Read-only except this section. Cargo not run.

Checks:
- Residual 1 (`verify.rs:530`, was 532): the only whole-node `&mut` is `(*this).current_node_.as_mut().unwrap()` at `verify.rs:530`, inside the `verify_mutex_` scope (the `//| }` closing the lock block follows the line). It is cast to a raw pointer in the same expression and no reference to it is kept. Closed.
- After the lock is released (`verify.rs:536-538`), the only borrow is `&raw mut (*node).mediator_` followed by `.as_mut()` on that field place, then `&mut **` to the boxed mediator. No `&mut Node`, no reborrow of the node, and no `&mut self` node method is used. `verify_torrent` takes the mediator and the `stop_current_` / sleep fields only. Closed.
- `remove()` (`verify.rs:597`) reads `current_node_` via `as_ref()` and `matches()` under the lock only. Its other writes are on `stop_current_` and `todo_`. The SAFETY at `verify.rs:537` claim that the node is read only through shared references under the lock is accurate. Closed.
- SAFETY directly above each unsafe in the changed region: `verify.rs:529`, `530`, `537`, `538` present and accurate. The SAFETY at `verify.rs:537` states the node stays valid because only this thread replaces `current_node_`; `remove()` only waits on the flag and does not replace it. Closed.
- No `//` original line changed: `git show 6bf1343 -- crates/libtransmission/src/verify.rs | grep '^-//'` is empty. Closed.
- DEV verify.006 (`DEVIATIONS.md:557`): now cites `verify.cc:155`, which is the `verify_torrent(*current_node_->mediator_, ...)` line upstream. Its line `489` is the `let node` marker line. Single entry. Accurate. Closed (residual 2).
- Residual 3 (`verify.rs:658`, UB-verify-001) stays accepted as ruled by D-071 (a). No change at HEAD.
- CI: `ci-logs/ci-run-p2w3-RF3c-6.log` ends `CI PASSED`. `ci-logs/pass-compare-p2w3-RF3c-6.txt` reports `TOTAL 274 274 0 0 7`. Closed.

Verdict: **sign-off** (verify.rs). Residuals 1 and 2 from VR3c-3 are closed. Residual 3 remains accepted. No new residuals.

## Residuals (`file:line — rule — what — severity`)

1. None open from VR3c-3.
2. `crates/libtransmission/src/verify.rs:530` — §7 / hardening (optional) — the `&mut Option<Node>` and `&mut Node` at `verify.rs:530` are formed under the lock and dropped in the same expression. A raw slot pointer (`&raw mut (*this).current_node_`) would avoid even that transient `&mut`. Not required for sign-off. — **minor (optional)**
3. `crates/libtransmission/src/verify.rs:658` — accepted as in VR3c-3 residual 3. — **minor (accepted)**
