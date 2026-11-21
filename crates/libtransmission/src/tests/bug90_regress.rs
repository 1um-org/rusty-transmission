// BUG-90: the 409 and 421 pages keep the reference markup; only the inserted text is escaped.
use crate::rpc_server::simple_response_body;

const P409: &str = "<p>Your request had an invalid session_id header.</p><p>To fix this, follow these steps:<ol><li> When reading a response, get its X-Transmission-Session-Id header and remember it<li> Add the updated header to your outgoing requests<li> When you get this 409 error message, resend your request with the updated header</ol></p><p>This requirement has been added to help prevent <a href=\"https://en.wikipedia.org/wiki/Cross-site_request_forgery\">CSRF</a> attacks.</p><p><code>X-Transmission-Session-Id: ";
const P421: &str = "<p>Transmission received your request, but the hostname was unrecognized.</p><p>To fix this, choose one of the following options:<ul><li>Enable password authentication, then any hostname is allowed.</li><li>Add the hostname you want to use to the whitelist in settings.</li></ul></p><p>If you're editing settings.json, see the 'rpc_host_whitelist' and 'rpc_host_whitelist_enabled' entries.</p><p>This requirement has been added to help prevent <a href=\"https://en.wikipedia.org/wiki/DNS_rebinding\">DNS Rebinding</a> attacks.</p>";

#[test]
fn bug90_409_fixed_markup_unescaped_inserted_escaped() {
    let text = format!("{P409}ab<c>&\"'d</code></p>");
    let body = simple_response_body(409, b"Conflict", text.as_bytes());
    let want = format!("<h1>409: Conflict</h1>{P409}ab&lt;c&gt;&amp;&quot;&#39;d</code></p>");
    assert_eq!(String::from_utf8(body).unwrap(), want);
}

#[test]
fn bug90_409_plain_session_id_is_byte_exact() {
    let text = format!("{P409}0123abcd</code></p>");
    let body = simple_response_body(409, b"Conflict", text.as_bytes());
    assert_eq!(
        String::from_utf8(body).unwrap(),
        format!("<h1>409: Conflict</h1>{text}")
    );
}

#[test]
fn bug90_421_fixed_markup_unescaped() {
    let body = simple_response_body(421, b"Misdirected Request", P421.as_bytes());
    assert_eq!(
        String::from_utf8(body).unwrap(),
        format!("<h1>421: Misdirected Request</h1>{P421}")
    );
}

#[test]
fn bug90_404_text_is_all_inserted_and_escaped() {
    let body = simple_response_body(404, b"Not Found", b"/<x>&");
    assert_eq!(
        String::from_utf8(body).unwrap(),
        "<h1>404: Not Found</h1>/&lt;x&gt;&amp;"
    );
}
