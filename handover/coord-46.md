# COORD 46 handover (track C, cell C46): wave closed

State: cell C46 is on `port` at 7e5b3b34. I rebased it over A44 and B45 (only DECISIONS.md and UPSTREAM_BUGS.md conflicts, both sides kept), then fast-forwarded it under target/port.lock. The lock is released. D- block D-5200..D-5299: used D-5200, 5201, 5210, 5220, 5230, 5240, 5250 and 5290. inflight-C.txt is cleared. Briefs: target/sched/c46-toolkit.md and c46-gates.md.

Done:
- BUG-55a (D-5200): 111 tr_session* fns and 13 fns the lint flagged are `unsafe fn` with # Safety. `#![deny(clippy::not_unsafe_ptr_arg_deref)]` is in session.rs. GetAllTorrents returns a Vec, and session_c_bytes_or_empty returns Option<&CStr>. There are about 160 caller blocks, and compile_fail doctests cover the change. DEV session.356 is updated.
- BUG-55c (D-5210, D-5201 for the intra-track overlap): file_piece_map set__2, torrent_files find, GetMagnetLink, resume load/save and NextManualAnnounce take slices or references. The announcer_udp ctors are `unsafe fn`. Compile_fail doctests cover the change.
- BUG-43b rest (D-5220): Mediator::sendto and handle_message take a slice and a sockaddr_storage. The fromlen clamp is DEV announcer_udp.602 and UB-announcer_udp-002, with the runtime test bug43b_handle_message_drops_a_sender_whose_fromlen_is_too_short.
- B31 rest (D-5240): Cache::new lost its unused param. The bandwidth owners use the shared forms, and a new test covers them.
- BUG-69 rest (D-5250): the session.rs bug14 tests and rebind_same_port now hold global_state_lock. The ASan-only pointer assumption in quark_test.rs:244 is adapted to compare bytes.
- Gate (D-5290) on 0b2af9dc:
  - G0 ci-C46.log: 1239/0/12 (port 1215/0/12), MISSING 0, devcheck 0. Unsafe went from 3220 to 3504; that growth is the PD-8 exception, and RW-17 removes it.
  - GA full asan-C46-full.log: rc 0 with 0 failing tests. Before, on base asan-C46-base-full.log: rc 123 with 1 failing test.
  - GS: 6/6 PASS. GK: 57/41, equal to B41. GPe: equal to C36.

Next / deferred:
- UNS-17a lpd `info_hash_str` (D-5230). It needs tests/lpd_test.rs (~261-431). The worker's append of that file to inflight-C.txt was refused by the permission system twice and was not worked around. Tell the user. The next cell must list lpd_test.rs up front.
- `set_metadata_piece` slice: its caller is in tests/torrent_magnet_test.rs, a track B file.
- The tests/torrent_metainfo_test.rs:154 log-level change still runs without the lock (track B). The full ASan run was green anyway.
- Mediator `timer_maker(&self) -> &dyn TimerMaker`: TimerMaker::create takes &mut self, and the trait spans 5 modules and their mocks. It goes to RW-17.
- A47 deferred UNS04 (session.rs mediator sites) and UNS05 (session_modes.rs) until C46 landed. Both are free now.
- handover/schedule-3.md is not updated for C46 (OWNER).
- Batch docker-ci was not run (cell gate). C46 counts toward the next checkpoint (D-649).

Cleanup (D-665): free disk was 79 GiB at the start of the wave, 68 GiB before the cleanup and 75 GiB after. Removed:
- Worktrees target/wt/C46, C46-BUG55a, C46-BUG55c and C46-L.
- Scratch dirs target/wt/C46-BUG55c-scratch and C46-L{,2,3,4}-scratch.
- The copy root target/c46root.
- Branches C46 7e5b3b34 (= port), C46-BUG55a cc223794, C46-BUG55c 168bb578 and C46-L 2956f7d0. Their content landed by cherry-pick and rebase.
- `docker compose -p swc down -v` found nothing. There are no C46 containers or images.

Gotchas:
- Fixers skipped evidence twice: there was no before-run for the BUG-43b doctests, and a DEV anchor was missing. A reviewer also caught 15 edited `//|` lines in announcer_udp_test.rs, which were restored. Put "`git show | grep '^[-+]//|'` empty" and "GR before-run is mandatory" in fixer briefs.
- count-unsafe MISSING from a single-line closure (bug15a_regress.rs:59) passed the fixer's checks. It was fixed in 97666566.
- A keep-both rebase put the UPSTREAM_BUGS note under A44's "Status check" heading. It now has its own "Fixed in audit (BUG-43b)" heading.
- Several D-50xx/51xx ids show as "duplicates" on port because lines cross-reference them; check with `grep -c '^- D-<n> '`.
