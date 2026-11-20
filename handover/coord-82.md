# COORD 82 handover (track A, cell A82, D-8800..D-8899), 2026-11-20

## State
- Cell A82 is INTEGRATED: `port` fast-forwarded f23016b7 -> 0db59718 under target/port.lock (co-author grep empty, no conflict markers, no duplicate D-number; code identical to the gated rebased head 5261202b, only docs/DECISIONS moved after it, D-642).
- D-ids used: 8801, 8810, 8811, 8812, 8820, 8821, 8822, 8890, 8891, 8892. Next free: D-8802.
- target/sched/inflight-A.txt is cleared.

## Done (notes in docs/audit/batches/A82/)
- **RW-15e: PARTIAL (D-8820..D-8822, D-8801).** Golden tests first (5 in tests/rw15e_regress.rs: bandwidth done-signal before reconnect close, upkeep per torrent in list order, reconnect close before new connections, rechoke seed-limit stop before choke, rechoke per-torrent interleave), each killed by a named mutation on the base. Design round 1: opus FIX (3 BLOCKER); round 2: ACCEPT. Code (peer_mgr.rs only): rechokeUploads/updateInterest safe by `&mut tr_swarm` from the SwarmBox root; torrent id snapshot re-resolved after each callback in rechoke and bandwidth pulses (skips a torrent removed by a callback, where upstream reads freed memory; DEV peer_mgr.668). Opus code review: FIX on records only (DEV 604 tag, SAFETY wording), applied. peer_mgr.rs unsafe 204 -> 202.
  - Rests homed: new unit **RW-15f** (entry written: mediator heap object, AddIncoming/make_new_peer_connections, AddTorrent, AddPex, GetNextRequests, PeerSink, reconnect split, tr_swarmGetStats, New/Free, manager back-pointer); **RW-19 add** (`tr_swarm.tor`, pump path); **RW-27 add** (`&mut tr_torrent` across re-entry, torrent.rs:1886/1901, :6548, :4497); **BUG-86 proposed, needs OWNER ruling** (torrent.rs:3916, :6549ff, :2824 use-after-free on tr_torrentRemove from a callback, same as upstream; UPSTREAM_BUGS row text and a container-ASan test plan in RW-15e-fixer-note.md; nothing filed). The callback type (item 3) went to RW-15f, so session_modes.rs was not touched.
- **RW-15a: closed as split -> RW-15e (D-8812).**
- **Paperwork (D-8810, D-8811):** BUG-54, UNS-06, UNS-14, UNS-16 status lines "done, rests owed", each with its test line from ci-A78f.log (UNS-16 has no own test; shim/show tests cited). Rests with NO home yet (for the OWNER): UNS-06 `tr_web::create` Option / FetchResponse user_data / 4-arg new, announcer `*mut tr_session`, webseed task raw pointer; UNS-14 `tr_url_parsed_t<'a>`, `tr_webGetResponseStr` `*const c_char`, blocklist_test `session_`, ip_cache libc FFI/from_sockaddr; UNS-16 test_fixtures depthFirstWalk/rimraf/blockingFileWrite, tr_getopt.rs:104, sync(); BUG-54 Docker repro of case (d). RW-19 adds written (RW-17b, announcer entries + announcer_udp_mediator_, RW-18 receivers, UNS-18 rests + RW-22 Notify).

## Gate (D-8890; gate.md, gate-rebased.md, trace-diff.md)
- On a37ec209 (base 14f52d22): G0 ci-A82.log 1535/0/12; ASan asan-A82-full.log rc 0, 164 groups identical; unsafe 1831 (prod 1322, tests 509); GRPC 2944/2690/254/29, 39 groups + peers/peersFrom identical; GPe equal; GS 51/51; trace diff equal within noise.
- Rebased on C61 (f670ddf4), head 5261202b: G0 ci-A82r.log 1560/0/12 (base ci-C77r4 1555); ASan asan-A82r-full.log rc 0, 164 groups identical; unsafe 1752 (base 1741).
- Loads: most runs started at the 30-minute limit, 1-minute load 30-83 (other tracks); no timeout, no finding.

## Gotchas
- Slip (D-8891): runner 82-G1b committed gate part 1 (33b1549b, docs/logs only) on `port` in the main checkout without port.lock. Left in place. Tell runners explicitly: commit only in the worktree, never on `port`.
- A haiku gate runner ended its turn with a Monitor wait (nothing run); sonnet runners with an explicit "foreground polling, no Monitor" rule worked.
- No trace level in tests; rechoke and pex have no trace statements, so a "trace-log diff" for them proves nothing; golden tests are the evidence (D-8892).
- `line-check` is not on the dev image PATH; use `cargo run -p line-check`.
- Main checkout `git status` needs `--ignore-submodules=all` (upstream gitdir "bad object HEAD", known).

## Clean-up (D-665)
- Worktrees removed: target/wt/A82-P, A82-RW15e, A82-gate (82-T2 removed A82-tbase, A82-thead).
- Branches deleted: A82-P 4e0146f1, A82-RW15e af6d4ffd (its gate-2/trace commits ad954129, af6d4ffd were cherry-picked onto A82), A82 0db59718.
- Docker project swa: nothing left. No heavyA2, heavyA3, gpe2 or port lock left.
- Free disk: 95 GiB at the start, 95 GiB at the end.
