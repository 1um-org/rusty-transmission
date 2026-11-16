# crates/libtransmission/src/session.rs lines 4108-5485
lines: 1378 | unsafe: 102

## BUG?
- crates/libtransmission/src/session.rs:5340,5365 — `bound_ipv4_`/`bound_ipv6_` are assigned `Some(BoundSocket::new(...))`, so the new listener binds before the old one is dropped; C++ `optional::emplace` destroys the old socket first, so a same-port rebind fails with EADDRINUSE and `BoundSocket::new` (4497-4500) silently returns an unusable listener.
- crates/libtransmission/src/session.rs:5415 — `&mut *this` forms a full `&mut tr_session` while the comments at 5410-5412 say no `&mut` is held across the re-entrant call, contradicting the D-115 rule the function relies on.
- crates/libtransmission/src/session.rs:4447,4456 — `&mut *session` is created from the libevent `void*` and `&*session` is taken inside the argument list of `(*session).addIncoming(...)`, giving overlapping mutable and shared borrows of `tr_session` (aliasing hazard).
- crates/libtransmission/src/session.rs:4842,4847,4853 — the main thread reads `data.done_cv` (4853) while the session thread holds `&mut *data__p` (4847) for the same `init_data`, a Stacked Borrows aliasing hazard.
- crates/libtransmission/src/session.rs:5103,5107 — the save timer snapshots raw `*mut tr_torrent` pointers and dereferences them after `save_resume_file()` re-enters the session, with no liveness recheck between iterations (deviation session.554).
- crates/libtransmission/src/session.rs:4818,4821 — `value_if::<bool>(TR_KEY_message_level)` reads an integer key as bool, so any level above 1 collapses to 1; preserved from upstream (UB-session-551).
- crates/libtransmission/src/session.rs:4486,4512 — the `event_new` result is never checked, and a null `ev_` is passed straight to `event_add`; the C++ has the same unchecked call.
- crates/libtransmission/src/session.rs:4671,4672 — parse errors from `settings.json` are silently dropped (`if file_settings.is_some()`), matching upstream but losing the error.
- crates/libtransmission/src/session.rs:4635,5193,5403,5472 — `unwrap()` on `rpc_server_`, `port_forwarding_` and `verifier_` panics where C++ dereferences unchecked; the `on_now_timer` unwrap at 4896 is only guarded by a debug-only TR_ASSERT.
- crates/libtransmission/src/session.rs:4230 — a raw `*const [u8]` view into torrent-owned info-hash storage is stored in `TorrentInfo` with no lifetime, valid only while the torrent is alive.

## UNSAFE
- crates/libtransmission/src/session.rs:4115,4136,4155,4180,4215,4259,4281,4313,4333,4353,4357,4371,4382 — removable-with-refactor (give the mediators a safe session accessor or handle in place of the raw `session_` back-pointer) — each dereferences `session_` to reach torrents(), configDir(), bind_address(), unique_lock() or run_in_session_thread(), with the same copy-pasted SAFETY comment.
- crates/libtransmission/src/session.rs:4120,4158,4183,4200,4224,4230,4233,4236,4239,4264,4360,4916,4986,4998,5107 — removable-with-refactor (the torrent container yields `&mut tr_torrent` or handles instead of `*mut tr_torrent`) — each dereferences a raw torrent pointer taken from the session container; 4224 and 4233 both read activity.
- crates/libtransmission/src/session.rs:4402,4416,4430,4584,4708 — FFI-required — C ABI `tr_session*` entry points, plus `cstr_to_sv` on the caller's C config dir.
- crates/libtransmission/src/session.rs:4485,4512,5146,5168,5250 — FFI-required — libevent `event_new`/`event_add`, libc `signal`/`umask`, and `tr_utp_init`.
- crates/libtransmission/src/session.rs:4447,4456 — FFI-required — libevent callback receiving the session as `void*`, then `tr_netAccept` and `addIncoming` (aliasing noted in BUG?).
- crates/libtransmission/src/session.rs:4497,4500,4515 — removable-with-refactor (`Box::new` then use its stable address for the event, dropping the `Box::into_raw`/`from_raw` round trip) — deref of `this_ptr` only to read `socket_` and rebox.
- crates/libtransmission/src/session.rs:4550,5268,5276 — removable-with-refactor (plain field or RefCell in place of the `UnsafeCell` behind `ip_cache_`) — `(*ip_cache_.get())` to call bind_addr/update_addr.
- crates/libtransmission/src/session.rs:4840,4844,4847,4853 — removable-with-refactor (scoped thread or channel handing owned data to the session thread, instead of raw `data__p` and the condvar handoff) — session-thread init handoff through raw pointers.
- crates/libtransmission/src/session.rs:4866,4869,4878,4896,5034,5044,5052,5057,5064,5067,5069,5089,5093,5103,5113,5116,5127,5133 — removable-with-refactor (take `&mut self` or a guarded handle instead of `this: *mut tr_session`) — the timer, queue and save entry points and `initImpl` take a raw receiver and deref it once per field access.
- crates/libtransmission/src/session.rs:5214,5227,5285,5293,5312,5314,5316,5333,5336,5338,5340,5358,5361,5363,5365,5383,5385,5403,5411,5413,5415,5434,5436,5439,5449,5455,5457,5459,5462,5472,5480,5482 — removable-with-refactor (split the settings diff into per-setting handlers that take explicit `&mut` fields, with re-entrant calls deferred) — `setSettings__2` takes a raw `this` from `&mut self` because of re-entrant calls, so every field access is its own unsafe block.
- crates/libtransmission/src/session.rs:5297 — removable-trivially — the `force && settings_.peer_port_random_on_start` read happens on the same value as `new_settings` cloned at 5227, so `new_settings.peer_port_random_on_start` suffices.

## RUSTIFY
- crates/libtransmission/src/session.rs:4448,4450 — `is_some()` then `unwrap()` on `incoming_info`; use `if let Some((socket_address, sock))`.
- crates/libtransmission/src/session.rs:4563,5001 — `is_some() && unwrap()` pairs; use `is_some_and(...)`.
- crates/libtransmission/src/session.rs:4603,4607,4617 — `if map.is_some()` then `map.unwrap()`; use `if let Some(map)`.
- crates/libtransmission/src/session.rs:4653,4655,4657 — `app_defaults.is_some() && app_defaults.unwrap()...`; use `if let Some(...)`.
- crates/libtransmission/src/session.rs:4672,4674,4676 — `file_settings.is_some()` then `as_mut().unwrap()` / `as_ref().unwrap()`; use `if let Some(mut file_settings)`. Same pattern at 4722-4726.
- crates/libtransmission/src/session.rs:4813,4818,4819,4821 — `settings_map` and `val` each checked with `is_some()` then `unwrap()`; use nested `if let`.
- crates/libtransmission/src/session.rs:4758,4765 — `let mut this = Self {...}; this`; return the struct literal directly.
- crates/libtransmission/src/session.rs:4760,4761 — `init_data` stores raw `*const [u8]` and `*const tr_variant` with no lifetime; use a `struct init_data<'a>` with `&'a` fields.
- crates/libtransmission/src/session.rs:4478,4500,4515 — `Box::into_raw(Box::new(..))` and `Box::from_raw` round trip used only to get a stable address; `Box::new` plus a raw pointer to its contents is enough.
- crates/libtransmission/src/session.rs:4569,4570,4572 — `TR_ASSERT_MSG(false)` followed by `return tr_address::new()` returns a default sentinel; `unreachable!()` expresses the intent.
- crates/libtransmission/src/session.rs:4125,4158 — sentinels (zero digest, empty Vec) returned for a missing torrent; `Option` would make the absence explicit.
- crates/libtransmission/src/session.rs:4931,4939 — `partial_sort` becomes a full `sort_unstable_by` whose closure calls `CompareQueuePosition` twice per comparison; use `select_nth_unstable_by` then sort the prefix, with one `Ordering` from one comparison.
- crates/libtransmission/src/session.rs:5040,4981,5057 — `[TR_UP, TR_DOWN].iter().copied()` and `.iter().copied()` loops; iterate arrays and slices directly.
- crates/libtransmission/src/session.rs:5010,5024 — `wrapping_add(1)` on a count and `wrapping_sub` obscure that no overflow can occur; plain `+=` and `-` read more clearly.
- crates/libtransmission/src/session.rs:5064,5067,5069 — `queue_start_callback_` checked with `is_some()` then read again with `unwrap()`; one `if let Some(cb)` read suffices.
- crates/libtransmission/src/session.rs:5217,5227,5228 — `mem::swap` then a full `Settings` clone to avoid a borrow; `mem::replace` yields `old_settings` and the new value can be borrowed directly.
- crates/libtransmission/src/session.rs:4623,4641,4685 — redundant trailing `return x;` after the tail expression.
- crates/libtransmission/src/session.rs:4639 — `tr_variantDictAddInt(Some(&mut settings), ...)` wraps a non-optional `&mut` in `Some`.
- crates/libtransmission/src/session.rs:4382 — the closure re-wraps `func` just to rebind `response` (`let mut func = func; func(&response)`).

## DRY / YAGNI / KISS
- crates/libtransmission/src/session.rs:4136,4155,4180,4259,4357 — the same `unsafe { (*self.session_)... }` and SAFETY comment is pasted about ten times; one accessor would replace them.
- crates/libtransmission/src/session.rs:4221,4222,4224,4228,4230,4233,4236,4239 — `TorrentInfo` is built with a placeholder null slice and `activity` is read twice (4224 and 4233), then each field is overwritten; build it once.
- crates/libtransmission/src/session.rs:4596,4598,4600 — three identical `ret.merge(&tr_variant::new__2(X::new().save()))` lines; use a loop or helper.
- crates/libtransmission/src/session.rs:4302 — `Some(&b"Transmission/4.1.4"[..])` hardcodes the version string instead of deriving it from the same constant as `TR_NAME`/`SHORT_VERSION_STRING` in C++ (4301).
- crates/libtransmission/src/session.rs:5331-5348,5356-5373 — the IPv4 and IPv6 bind blocks are near-identical; one helper parameterised by family and slot would replace both.
- crates/libtransmission/src/session.rs:5266-5277 — the two `ip_cache.update_addr` blocks differ only by family; a loop over families would replace them.
- crates/libtransmission/src/session.rs:5232-5288 — about a dozen `if force || new != old` checks follow the same shape; a small macro or helper would make the ladder readable.
- crates/libtransmission/src/session.rs:4382 — `WebMediator::run` wraps `func` in an extra closure whose only job is to pass `response` through.

## COMPLEXITY
- crates/libtransmission/src/session.rs:5211 `setSettings__2` — about 30 decision points (roughly a dozen `force ||` guards, the ternary at 5297, the tcp if/else with nested ifs at 5331/5356, the udp, lpd and dht chains), nesting depth 3.
- crates/libtransmission/src/session.rs:4956 `count_queue_free_slots` — about 7 decision points, nesting depth 3 (for, if, if).
- crates/libtransmission/src/session.rs:5034 `on_queue_timer` — about 5 decision points, nesting depth 4 (for, for, if, if).
- crates/libtransmission/src/session.rs:4789 `tr_sessionInit` — about 4 decision points, nesting depth 3 (block, if-let, nested block with if).
- crates/libtransmission/src/session.rs:4647 `tr_sessionLoadSettings` — about 4 decision points, nesting depth 3.
- crates/libtransmission/src/session.rs:4910 `get_next_queued_torrents` — 2 decision points, low.

## REWRITE?
yes — `setSettings__2` (5211-5483) is a 270-line re-entrant diff ladder driven by a raw `this` pointer with about 34 unsafe blocks; the rest of this range is mechanical FFI wrapping and can be kept with the cleanups above.
