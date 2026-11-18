# UNS-07 partial (cell B51, D-5710)

What
- `tr_torrent__ResumeHelper<'a>` holds `&'a mut tr_torrent` (was `*mut`, Copy). Accessors `tor()` and `tor_mut()`. Its ~20 accessors lost their `unsafe`.
- `resume::load(helper, fields, ctor)` and `resume::save(helper)` take only the helper (aliasing: helper owns the exclusive borrow). resume.rs sub-loaders (`load_peers`, `load_dnd`, ...) take `&mut tr_torrent`. The one remaining pointer call is `tr_peerMgrAddPex` (peer_mgr.rs) plus the session deref in `load_from_file` and the slice-pointer sort in `load_filenames`.
- `VerifyMediator`: all derefs of `tor_` go through private `tor()` / `tor_mut()` (ctor `new(*mut ...)` unchanged).
- rpcimpl.rs set-location: `torrent_from_ptr_mut(tor).set_location(...)`.
- Tests: rename_test.rs builds a helper per use (a held `&mut` would be invalidated by the raw uses of `tor` between), callers adapted to the new call shape; new `resumeHelperSafePathRoundTrip` in resume_test.rs; BUG55C doc-test adapted.

Unsafe count (`grep -c unsafe`, base port 336b7d8a -> now)
- torrent.rs 264 -> 236; resume.rs 82 -> 7; rpcimpl.rs 152 -> 151; tests/rename_test.rs 5 -> 4; tests/resume_test.rs 25 -> 25.
- count-unsafe: MISSING 0.

Deferred
- tr_torrents owning `Box` (session.rs, peer_mgr.rs held by track A).
- session as parameter on start/stop/init/set_location (same files).
- VerifyMediator ctor type (caller in session.rs).
- `buildSearchPathArray` `&'static` casts: need a lifetime-carrying accessor on `tr_interned_string` (interned_string.rs).
Review (COORD 51): about 95 real removals; about 13 are funnelled (VerifyMediator::tor()/tor_mut(), rpcimpl torrent_from_ptr_mut) and do not count (D-608). grep -c totals: torrent.rs 264->236, resume.rs 82->7, rpcimpl.rs 152->151, rename_test.rs 5->4.
