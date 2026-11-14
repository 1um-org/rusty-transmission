# RF3d-3 applied (residuals of VC3d-2 and VC3d-1)

## VC3d-2
- tr_lpd.rs `if constexpr` (746/779): **done**, DEV tr_lpd.017. Glue traits `tr_lpd__IfConstexprIpv6only` and `tr_lpd__IfConstexprJoin` over marker `tr_lpd_Af<const P: u8>`, one impl each for TR_AF_INET and TR_AF_INET6 (tr_lpd.rs:885 onward, after initImpl). The `//|` lines stay in initImpl; call sites at 749 and 780 (`run()` returning false mirrors upstream `return false`); gap tags removed. The final event_new (869) reads the socket from `mcast_sockets_` because the `sock` reference cannot be live across `&mut self` passed to the glue.
- tr_utp.rs:148 `utp_on_accept`: **done**, DEV tr_utp.009. Now `unsafe fn utp_on_accept(session: *mut tr_session, ..)` (147-149); calls at 159 (allowsUTP, limit_reached), 178 (addIncoming, transient), caller at 236 passes `session` raw. No `&mut` is live across utp_close.
- tr_lpd.rs:1341 duration_cast: **done** (record only): gap tag now states shim::duration_cast is generic and not const-callable on stable (D-072(2)), the 5 s must be re-derived if DosInterval changes, shim follow-up is a non-generic `const fn` for seconds.
- 49/47 unsafe/SAFETY: **explained, nothing missing**. Lines tr_lpd.rs:1207 and :1225 each hold two `unsafe` tokens under one SAFETY comment; count-unsafe has no MISSING.

## VC3d-1 (port_forwarding.rs)
- :454-491 `&mut self` across mediator callbacks: **done**, DEV port_forwarding.007. `natPulse` (436-437) and `onTimer` (374-375) are `unsafe fn(this: *mut Self, ..)` using `(*this).field` place expressions only; callers at 198, 266 (stopForwarding) pass `self as *mut Self`; `onTimer` calls `Self::natPulse(this, ..)`.
- :288-292 timer closure provenance: **partly done**. The closure (295-296) no longer forms a fresh `&mut`; it calls `Self::onTimer(this__p)`. The pointer still derives from the `&mut self` of startTimer; strict stacked-borrows provenance across later `&mut self` calls is documented in the SAFETY line and left to the Miri pass (RULEBOOK 12). Not changed further because the object is a `Box<dyn tr_port_forwarding>` created by the factory and a stable raw self pointer would need the factory and trait redesigned.
- :289 cosmetic indentation: **done**.

Evidence: ci-logs/ci-run-p2w3-RF3d-3.log `CI PASSED` (line-check OK for the three files, unsafe=1471 SAFETY=1458, MISSING 0); ci-logs/cargo-test-p2w3-RF3d-3.log (402 passed, 0 failed, 9 ignored, libtransmission); ci-logs/pass-compare-p2w3-RF3d-3.txt 274/274.
