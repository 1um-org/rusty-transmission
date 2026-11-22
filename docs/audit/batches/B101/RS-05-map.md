# RS-05 session: item map at 520bd0f3 (branch A98-RW)

Source: docs/audit/PLAN-units-rustify-dc.md RS-05 and docs/audit/review/session.md ("Rustification", "Simplification"); review line numbers re-located by symbol. All line numbers below are session.rs at 520bd0f3 unless a file is named. Forbidden (track C, `inflight-C.txt`, A98 numbers): session.rs 1941-1973, 1968, 2019-2027, 3800, 4525-4591 (BoundSocket::new/Drop, the driver), 6867-6871 (tr_sessionClose head), 8494 (`verifier_: Some(...)` in the constructor literal). Forbidden (track A): the WebMediator impl `4330-4459` (cookieFile .. now(), clamp at 4405-4421; its trait forwarding impl 636-660 and struct 594-634 are adjacent, avoid), and files peer_mgr.rs, torrent.rs, web.rs, rpcimpl.rs, daemon.rs, session_thread.rs, timer_ev.rs.

## Item table (18 items)

| # | Item | Where (520bd0f3) | Callers / other files | Done? | Group |
|---|------|------------------|-----------------------|-------|-------|
| 1 | `Field__MemberPtr` macro | session.rs 1257-1677 (61 marker structs+impls, pure, no `//\|` inside); session_alt_speeds.rs 165-240 (7); stats.rs 220-274 (10) | rpc_server.rs:213 already has a local `settings_member_ptr!` (precedent: RS-06) | not done in these 3 files (`grep macro_rules` finds only `rw18_trace!` in session.rs, none in alt_speeds/stats) | G1 |
| 2 | Non-`Option` subsystems | fields 3683-3703; ctor literal 8474-8492; set-up 8505-8518; close 6727-6735, 6769, 6832; uses see below | see per-field table | not done | REST (see below) |
| 3 | `TrScript` enum + `[ScriptSlot;3]` | session.rs 2211-2260 (useScript, useScript__2, setScript, script), 3167-3220 (scriptEnabledFlag/scriptFilename: `==` chains), 3741 (`script_c_: [CStrTemp;3]`), 5376-5380, 7844-7892 (4 tr_session*Script fns, `TR_ASSERT!(type_ < TR_SCRIPT_N_TYPES)` x4), 8441; transmission.rs 999-1013 (`pub struct TrScript(pub u8)` + 4 consts + `TR_SCRIPT_N_TYPES`) | torrent.rs 3995-3997, 4079, 4914, 6912 use only the consts `TR_SCRIPT_ON_TORRENT_*` and pass `TrScript` through: unchanged if the consts keep their names. tests/session_test.rs:169-171, 1051, 1141 use consts | not done | G2 |
| 4 | `CString` `*_c_` shadows | fields 3736-3743 (`incomplete_dir_c_`, `download_dir_c_`, `config_dir_c_`, `script_c_`, `blocklist_url_c_`, all `CStrTemp`); refresh at 2130, 2180, 2245, 2322, 5373-5380, 7616, 7878; readers 5871, 5887, 5947, 7625, 7891; init 8437-8441 | tests/rw18_regress.rs:538 reads `s.download_dir_c_.to_bytes()` (keep name or edit that line); torrent_ctor.rs:250/457/905 is a different struct (not ours) | not done (already `CStrTemp`, still hand-refreshed shadows) | G2 |
| 5 | closures instead of (fn, `*mut c_void`) | see callback table | see table | not done | G4 (+REST parts) |
| 6 | `tr_direction` match | session.rs sites: 2718-2730 (queueEnabled/queueSize), 3034-3070 (speed_limit, set_speed_limit, is_speed_limited), 5084, 6326, 7914, 7949 (`if dir == TR_DOWN {..} else {..}`), plus 6205/6291-6369 getters | `tr_direction` is `#[repr(transparent)] struct tr_direction(pub u8)` in transmission.rs:739-741, used in torrent.rs, peer_mgr.rs, bandwidth etc. | not done. Local `match dir { TR_DOWN => .., _ => .. }` in session.rs is safe (G3). Turning the type into a real two-variant enum touches transmission.rs and track A files: REST | G3 (match only); REST (type) |
| 7 | `select_nth_unstable_by` queue | session.rs 5026-5064 `queue_helpers::get_next_queued_torrents` (full `sort_unstable_by` 5047-5057, double `CompareQueuePosition.operator_call`) | called from on_queue_timer 5150+ only (and tests?) | not done | G3 |
| 8 | `retain` + `binary_search` | session.rs 6927-6975 `get_remaining_files` (merge loop 6941-6957; sorts the caller's `queue_order` in place at 6937) | one caller session.rs:7050 (session_load_torrents) | not done | G3 |
| 9 | 20-byte digest copy (TorrentInfo) | session.rs 4265-4300 `tr_session__LpdMediator::torrents`; tr_lpd.rs:68-74 `tr_lpd__Mediator__TorrentInfo { info_hash_str: [u8;40] }` | tr_lpd.rs 205, 1093-1200 | DONE: struct is `#[derive(Clone, Copy)]` with an owned `[u8;40]` copy (`[gap: stored string_view, now an owned 40-byte copy]`, tr_lpd.018); no `*const [u8]` anywhere in session.rs (`grep '\*const \[u8\]'` empty) | none |
| 10 | `make_subdir` helper | session.rs 8317-8375 (`makeDirLogged`, `makeResumeDir`, `makeTorrentDir`, `makeBlocklistDir`, `makeConfigDirLock`); callers 8408-8411; session.rs tests 8712-8724 (`dir_create_failure_is_logged`) call the three fns | no other file | not done (`grep make_subdir` empty) | G5 |
| 11 | user agent from version macro | session.rs 4355-4357 `userAgent`: literal `b"Transmission/4.1.4"` | inside WebMediator impl (4330-4459); `TR_NAME` at session.rs:27 | not done | REST: 4355-4357 (track A WebMediator range; also needs a version const, e.g. in version.rs, not located here) |
| 12 | stats `Default` | stats.rs 154 (`Zero` const), 309, 316, 405 (three `tr_session_stats { ratio: 0.0, .. all 0 }` literals), 49-50, 373; struct at transmission.rs:630-639 (`#[derive(Clone, Copy, Debug)]`, no Default) | `impl Default` can sit in stats.rs; keep `Zero` (ratio = TR_RATIO_NA) | not done (`grep 'impl Default for tr_session_stats'` empty) | G1 |
| 13 | session_test helpers | tests/session_test.rs: TEST_F propertiesApi 68-409 (five pasted set/get/C-getter round trips, e.g. 85-402; see 87-118 script, 131-157, 162-187, 191-209 groups), `while` counter 419 (peerId 410-487), key array repeated 622, 660, 721 (getDefaultSettingsIncludesSubmodules/honorsSettings/savesSettings 608-732), `&Vec<u8>` 812, `contains_key(path) as usize == 0` 909, sentinel `unwrap_or((-1.0,-1.0))` 992 | no other file; tests/session_alt_speeds_test.rs 263-314 is the plan's alt-speeds helper sibling (file has 362 lines; the tests there are 323-362 and the Simplification line is not in the RS-05 list; optional) | not done | G5 |
| 14 | hot spot `session_load_torrents` | session.rs 7014-7065 (load_func closure 7014-7045, queue loop 7047-7052, log 7054-7065) | callers: session.rs only via run_in_session_thread | not done (no let-else; two similar branches) | G3 |
| 15 | hot spot `bandwidthGroupRead` | session.rs 3887-3987 | caller session.rs ctor; tests/session_test.rs:992 | mostly done (let-else guards already present at 3891-3903). Left: three duplicated limit reads (upload_limit/download_limit, `read_limit(map,key)` helper) at about 3940-3965 | G3 |
| 16 | hot spot `on_queue_timer` | session.rs 5150-5210 | timer closure at ctor 8506-8520; inner callback pair 5198-5203 shared with item 5 | partial (let-else/continue already used); left: `is_some()` + `unwrap()` on `queue_start_callback_` 5198-5203 | G3 (item 5 part by G4, see order) |
| 17 | `Option`-subsystems `.expect`/`unwrap` sites tied to item 2 | 3126-3129, 6760, 6768, 6815, 6820, 7411 | see item 2 | n/a | REST |
| 18 | `TrScript` assert `type_ < TR_SCRIPT_N_TYPES` | 7849, 7861, 7873, 7887 | | with item 3 | G2 |

## Item 2: per-field table (can the field become non-Option?)

| Field (decl 3683-3703) | closes/clears it? | Other sets or takes | Users outside session.rs |
|---|---|---|---|
| `verifier_` (3683) | yes: closeImplPart1 6727 `= None`; uses 5450 (`unwrap`), 8075, 8095 (`if let` / map, guarded) | ctor literal 8492 `Some(tr_verify_worker::new())` (FORBIDDEN line 8494 region) | none |
| `rpc_server_` (3687) | yes: 6731 `= None`; 7703, 7717 are `if let`/`map_or` on purpose (guard from upstream `session.cc:1919`) | ctor literal 8488 `None`, set 8518 `Some(..)` | tests: bug80_regress.rs 31/108/118, bug80b_regress.rs 20/35/56 (`.rpc_server_ ... unwrap`) |
| `announcer_` (3689) | yes: 6832 `= None`; 6760, 6820 `.expect`, 7411 `unwrap` | ctor 8486 `None`, set 8516 | torrent.rs 4300, 4525, 4585, 5179, 7267 (A: `unwrap`); announcer.rs 1924, 3417, 3561 (`is_some`); tests rw20c_regress.rs 39/892, rw20b_regress.rs 25, announcer_test.rs 614 |
| `cache` (3694) | yes: 6769 `= None`; 8133-8211 all `if let`/`let ... else` | ctor 8482 `None`, set 8509 | tests cache_test.rs 24, cache_session_thread_test.rs 37/125/128/154/203/255-258, rw18_regress.rs 1507/1518/1747/1802 |
| `web_` (3695) | no `= None` anywhere (shut down by `startShutdown` 6768) | ctor 8481 `None`, set 8508; `is_some()` guard at 3126 mirrors upstream `if (web_)` | none outside session.rs |
| `port_forwarding_` (3703) | yes: 6735 `= None`; uses 5649, 6092, 7490, 7504 `unwrap` | ctor 8474 `None`, set 8505 | none |

Verdict: five of six are cleared in close (stay `Option`, or use `take()` there); `web_` is the only never-cleared one, but all six are built after the `Box` exists (they need `this`), so a non-`Option` field needs the constructor restructured (8431-8520, which holds forbidden line 8494). The whole item is a REST (needs one owner of the ctor plus track A for torrent.rs/announcer.rs). Safe sub-step for later: none that is behaviour-free inside the allowed ranges.

## Item 5: callback pairs (every setter and caller)

Pairs inside session.rs: `queue_start_callback_`/`queue_start_user_data_` (setter 2480-2489, call 5198-5203, init 8444), `idle_limit_hit_*` (setter 2497-2501, invoke 2510-2521), `ratio_limit_hit_*` (2531-2535, invoke 2546-2555), `got_metadata_*` (2565-2569, invoke 2580-2589), `completeness_func_*` (2599-2603, invoke 2613-2623), `alt_speed_active_changed_func_*` (setter `tr_sessionSetAltSpeedFunc` 6529-6531, invoke 6262-6267), `rpc_func_` Mutex pair (BUG-89, setter `tr_sessionSetRPCCallback` 7726-7735, invoke 2961-2971, ctor 8406-8455, `tr_sessionInitWithRPCCallback` 4869-4916), BoundSocket `(cb_, cb_data_)` (type 182, struct 222-223, `onCanRead` 201-206, `onIncomingPeerConnection` 4500, `emplace_listener` 5413-5420, 5465). Fields 3721-3734. C-style wrappers 8236-8269 (queue start, ratio, idle, metadata, completeness). Fn type aliases in transmission.rs 598 (`tr_rpc_func`), 815 (`tr_altSpeedFunc`), 1577 (completeness), 1580, 1583, 1602, and session.rs 2480.

Callers outside session.rs (all grep-verified, no C caller):
- daemon.rs:827 `tr_sessionInitWithRPCCallback(.., Some(on_rpc_callback), stop_arg)` (daemon.rs 647 comment/RPC user data, 823): track A file: REST for the RPC pair.
- tests/move_test.rs 172, 289 (Completeness); tests/rw18_regress.rs 850, 873, 1231, 1244 (AltSpeedFunc), 1094, 1103 (RPCCallback), 2139, 2167 (Metadata), 2314-2954 (Completeness, 20 call sites); tests/rw15e_regress.rs 281, 302, 377, 404 (RatioLimitHit); tests/rw31d_web_listener.rs 760 (RPCCallback); tests/bug86_regress.rs 125-158 (ratio, idle), 180-507, 797-870 (Completeness, QueueStart), 559, 580, 802-804 (RPC), 351-458 (Completeness).
- transmission.rs 610, 818, 967, 1599, 1611, 1621, 1631 `pub use` re-exports (signature-neutral).
Scope for G4: the five non-RPC pairs plus AltSpeedFunc (no non-test caller outside session.rs). REST: RPC pair (daemon.rs, track A), BoundSocket pair (forbidden 4525-4591), and `tr_session__BoundSocket__IncomingCallback`.

## Groups (disjoint, session.rs ranges at 520bd0f3)

- **G1 field macros + stats Default**: session.rs 1257-1677; session_alt_speeds.rs 165-240; stats.rs 220-274, plus stats Default at stats.rs 154, 309, 316, 405 and transmission.rs untouched. Local `macro_rules!` per file (precedent rpc_server.rs:213). Tests: settings_test, session_alt_speeds_test, stats test, GRPC. Parallel with everything.
- **G2 TrScript enum + CString shadows**: session.rs 2130, 2180, 2205-2260, 2322, 3167-3220, 3736-3743 (struct fields), 5371-5380, 5871-5947 (only the three `*_c_` getters at 5871, 5887, 5947), 7616-7625, 7844-7892, 8437-8441; transmission.rs 999-1013 (consts keep their names so torrent.rs is untouched); tests/rw18_regress.rs:538 if the field is renamed. Run before G4 (8437-8441 vs 8444-8457 are adjacent lines in the ctor literal).
- **G3 queue/direction/list/hot spots**: session.rs 2718-2730, 3034-3070, 3887-3987, 5026-5064, 5084, 5150-5210 (without the callback lines 5198-5203 if G4 runs in parallel), 6324-6330, 6927-6975, 7014-7065, 7912-7960. Tests: GRPC, session_test (load torrents), queue tests.
- **G4 callbacks as closures (five pairs + alt speed)**: session.rs 2480-2623, 3721-3734, 5198-5203, 6262-6267, 6529-6531, 8236-8269, 8444-8457; transmission.rs 815, 1577-1602 type aliases; tests move_test.rs, rw18_regress.rs, rw15e_regress.rs, bug86_regress.rs (call sites above, behaviour unchanged). After G2 (ctor literal) and with the 5198-5203 hunk agreed with G3 (give those 6 lines to G4 only).
- **G5 make_subdir + session_test helpers**: session.rs 8317-8375, 8408-8411, 8712-8724 (existing test, keep the three calls or switch to `make_subdir` and list it); tests/session_test.rs 68-409, 419, 622, 660, 721, 812, 909, 992 (every changed line of an existing test listed with its reason). Parallel with G1, G3; before/after G2 and G4 no overlap (8408-8411 is far from 8437).

Order: G1, G3, G5 in parallel first; G2 then G4 (G2 first), or G2 and G4 in parallel if the ctor literal edits are rebased by hand.

## REST list

1. Non-`Option` subsystems (item 2): needs constructor restructure at 8431-8520 incl. forbidden 8494, and track A torrent.rs 4300/4525/4585/5179/7267; announcer.rs 1924/3417/3561; many tests.
2. User agent from version macro (item 11): session.rs 4355-4357, inside the WebMediator impl 4330-4459 (track A).
3. RPC callback pair as closure (item 5): daemon.rs:827 (track A), session.rs 2961-2971, 4869-4916, 7726-7735, 8406-8455; test rw31d_web_listener.rs:760.
4. BoundSocket `(cb, cb_data)` (item 5): session.rs 182, 222-223, 4540-4591 (forbidden 4525-4591), 5413-5420.
5. `tr_direction` as a real enum (item 6): transmission.rs:739-741 plus track A users.
6. Dead code items of the review (session.rs 1182, 1974-1978 forbidden 1941-1973 adjacent, 2420-2424) are not RS-05 (dead-code unit); not mapped.

Already done: item 9 (digest copy); item 15 mostly (let-else done, only `read_limit` left).
