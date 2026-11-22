// A105 regression test. Not translated from upstream; no line format, no ledger row.
// `tr_session::WebMediator::userAgent` is TR_NAME "/" SHORT_VERSION_STRING.
use crate::session::*;
use crate::version::*;

#[test]
fn a105_user_agent_is_name_slash_short_version() {
    let mediator = tr_session__WebMediator {
        session_: std::ptr::null_mut(),
    };
    let ua = mediator.userAgent().unwrap();
    let mut expected = TR_NAME.to_vec();
    expected.push(b'/');
    expected.extend_from_slice(SHORT_VERSION_STRING);
    assert_eq!(ua, &expected[..]);
    assert_eq!(ua, &b"Transmission/4.1.4"[..]);
}
