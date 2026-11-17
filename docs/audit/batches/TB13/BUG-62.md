# BUG-62: flaky gate results in B03 (u7-transport-mixed round 5, docker-ci amd64 verify-ran)

Both causes are harness-only. No product (Rust) file was touched. Edited: `tools/swarm/scen_u7.py`, `scripts/swarm.sh`, `tools/realtorrent/rt_driver.py`.

## (a) swarm u7-transport-mixed, round 5 = `ref2>rs2 tcp/both`

Evidence in the committed B03/A11 logs is only the RESULT line (the gate wrapper kept `grep RESULT`), so the failing round
was reproduced: `PROJ=swb scripts/swarm.sh u7-transport-mixed` 3 times before the fix gave PASS, **FAIL**, PASS
(`ci-logs/swarm-p4-u7-transport-mixed-TB13-BUG-62-{1,2,3}.log`). The FAIL is the same cell as B03 (round 5, `ref2>rs2 tcp/both`):

    21:12:55 CHECK FAILED rs2 did not connect (no peers, no bytes, not complete): peers seen ['192.168.147.6'] downloaded_ever=0 percent_done=0.0
    21:12:55 CHECK FAILED ref2 saw no peer connection: peers seen ['192.168.147.2']
    EVIDENCE transport ref2>rs2 tcp/both :: ... "maybe_outcome": "no connection", ... "first_s": 43.34 (both ends, TCP, rs2 outgoing, ref2 incoming, to_client 0)

Cause. tcp/both is the documented "maybe" cell (`tools/swarm/scen_u7.py` TR_EXPECT comment, ~line 587: the leecher tries uTP first
against a TCP-only seeder; the TCP fallback comes after the uTP connect timeout or not within 90 s, "the reference does either").
`xfer()` (scen_u7.py ~line 317) stops a "maybe" round at `observe`=50 s and judges it "complete" only if the leecher is done by then,
else "none", and "none" then requires that no peer was ever seen. In every other run the fallback connects at 22.8-23.7 s (all
`first_s` in the p4/p6/A11/TB13 logs) and the transfer finishes ~7 s later (the seeder unchokes a new peer at its next rechoke:
`rs1>ref1 tcp/both: ref1 complete in 30.57s`). In the failing run rs2 connected at 43.34 s; 6.7 s before the cutoff, so the pair was
connected but had no bytes yet at 50 s: verdict "none", and the "did not connect" checks failed on a pair that was connecting.
The late connect itself is inside the documented variance of this cell (also seen with the reference as leecher: "or not at all
within 90 s"); the verdict was the defect. Not a transport bug: the same pair transfers correctly when it completes.
Failed before on port (p6-I3): different cause (udp-route=0, D-611), not this flake. The A11 cell failure (RESULT-only log) is
the same signature (round count 17/18, duration 247 s = 50 s window + ...), same cell most likely; unproven since its detail was not kept.

Fix (`tools/swarm/scen_u7.py` xfer): at the end of the observe window a "maybe" round that has started to connect (a peer seen on
either side or bytes received) is waited for until completion (the existing `deadline` still fails it); "none" is still judged
only when nothing connected within the window. No check removed or weakened: a pair that connects must complete and pass every check.
Also `scripts/swarm.sh` now prints the `FAIL scenario=...` lines to stdout in addition to the RESULT line, so a wrapper that keeps
stdout keeps the failing round (the lost evidence was why this took a reproduction).

## (b) docker-ci amd64 `verify-ran`

Evidence: `ci-logs/docker-ci-B03.log` line 402 `20:04:59 CHECK FAIL verify-ran: verify finished too fast to observe`, step 9 (image
leecher); the 5 s between `reached-100-percent` (20:04:54) and that line is the old loop's `r0 > 5` fallback exit; daemon log line
`20:04:54.869 ua-selftest Pausing torrent` is the verify's `stop_now()` (torrent.rs tr_torrentVerify). Rerun `docker-ci-B03-rerun.log`: pass.
Cause: `rt_driver.py` polled status every 0.1 s after `torrent_verify`. The call returns before the session thread has started the
verify, and a verify of the 31 MB payload is short: measured with the amd64 image (default settings, payload complete, 15 verifies,
`target/exp`, not committed): checking at +2 ms, back to seeding at +76..+105 ms (+216..+304 ms in 4 of 15 with the 0.1 s poll).
A first poll that precedes the state change plus a second one 100 ms later after the end sees no checking state. That is a poll
race in the driver; the daemon behaved normally (Rust verify mirrors upstream, tr_torrentVerify -> verify_add -> verify done ->
start). Product code not involved.
Fix (`tools/realtorrent/rt_driver.py` cmd_run): poll every 5 ms, and if a whole verify goes by unseen call `torrent_verify` again (up to
VERIFY_TRIES=3, VERIFY_WAIT=2 s after each call); `verify-ran` still requires the status to have been seen in checking after a call,
and fails otherwise. `verify_calls` is recorded in the result JSON.
Side observation, not caused by this unit and not touched (verify-finished accepts "stopped"): in older docker-ci logs the image-leecher step
ends `verify-finished: stopped` in several passing runs (B01 16:09:35, 18:04:08...) and here the status stayed stopped for the 5 s; with
a seeded torrent (my probe) the status always returns to seeding. A torrent that completed by download and is verified at once may stay
stopped after the verify (completion/move vs verify, torrent.rs restart via start_when_stable_); worth a look by whoever owns torrent.rs.
It does not affect any gate result.

## Evidence after the fix
- rt_driver selftest: `IMAGE=rusty-transmission/transmission:amd64 IMPL=both scripts/real-torrent.sh --local-selftest`: REAL-TORRENT PASS,
  `ci-logs/real-torrent-TB13-BUG-62-selftest.log` (verify-ran ok on the first call, 4 of 4).
- swarm after the fix: see the run list in the commit message / `ci-logs/swarm-p4-u7-transport-mixed-TB13-BUG-62-fixed-*.log`
  (results appended below). The late-connect case is rare (1 in 3 runs before), so passes alone do not prove the fix; the proof is the
  analysis above (a connected pair can no longer be judged "none").

Results after the fix (`PROJ=swb scripts/swarm.sh u7-transport-mixed`, 4 runs): PASS 18/18 each (228 s, 210 s, 189 s, 210 s),
`ci-logs/swarm-p4-u7-transport-mixed-TB13-BUG-62-fixed-{a1,a2,a3,a4}.log`. Before: PASS, FAIL (17/18), PASS (`...-TB13-BUG-62-{1,2,3}.log`).
