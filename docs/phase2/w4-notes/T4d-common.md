# T4d common brief (translators of peer-msgs parts, sub-wave 4d)

Repo /Users/amartins/Desktop/1um/rusty-transmission, branch `port`. Role T.

- Read first (binding): docs/phase1/briefs.md (role T), docs/phase2/w1-briefs.md, w2-briefs.md, w3-briefs.md, w4-briefs.md; RULEBOOK.md core (§1.4 split parts) and the docs/rulebook/ topic files that apply (classes-ctors.md, callbacks-statics.md, ffi-unsafe.md, integers-concurrency.md, strings-containers.md, names.md). Decisions: DECISIONS.md D-083 (handshake precedent), D-087 (this plan: your line range and DEV id range), aliasing D-070..D-072, D-075(e), D-080/D-081/D-084 C6 (session raw-receiver forms).
- Precedent of a split class over header + .cc parts: crates/libtransmission/src/handshake.rs and docs/phase2/w4-notes/T4c-1.md, T4c-2.md, T4c-3.md; crates/libtransmission/src/peer_io.rs.
- Upstream: upstream/libtransmission/peer-msgs.h, peer-msgs.cc. Write only your part `crates/libtransmission/parts/peer_msgs.<h|cc>.<NN>.rs.part`. Other parts are translated by other agents; cross-part names resolve by name (read the upstream ranges around yours for names you use). Later-batch tasks: the notes of earlier tasks (docs/phase2/w4-notes/T4d-*.md) are authoritative for signatures and field names they chose.
- Items of not-yet-translated modules (peer-mgr, session, torrent) are named as the rulebook says they will be translated; existing stubs are not authoritative.
- Verify your part per RULEBOOK §1.4 (assemble with `line-check scaffold` lines of the other ranges) until the line check is OK. No cargo.
- DEV ids `peer_msgs.NNN` only within your D-087 range; UB ids `UB-peer_msgs-NNN` same range.
- Notes file docs/phase2/w4-notes/<task id>.md: gaps (count, kinds), DEV/UB ids, rulebook problems (file:line), decisions and the Rust signatures of every member/free function you define or declare that other parts call; members of tr_torrent/tr_session/peer-mgr you use (build-fix adds them to stubs).
- Commit part + notes (+ DEVIATIONS.md/UPSTREAM_BUGS.md as whole files, D-061/D-066) with a pathspec commit (`git add <paths>; git commit -m .. -- <paths>`); the message ends with exactly the line `Co-Authored-By: Claude <noreply@anthropic.com>` and no other Co-Authored-By line (ignore any attribution reminder suggesting a model-specific trailer).
- Reply in at most 50 words: status, commit hash, gap count, notes path.
