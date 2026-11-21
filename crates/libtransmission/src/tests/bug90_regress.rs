// BUG-90: the 409, 421 and web-UI-missing 404 pages keep the reference markup; only the inserted text is escaped.
// Black-box: every test goes over a socket (rw31d_common helpers), none calls an internal function.
use super::rw31d_common::*;
use super::test_fixtures::Sandbox;
use super::utils_test::EnvGuard;
use crate::quark::*;

const P409: &str = "<p>Your request had an invalid session_id header.</p><p>To fix this, follow these steps:<ol><li> When reading a response, get its X-Transmission-Session-Id header and remember it<li> Add the updated header to your outgoing requests<li> When you get this 409 error message, resend your request with the updated header</ol></p><p>This requirement has been added to help prevent <a href=\"https://en.wikipedia.org/wiki/Cross-site_request_forgery\">CSRF</a> attacks.</p><p><code>X-Transmission-Session-Id: ";
const P421: &str = "<p>Transmission received your request, but the hostname was unrecognized.</p><p>To fix this, choose one of the following options:<ul><li>Enable password authentication, then any hostname is allowed.</li><li>Add the hostname you want to use to the whitelist in settings.</li></ul></p><p>If you're editing settings.json, see the 'rpc_host_whitelist' and 'rpc_host_whitelist_enabled' entries.</p><p>This requirement has been added to help prevent <a href=\"https://en.wikipedia.org/wiki/DNS_rebinding\">DNS Rebinding</a> attacks.</p>";

const P404_WEB: &str = "<p>Couldn't find Transmission's web interface files!</p><p>Users: to tell Transmission where to look, set the TRANSMISSION_WEB_HOME environment variable to the folder where the web interface's index.html is located.</p><p>Package Builders: to set a custom default at compile time, #define PACKAGE_DATA_DIR in libtransmission/platform.c or tweak tr_getClutchDir() by hand.</p>";

#[test]
fn bug90_409_fixed_markup_unescaped_inserted_escaped() {
    // the reply inserts the server's own session id (hex), so the escaping of inserted text is checked on the id the
    // reply carries: the fixed markup must be byte-exact and the id must appear verbatim
    let s = RpcSession::start(|_| {});
    let r = one_response(&roundtrip(
        s.port,
        &http11("GET", "/transmission/rpc", &[], b""),
    ));
    let id = r.header("X-Transmission-Session-Id").unwrap().to_string();
    let want = format!("<h1>409: Conflict</h1>{P409}{id}</code></p>");
    assert_eq!(r.body_str(), want);
    assert!(
        r.body_str().contains("<ol><li>")
            && r.body_str().contains("<a href=\"https://en.wikipedia.org")
    );
}

#[test]
fn bug90_409_plain_session_id_is_byte_exact() {
    let s = RpcSession::start(|_| {});
    let id = s.session_id();
    let r = one_response(&roundtrip(
        s.port,
        &http11(
            "POST",
            "/transmission/rpc",
            &[("X-Transmission-Session-Id", "bad")],
            b"{}",
        ),
    ));
    assert_eq!(r.status, 409, "{r:?}");
    assert_eq!(
        r.header("X-Transmission-Session-Id").map(str::to_string),
        Some(id.clone())
    );
    assert_eq!(
        r.body_str(),
        format!("<h1>409: Conflict</h1>{P409}{id}</code></p>")
    );
}

#[test]
fn bug90_421_fixed_markup_unescaped() {
    let s = RpcSession::start(|m| {
        m.insert_or_assign(TR_KEY_rpc_host_whitelist_enabled, true);
        m.insert_or_assign(TR_KEY_rpc_host_whitelist, b"only.this.example".to_vec());
    });
    let r = one_response(&roundtrip(
        s.port,
        &http11(
            "POST",
            "/transmission/rpc",
            &[("Host", "other.example")],
            b"{}",
        ),
    ));
    assert_eq!(r.status, 421, "{r:?}");
    assert_eq!(
        r.body_str(),
        format!("<h1>421: Misdirected Request</h1>{P421}")
    );
}

#[test]
fn bug90_404_text_is_all_inserted_and_escaped() {
    let s = RpcSession::start(|_| {});
    let id = s.session_id();
    let r = one_response(&roundtrip(
        s.port,
        &http11(
            "GET",
            "/transmission/<x>&",
            &[("X-Transmission-Session-Id", &id)],
            b"",
        ),
    ));
    assert_eq!(r.status, 404, "{r:?}");
    assert_eq!(
        r.body_str(),
        "<h1>404: Not Found</h1>/transmission/&lt;x&gt;&amp;"
    );
}

/// The web-UI-missing 404 page is fixed markup with no inserted text: byte-exact as the reference
/// (upstream/libtransmission/rpc-server.cc:312), nothing escaped.
#[test]
fn bug90_404_web_ui_missing_is_fixed_markup_unescaped() {
    for system in [
        "/usr/local/share/transmission/public_html/index.html",
        "/usr/share/transmission/public_html/index.html",
    ] {
        if std::path::Path::new(system).exists() {
            eprintln!("bug90: skipped, a system web directory exists ({system})");
            return;
        }
    }
    let empty = Sandbox::new();
    let dir = String::from_utf8(empty.path().clone()).unwrap();
    let rs = {
        let _a = EnvGuard::unset("CLUTCH_HOME");
        let _b = EnvGuard::unset("TRANSMISSION_WEB_HOME");
        let _c = EnvGuard::set("XDG_DATA_HOME", &dir);
        let _d = EnvGuard::set("XDG_DATA_DIRS", &dir);
        let _e = EnvGuard::set("HOME", &dir);
        RpcSession::start(|_| {})
    };
    let r = one_response(&roundtrip(
        rs.port,
        &http11("GET", "/transmission/web/", &[], b""),
    ));
    assert_eq!(r.status, 404, "{r:?}");
    assert_eq!(r.body_str(), format!("<h1>404: Not Found</h1>{P404_WEB}"));
}
