// RW-31d phase 2 stage S1: codec-level unit tests of crates/libtransmission/src/rpc_http.rs (the 1:1 port of the evhttp
// codec paths). Additions on top of the phase-1 black-box reuse of regress_http.c (rw31d_evhttp_*.rs, design 1.2 A).
// Where a libevent regress case hits a ported path it is reused here and named in the test's comment (regress_http.c,
// regress_buffer.c, regress_util.c, upstream/third-party/libevent/test); the other expectations are the C behaviour
// read from the cited http.c lines (and checked against the evhttp build by rw31d_codec_golden.rs).
use crate::rpc_http::*;

/// Runs the read path of one request over `raw` as the evhttp connection does (evhttp_read_cb with all of `raw`
/// buffered): returns the action, the request and the connection output (a 100 Continue line, if any).
fn read_all(raw: &[u8]) -> (ReadAction, EvhttpRequest, Vec<u8>, Vec<u8>) {
    let mut buf = raw.to_vec();
    feed(&mut buf)
}

fn feed(buf: &mut Vec<u8>) -> (ReadAction, EvhttpRequest, Vec<u8>, Vec<u8>) {
    let mut req = EvhttpRequest::new_incoming();
    let mut state = EvconState::ReadingFirstline;
    let mut out = Vec::new();
    let act = evhttp_read_firstline(&mut state, &mut req, buf, &mut out);
    let rest = buf.clone();
    (act, req, out, rest)
}

/// Feeds `raw` one byte at a time (the slow writer of P19), dispatching on the connection state as evhttp_read_cb.
fn read_bytewise(raw: &[u8]) -> (ReadAction, EvhttpRequest, Vec<u8>) {
    let mut req = EvhttpRequest::new_incoming();
    let mut state = EvconState::ReadingFirstline;
    let mut out = Vec::new();
    let mut buf = Vec::new();
    let mut act = ReadAction::More;
    for &c in raw {
        buf.push(c);
        act = match state {
            EvconState::ReadingFirstline => {
                evhttp_read_firstline(&mut state, &mut req, &mut buf, &mut out)
            }
            EvconState::ReadingHeaders => {
                evhttp_read_header(&mut state, &mut req, &mut buf, &mut out)
            }
            EvconState::ReadingBody => evhttp_read_body(&mut state, &mut req, &mut buf),
            EvconState::ReadingTrailer => evhttp_read_trailer(&mut req, &mut buf),
        };
        if act != ReadAction::More {
            break;
        }
    }
    (act, req, out)
}

fn hdr<'a>(req: &'a EvhttpRequest, key: &str) -> Option<&'a str> {
    evhttp_find_header(&req.input_headers, key.as_bytes()).map(|v| std::str::from_utf8(v).unwrap())
}

/// The bytes of a reply with its Date value replaced by "<date>" (the only part of an evhttp reply that changes).
pub(crate) fn mask_date(bytes: &[u8]) -> Vec<u8> {
    let Some(start) = bytes.windows(8).position(|w| w == b"\r\nDate: ") else {
        return bytes.to_vec();
    };
    let vstart = start + 8;
    let vend = vstart
        + bytes[vstart..]
            .windows(2)
            .position(|w| w == b"\r\n")
            .unwrap();
    let mut out = bytes[..vstart].to_vec();
    out.extend_from_slice(b"<date>");
    out.extend_from_slice(&bytes[vend..]);
    out
}

// ---- buffer.c evbuffer_readln(EVBUFFER_EOL_CRLF) ----

/// regress_buffer.c `test_evbuffer_readln` (1387), its "Test EOL_CRLF" part (1430-1458), unmodified data and order.
#[test]
fn rw31d_codec_readln_crlf_regress_buffer() {
    let mut evb = b"Line with\rin the middle\nLine with good crlf\r\n\nfinal\n".to_vec();
    assert_eq!(
        evbuffer_readln_crlf(&mut evb).unwrap(),
        b"Line with\rin the middle"
    );
    assert_eq!(
        evbuffer_readln_crlf(&mut evb).unwrap(),
        b"Line with good crlf"
    );
    assert_eq!(evbuffer_readln_crlf(&mut evb).unwrap(), b"");
    assert_eq!(evbuffer_readln_crlf(&mut evb).unwrap(), b"final");
    evb.extend_from_slice(b"x");
    assert_eq!(evbuffer_readln_crlf(&mut evb), None);
    assert_eq!(evb, b"x", "a failed readln removes nothing");
}

/// evbuffer_readln keeps NUL bytes (it copies n_to_copy bytes, buffer.c 1711) and cuts only one CR before the LF.
#[test]
fn rw31d_codec_readln_crlf_nul_and_double_cr() {
    let mut evb = b"a\0b\r\r\n\r\nrest".to_vec();
    assert_eq!(evbuffer_readln_crlf(&mut evb).unwrap(), b"a\0b\r");
    assert_eq!(evbuffer_readln_crlf(&mut evb).unwrap(), b"");
    assert_eq!(evb, b"rest");
    let mut lf_only = b"\n".to_vec();
    assert_eq!(evbuffer_readln_crlf(&mut lf_only).unwrap(), b"");
    assert!(lf_only.is_empty());
}

// ---- evutil_time.c evutil_date_rfc1123 ----

/// regress_util.c `test_evutil_date_rfc1123` (1537) with its table `date_rfc1123_cases` (1504-1534), the struct tm
/// built by gmtime_r as `create_tm_from_unix_epoch` does; and the too-small-buffer case (datelen 8 -> "Thu, 01").
#[test]
fn rw31d_codec_date_rfc1123_regress_util() {
    let (_, small) = evutil_date_rfc1123(8, Some(&gmtime(0)));
    assert_eq!(small, b"Thu, 01");
    let cases: &[(i64, &str)] = &[
        (0, "Thu, 01 Jan 1970 00:00:00 GMT"),
        (946684799, "Fri, 31 Dec 1999 23:59:59 GMT"),
        (946684800, "Sat, 01 Jan 2000 00:00:00 GMT"),
        (981072000, "Fri, 02 Feb 2001 00:00:00 GMT"),
        (1015113600, "Sun, 03 Mar 2002 00:00:00 GMT"),
        (1049414400, "Fri, 04 Apr 2003 00:00:00 GMT"),
        (1083715200, "Wed, 05 May 2004 00:00:00 GMT"),
        (1118016000, "Mon, 06 Jun 2005 00:00:00 GMT"),
        (1152230400, "Fri, 07 Jul 2006 00:00:00 GMT"),
        (1186531200, "Wed, 08 Aug 2007 00:00:00 GMT"),
        (1220918400, "Tue, 09 Sep 2008 00:00:00 GMT"),
        (1255132800, "Sat, 10 Oct 2009 00:00:00 GMT"),
        (1289433600, "Thu, 11 Nov 2010 00:00:00 GMT"),
        (1323648000, "Mon, 12 Dec 2011 00:00:00 GMT"),
        (4294967296, "Sun, 07 Feb 2106 06:28:16 GMT"),
        (253402300799, "Fri, 31 Dec 9999 23:59:59 GMT"),
        (1456704000, "Mon, 29 Feb 2016 00:00:00 GMT"),
        (1435708800, "Wed, 01 Jul 2015 00:00:00 GMT"),
        (1481866376, "Fri, 16 Dec 2016 05:32:56 GMT"),
    ];
    for &(t, want) in cases {
        let (n, date) = evutil_date_rfc1123(30, Some(&gmtime(t)));
        assert_eq!(std::str::from_utf8(&date).unwrap(), want, "t = {t}");
        assert_eq!(n as usize, want.len());
    }
}

/// The Rust gmtime stands in for libc gmtime_r: it agrees with the libc conversion (shim::fmt_strftime_gmt) over a
/// spread of times, negative ones included.
#[test]
fn rw31d_codec_gmtime_matches_libc() {
    let mut t: i64 = -2_208_988_800; // 1900-01-01
    while t < 32_503_680_000 {
        // to 3000-01-01
        let tm = gmtime(t);
        let (_, ours) = evutil_date_rfc1123(50, Some(&tm));
        let libc = crate::shim::fmt::fmt_strftime_gmt("%a, %d %b %Y %H:%M:%S GMT", t);
        assert_eq!(ours, libc, "t = {t}");
        t += 7_777_777;
    }
}

/// With no tm, evutil_date_rfc1123 formats the current time (time(NULL), gmtime_r): 29 bytes ending in " GMT".
#[test]
fn rw31d_codec_date_rfc1123_now() {
    let (n, date) = evutil_date_rfc1123(50, None);
    assert_eq!(n, 29);
    assert!(date.ends_with(b" GMT"), "{date:?}");
}

// ---- http.c headers ----

/// regress_http.c `http_bad_header_test` (2402): evhttp_add_header refuses a key with CR or LF and a value whose CR/LF
/// is not followed by SP/HT (W08).
#[test]
fn rw31d_codec_add_header_regress_http_bad_header() {
    let mut headers = Evkeyvalq::default();
    assert_eq!(evhttp_add_header(&mut headers, b"One", b"Two"), 0);
    assert_eq!(evhttp_add_header(&mut headers, b"One", b"Two\r\n Three"), 0);
    assert_eq!(evhttp_add_header(&mut headers, b"One\r", b"Two"), -1);
    assert_eq!(evhttp_add_header(&mut headers, b"One\n", b"Two"), -1);
    assert_eq!(evhttp_add_header(&mut headers, b"One", b"Two\r"), -1);
    assert_eq!(evhttp_add_header(&mut headers, b"One", b"Two\n"), -1);
    evhttp_clear_headers(&mut headers);
    assert!(headers.0.is_empty());
}

/// evhttp_find_header: case-insensitive key, first match wins (http.c 1899-1909); evhttp_remove_header removes the
/// first match only (1932-1951).
#[test]
fn rw31d_codec_find_and_remove_header() {
    let mut h = Evkeyvalq::default();
    evhttp_add_header(&mut h, b"Authorization", b"first");
    evhttp_add_header(&mut h, b"authorization", b"second");
    assert_eq!(
        evhttp_find_header(&h, b"AUTHORIZATION"),
        Some(&b"first"[..])
    );
    assert_eq!(evhttp_remove_header(&mut h, b"Authorization"), 0);
    assert_eq!(
        evhttp_find_header(&h, b"Authorization"),
        Some(&b"second"[..])
    );
    assert_eq!(evhttp_remove_header(&mut h, b"Missing"), -1);
}

/// regress_http.c `http_multi_line_header_test` (3910) with the checks of its callback (http.c test 350-363):
/// continuation lines are joined with one space, LWS trimmed on both sides.
#[test]
fn rw31d_codec_multi_line_header_regress_http() {
    // the request of the C test, line for line (a Rust `\` continuation would drop the leading space of " a")
    let raw = concat!(
        "GET /test HTTP/1.1\r\n",
        "Host: somehost\r\n",
        "Connection: close\r\n",
        "X-Multi-Extra-WS:  libevent  \r\n",
        "\t\t\t2.1 \r\n",
        "X-Multi:  aaaaaaaa\r\n",
        " a\r\n",
        "\tEND\r\n",
        "X-Last: last\r\n",
        "\r\n"
    )
    .as_bytes();
    let (act, req, out, rest) = read_all(raw);
    assert_eq!(act, ReadAction::Done);
    assert!(out.is_empty() && rest.is_empty());
    assert_eq!(hdr(&req, "X-Multi"), Some("aaaaaaaa a END"));
    assert_eq!(hdr(&req, "X-Multi-Extra-WS"), Some("libevent 2.1"));
    assert_eq!(hdr(&req, "X-Last"), Some("last"));
    assert_eq!(req.type_, Some(Method::Get));
    assert_eq!(req.uri.as_deref(), Some(&b"/test"[..]));
    // byte by byte (P19) gives the same request
    let (act2, req2, _) = read_bytewise(raw);
    assert_eq!(act2, ReadAction::Done);
    assert_eq!(req2.input_headers, req.input_headers);
}

/// evhttp_parse_headers_ value rules (http.c 2131-2140): only spaces are skipped before the value (strspn " "), SP and HT
/// are trimmed after it; a line without ':' and a continuation with no header before it are errors; a CR inside a value
/// fails evhttp_add_header (DATA_CORRUPTED); a key may be empty.
#[test]
fn rw31d_codec_header_lines() {
    let (act, req, _, _) =
        read_all(b"GET / HTTP/1.1\r\nA:   x y \t \r\nB:\tz\r\n:empty key\r\n\r\n");
    assert_eq!(act, ReadAction::Done);
    assert_eq!(hdr(&req, "A"), Some("x y"));
    assert_eq!(hdr(&req, "B"), Some("\tz"));
    assert_eq!(hdr(&req, ""), Some("empty key"));

    for bad in [
        &b"GET / HTTP/1.1\r\nNoColon\r\n\r\n"[..],
        b"GET / HTTP/1.1\r\n folded first\r\n\r\n",
        b"GET / HTTP/1.1\r\nX: a\rb\r\n\r\n",
        b"GET / HTTP/1.1\r\nX: a\r\r\n\r\n",
    ] {
        let (act, _, _, _) = read_all(bad);
        assert_eq!(
            act,
            ReadAction::Fail(EvhttpRequestError::InvalidHeader),
            "{bad:?}"
        );
    }
    // a header line starting with NUL ends the head (http.c 2116 tests *line == '\0')
    let (act, req, _, rest) = read_all(b"GET / HTTP/1.1\r\nA: 1\r\n\0junk\r\nB: 2\r\n\r\n");
    assert_eq!(act, ReadAction::Done);
    assert_eq!(hdr(&req, "B"), None);
    assert_eq!(rest, b"B: 2\r\n\r\n");
}

/// regress_http.c `http_basic_test_impl` (507): the head arrives in two writes, the Host value split in the middle;
/// MORE_DATA_EXPECTED until the blank line.
#[test]
fn rw31d_codec_split_head_regress_http_basic() {
    let mut req = EvhttpRequest::new_incoming();
    let mut state = EvconState::ReadingFirstline;
    let mut out = Vec::new();
    let mut buf = b"GET /test HTTP/1.1\r\nHost: some".to_vec();
    assert_eq!(
        evhttp_read_firstline(&mut state, &mut req, &mut buf, &mut out),
        ReadAction::More
    );
    assert_eq!(state, EvconState::ReadingHeaders);
    buf.extend_from_slice(b"host\r\nConnection: close\r\n\r\n");
    assert_eq!(
        evhttp_read_header(&mut state, &mut req, &mut buf, &mut out),
        ReadAction::Done
    );
    assert_eq!(hdr(&req, "Host"), Some("somehost"));
}

// ---- http.c request line ----

/// evhttp_parse_request_line (http.c 1718-1896) on its own: regress_http.c `http_basic_trailing_space_test` (587,
/// "GET /test HTTP/1.1 "), P02/P04 (a target with a space: the version is after the last space), and the length,
/// method and version rules.
#[test]
fn rw31d_codec_request_line() {
    let parse = |line: &[u8]| {
        let mut req = EvhttpRequest::new_incoming();
        let r = evhttp_parse_request_line(&mut req, line, line.len());
        (r, req)
    };
    let (r, req) = parse(b"GET /test HTTP/1.1 ");
    assert_eq!((r, req.major, req.minor), (0, 1, 1));
    assert_eq!(req.uri.as_deref(), Some(&b"/test"[..]));
    let (r, req) = parse(b"GET /a b HTTP/1.0");
    assert_eq!((r, req.minor), (0, 0));
    assert_eq!(req.uri.as_deref(), Some(&b"/a b"[..]));
    // shorter than "GET / HTTP/1.0" after the trailing spaces are cut
    assert_eq!(parse(b"GET / HTTP/1.").0, -1);
    assert_eq!(parse(b"illegal request").0, -1);
    assert_eq!(parse(b"GET /nothing-after-the-target").0, -1);
    // methods (case-sensitive), unknown ones are not an error here
    for (m, want) in [
        ("GET", Method::Get),
        ("POST", Method::Post),
        ("HEAD", Method::Head),
        ("PUT", Method::Put),
        ("DELETE", Method::Delete),
        ("OPTIONS", Method::Options),
        ("TRACE", Method::Trace),
        ("PATCH", Method::Patch),
        ("get", Method::Unknown),
        ("FLOOP", Method::Unknown),
        ("GOT", Method::Unknown),
    ] {
        let (r, req) = parse(format!("{m} /transmission/rpc HTTP/1.1").as_bytes());
        assert_eq!((r, req.type_), (0, Some(want)), "{m}");
    }
    let (r, req) = parse(b"CONNECT host.example:443 HTTP/1.1");
    assert_eq!((r, req.type_), (0, Some(Method::Connect)));
    assert_eq!(
        req.uri_elems.unwrap().host.as_deref(),
        Some(&b"host.example"[..])
    );
    // evhttp_parse_http_version: sscanf("HTTP/%d.%d%c") == 2 and major <= 1
    for (v, ok) in [
        ("HTTP/1.1", true),
        ("HTTP/1.0", true),
        ("HTTP/0.9", true),
        ("HTTP/ 1.1", true),
        ("HTTP/+1.-1", true),
        ("HTTP/2.0", false),
        ("HTTP/1.1x", false),
        ("HTTP/1", false),
        ("http/1.1", false),
        ("HTTP/1 .1", false),
    ] {
        let mut req = EvhttpRequest::new_incoming();
        assert_eq!(
            evhttp_parse_http_version(v.as_bytes(), &mut req) == 0,
            ok,
            "{v}"
        );
    }
    // the version is after the last space, so "HTTP/ 1.1" leaves "1.1" as the version
    assert_eq!(parse(b"GET /transmission/rpc HTTP/ 1.1").0, -1);
    // the target is a C string: a NUL ends it before the version (strrchr finds no space)
    assert_eq!(parse(b"GET /a\0b HTTP/1.1").0, -1);
    // the URI check (EVHTTP_URI_NONCONFORMANT) rejects a bad authority
    assert_eq!(parse(b"GET http://[::1/ HTTP/1.1").0, -1);
}

/// An absolute-form target whose scheme is http(s) and whose host is no vhost makes a proxy request (http.c 1884-1893;
/// Transmission registers no vhost); the URI host is what evhttp_request_get_host returns.
#[test]
fn rw31d_codec_absolute_target_is_a_proxy_request() {
    let (act, mut req, _, _) = read_all(
        b"GET http://somehost.net/test HTTP/1.1\r\nHost: somehost\r\nConnection: close\r\n\r\n",
    );
    assert_eq!(act, ReadAction::Done);
    assert_ne!(req.flags & EVHTTP_PROXY_REQUEST, 0);
    assert_eq!(
        evhttp_request_get_host(&mut req).as_deref(),
        Some(&b"somehost.net"[..])
    );
    // a proxy request closes unless Proxy-Connection: keep-alive
    assert!(evhttp_send_done_need_close(&req));
    let (_, req2, _, _) = read_all(b"GET ftp://h/x HTTP/1.1\r\n\r\n");
    assert_eq!(req2.flags & EVHTTP_PROXY_REQUEST, 0);
}

/// evhttp_request_get_host (http.c 4139-4170): the Host header without a trailing ":digits".
#[test]
fn rw31d_codec_get_host() {
    for (host, want) in [
        ("example.com:9091", "example.com"),
        ("example.com", "example.com"),
        ("[::1]:9091", "[::1]"),
        ("[::1]", "[::1]"),
        ("abc:", "abc"),
        (":80", ":80"),
        ("", ""),
        ("1234", "1234"),
    ] {
        let mut req = EvhttpRequest::new_incoming();
        evhttp_add_header(&mut req.input_headers, b"Host", host.as_bytes());
        assert_eq!(
            evhttp_request_get_host(&mut req).as_deref(),
            Some(want.as_bytes()),
            "{host}"
        );
    }
    assert_eq!(
        evhttp_request_get_host(&mut EvhttpRequest::new_incoming()),
        None
    );
}

// ---- http.c body ----

/// Body length (evhttp_get_body_length) and body by method (evhttp_method_may_have_body): P12/P13 and
/// regress_http.c `http_negative_content_length_test` (3975) analog.
#[test]
fn rw31d_codec_body_length_and_method() {
    let (act, req, _, rest) = read_all(b"POST / HTTP/1.1\r\nContent-Length: 5\r\n\r\nhelloNEXT");
    assert_eq!(act, ReadAction::Done);
    assert_eq!(req.input_buffer, b"hello");
    assert_eq!(rest, b"NEXT");
    let (act, req, _, _) = read_all(b"POST / HTTP/1.1\r\nContent-Length: 5\r\n\r\nhel");
    assert_eq!(act, ReadAction::More);
    assert!(
        req.input_buffer.is_empty(),
        "the body is moved only when complete (http.c 1081)"
    );
    for bad in ["-1", "abc", "5x", "", "1 2"] {
        let raw = format!("POST / HTTP/1.1\r\nContent-Length: {bad}\r\n\r\n");
        assert_eq!(
            read_all(raw.as_bytes()).0,
            ReadAction::Fail(EvhttpRequestError::InvalidHeader),
            "{bad:?}"
        );
    }
    let (act, req, _, _) = read_all(b"POST / HTTP/1.1\r\nContent-Length: +2\r\n\r\nab");
    assert_eq!(
        (act, req.input_buffer.as_slice()),
        (ReadAction::Done, &b"ab"[..])
    );
    // no Content-Length: no body, whatever Connection says
    for conn in ["", "Connection: keep-alive\r\n", "Connection: close\r\n"] {
        let raw = format!("POST / HTTP/1.1\r\n{conn}\r\nleft");
        let (act, _, _, rest) = read_all(raw.as_bytes());
        assert_eq!(
            (act, rest.as_slice()),
            (ReadAction::Done, &b"left"[..]),
            "{conn:?}"
        );
    }
    // HEAD, TRACE and unknown methods read no body: a bad length is then no error and the bytes stay buffered
    for m in ["HEAD", "TRACE", "FLOOP"] {
        let raw = format!("{m} / HTTP/1.1\r\nContent-Length: -1\r\nTransfer-Encoding: chunked\r\nExpect: x\r\n\r\nbody");
        let (act, _, out, rest) = read_all(raw.as_bytes());
        assert_eq!(
            (act, rest.as_slice()),
            (ReadAction::Done, &b"body"[..]),
            "{m}"
        );
        assert!(out.is_empty());
    }
    for (m, may) in [
        (Some(Method::Get), true),
        (Some(Method::Post), true),
        (Some(Method::Put), true),
        (Some(Method::Patch), true),
        (Some(Method::Delete), true),
        (Some(Method::Options), true),
        (Some(Method::Connect), true),
        (Some(Method::Head), false),
        (Some(Method::Trace), false),
        (Some(Method::Unknown), false),
        (None, false),
    ] {
        assert_eq!(evhttp_method_may_have_body(m), may, "{m:?}");
    }
}

/// Chunked body (evhttp_handle_chunked_read) and trailer (evhttp_read_trailer): regress_http.c `http_stream_in_test`
/// / `http_chunk_out_test` bodies, as a request. Trailer fields join the input headers; corrupt sizes are DATA_TOO_LONG
/// (413) per http.c 1058-1063.
#[test]
fn rw31d_codec_chunked_body_and_trailer() {
    let raw = b"POST / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\nA ;ext\r\n0123456789\r\n0\r\nX-Trailer: t\r\n\r\nNEXT";
    let (act, req, _, rest) = read_all(raw);
    assert_eq!(act, ReadAction::Done);
    assert_eq!(req.input_buffer, b"hello0123456789");
    assert_eq!(req.body_size, 15);
    assert_eq!(hdr(&req, "X-Trailer"), Some("t"));
    assert_eq!(rest, b"NEXT");
    let (act, req2, _) = read_bytewise(raw);
    assert_eq!(act, ReadAction::Done);
    assert_eq!(req2.input_buffer, req.input_buffer);
    assert_eq!(req2.input_headers, req.input_headers);
    for bad in ["zz", "5;ext", "-5", "0x"] {
        let raw = format!("POST / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n{bad}\r\n");
        assert_eq!(
            read_all(raw.as_bytes()).0,
            ReadAction::Fail(EvhttpRequestError::DataTooLong),
            "{bad:?}"
        );
    }
    // "0x10" is 16 (strtoll base 16 takes the prefix)
    let mut raw = b"POST / HTTP/1.1\r\nTransfer-Encoding: Chunked\r\n\r\n0x10\r\n".to_vec();
    raw.extend_from_slice(&[b'z'; 16]);
    raw.extend_from_slice(b"\r\n0\r\n\r\n");
    let (act, req, _, _) = read_all(&raw);
    assert_eq!((act, req.input_buffer.len()), (ReadAction::Done, 16));
    // a bad trailer line is DATA_TOO_LONG too (http.c 1002-1005)
    let raw = b"POST / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n0\r\nno colon\r\n\r\n";
    assert_eq!(
        read_all(raw).0,
        ReadAction::Fail(EvhttpRequestError::DataTooLong)
    );
}

/// Expect (evhttp_have_expect, evhttp_get_body 2243-2267): 100-continue on HTTP/1.1 writes the interim line when no
/// body byte is buffered yet; any other value is 417; HTTP/1.0 ignores Expect.
#[test]
fn rw31d_codec_expect() {
    let (act, _, out, _) =
        read_all(b"POST / HTTP/1.1\r\nExpect: 100-Continue\r\nContent-Length: 2\r\n\r\n");
    assert_eq!(act, ReadAction::More);
    assert_eq!(out, b"HTTP/1.1 100 Continue\r\n\r\n");
    let (act, _, out, _) =
        read_all(b"POST / HTTP/1.1\r\nExpect: 100-continue\r\nContent-Length: 2\r\n\r\nab");
    assert_eq!(act, ReadAction::Done);
    assert!(out.is_empty());
    let (act, _, _, _) =
        read_all(b"POST / HTTP/1.1\r\nExpect: something\r\nContent-Length: 2\r\n\r\n");
    assert_eq!(act, ReadAction::SendError(417));
    let (act, _, out, _) =
        read_all(b"POST / HTTP/1.0\r\nExpect: something\r\nContent-Length: 2\r\n\r\nab");
    assert_eq!((act, out.len()), (ReadAction::Done, 0));
    // no body pending: Expect is never looked at
    let (act, _, _, _) = read_all(b"POST / HTTP/1.1\r\nExpect: something\r\n\r\n");
    assert_eq!(act, ReadAction::Done);
}

// ---- http.c framing errors and evhttp_handle_request ----

/// evhttp_connection_incoming_fail (http.c 656-711) and evhttp_handle_request (3465-3486): an HTTP error clears the
/// URI so the request is answered with the error page of its code; EOF and timeout close without a reply; a
/// complete request of a method outside GET/POST/OPTIONS is 501.
#[test]
fn rw31d_codec_incoming_fail_and_handle_request() {
    let (act, mut req, _, _) = read_all(b"illegal request\r\n");
    assert_eq!(act, ReadAction::Fail(EvhttpRequestError::InvalidHeader));
    assert_eq!(
        evhttp_connection_incoming_fail(&mut req, EvhttpRequestError::InvalidHeader),
        0
    );
    assert_eq!(
        evhttp_handle_request(&mut req, RPC_ALLOWED_METHODS),
        HandleRequest::SendError(400)
    );

    let mut req = EvhttpRequest::new_incoming();
    assert_eq!(
        evhttp_connection_incoming_fail(&mut req, EvhttpRequestError::DataTooLong),
        0
    );
    assert_eq!(req.response_code, 413);
    let mut req = EvhttpRequest::new_incoming();
    assert_eq!(
        evhttp_connection_incoming_fail(&mut req, EvhttpRequestError::Eof),
        -1
    );
    assert_eq!(
        evhttp_connection_incoming_fail(&mut req, EvhttpRequestError::Timeout),
        -1
    );

    for (raw, want) in [
        (&b"GET / HTTP/1.1\r\n\r\n"[..], HandleRequest::Gencb),
        (b"POST / HTTP/1.1\r\n\r\n", HandleRequest::Gencb),
        (b"OPTIONS / HTTP/1.1\r\n\r\n", HandleRequest::Gencb),
        (b"PUT / HTTP/1.1\r\n\r\n", HandleRequest::SendError(501)),
        (b"HEAD / HTTP/1.1\r\n\r\n", HandleRequest::SendError(501)),
        (b"FLOOP / HTTP/1.1\r\n\r\n", HandleRequest::SendError(501)),
    ] {
        let (act, mut req, _, _) = read_all(raw);
        assert_eq!(act, ReadAction::Done);
        assert_eq!(
            evhttp_handle_request(&mut req, RPC_ALLOWED_METHODS),
            want,
            "{raw:?}"
        );
    }
}

// ---- http.c response side ----

/// The reason table (http.c 2955-3043): 306 has no slot, so 307 gives the class name; unknown classes.
#[test]
fn rw31d_codec_reason_phrases() {
    for (code, want) in [
        (100, "Continue"),
        (101, "Switching Protocols"),
        (102, "Informational"),
        (200, "OK"),
        (204, "No Content"),
        (301, "Moved Permanently"),
        (304, "Not Modified"),
        (307, "Redirection"),
        (400, "Bad Request"),
        (401, "Unauthorized"),
        (403, "Forbidden"),
        (404, "Not Found"),
        (405, "Method Not Allowed"),
        (409, "Conflict"),
        (413, "Request Entity Too Large"),
        (417, "Expectation Failed"),
        (418, "Client Error"),
        (421, "Client Error"),
        (500, "Internal Server Error"),
        (501, "Not Implemented"),
        (505, "HTTP Version not supported"),
        (599, "Server Error"),
        (99, "Unknown Status Class"),
        (600, "Unknown Status Class"),
        (0, "Unknown Status Class"),
    ] {
        assert_eq!(evhttp_response_phrase_internal(code), want, "{code}");
    }
}

/// A handler reply (evhttp_send_reply -> evhttp_make_header_response, http.c 531-583, 606-635): the handler's headers
/// in order, then Date (1.1), Content-Length and the default Content-Type; the body after the head.
fn reply(
    raw: &[u8],
    code: i32,
    reason: Option<&[u8]>,
    headers: &[(&str, &str)],
    body: &[u8],
) -> Vec<u8> {
    let (act, mut req, _, _) = read_all(raw);
    assert_eq!(act, ReadAction::Done, "{raw:?}");
    for (k, v) in headers {
        evhttp_add_header(&mut req.output_headers, k.as_bytes(), v.as_bytes());
    }
    let mut out = Vec::new();
    evhttp_send_reply(&mut req, code, reason, body.to_vec(), &mut out);
    mask_date(&out)
}

#[test]
fn rw31d_codec_response_head_rules() {
    let s = |b: Vec<u8>| String::from_utf8(b).unwrap();
    assert_eq!(
        s(reply(b"GET / HTTP/1.1\r\n\r\n", 200, Some(b"OK"), &[("Server", "Transmission"), ("X-Frame-Options", "SAMEORIGIN")], b"body")),
        "HTTP/1.1 200 OK\r\nServer: Transmission\r\nX-Frame-Options: SAMEORIGIN\r\nDate: <date>\r\nContent-Length: 4\r\n\
Content-Type: text/html; charset=ISO-8859-1\r\n\r\nbody"
    );
    // a Content-Type of the handler is kept; reason NULL takes the table
    assert_eq!(
        s(reply(b"POST / HTTP/1.1\r\n\r\n", 409, None, &[("Content-Type", "application/json")], b"{}")),
        "HTTP/1.1 409 Conflict\r\nContent-Type: application/json\r\nDate: <date>\r\nContent-Length: 2\r\n\r\n{}"
    );
    // HTTP/1.0 without keep-alive: no Date, no Content-Length
    assert_eq!(
        s(reply(b"GET / HTTP/1.0\r\n\r\n", 200, None, &[], b"x")),
        "HTTP/1.0 200 OK\r\nContent-Type: text/html; charset=ISO-8859-1\r\n\r\nx"
    );
    // HTTP/1.0 keep-alive: Connection: keep-alive and Content-Length (strncasecmp of 10 bytes: a longer value matches)
    assert_eq!(
        s(reply(b"GET / HTTP/1.0\r\nConnection: Keep-Alive-ish\r\n\r\n", 200, None, &[], b"x")),
        "HTTP/1.0 200 OK\r\nConnection: keep-alive\r\nContent-Length: 1\r\nContent-Type: text/html; charset=ISO-8859-1\r\n\r\nx"
    );
    // request Connection: close: every Connection removed, one "close" at the end
    assert_eq!(
        s(reply(
            b"GET / HTTP/1.1\r\nConnection: close\r\n\r\n",
            301,
            None,
            &[("Location", "/x")],
            b""
        )),
        "HTTP/1.1 301 Moved Permanently\r\nLocation: /x\r\nDate: <date>\r\nContent-Length: 0\r\n\
Content-Type: text/html; charset=ISO-8859-1\r\nConnection: close\r\n\r\n"
    );
    // 204 and 304 need no body: no Content-Length, no default Content-Type, but the body buffer is still written
    assert_eq!(
        s(reply(b"GET / HTTP/1.1\r\n\r\n", 204, None, &[], b"")),
        "HTTP/1.1 204 No Content\r\nDate: <date>\r\n\r\n"
    );
    assert_eq!(
        s(reply(b"GET / HTTP/1.1\r\n\r\n", 304, None, &[], b"z")),
        "HTTP/1.1 304 Not Modified\r\nDate: <date>\r\n\r\nz"
    );
    // the handler's Content-Length or Transfer-Encoding is kept, none added
    assert_eq!(
        s(reply(b"GET / HTTP/1.1\r\n\r\n", 200, None, &[("Content-Length", "9")], b"ab")),
        "HTTP/1.1 200 OK\r\nContent-Length: 9\r\nDate: <date>\r\nContent-Type: text/html; charset=ISO-8859-1\r\n\r\nab"
    );
}

/// evhttp_send_done's close decision (http.c 2777-2780) and P/C keep-alive rules (design 1.2 item 12).
#[test]
fn rw31d_codec_need_close() {
    for (raw, close) in [
        (&b"GET / HTTP/1.1\r\n\r\n"[..], false),
        (b"GET / HTTP/1.1\r\nConnection: close\r\n\r\n", true),
        (b"GET / HTTP/1.1\r\nConnection: CLOSE\r\n\r\n", true),
        (b"GET / HTTP/1.0\r\n\r\n", true),
        (b"GET / HTTP/1.0\r\nConnection: keep-alive\r\n\r\n", false),
        (b"GET / HTTP/0.9\r\n\r\n", true),
    ] {
        let (_, req, _, _) = read_all(raw);
        assert_eq!(evhttp_send_done_need_close(&req), close, "{raw:?}");
    }
    // a Connection: close the reply carries closes as well
    let (_, mut req, _, _) = read_all(b"GET / HTTP/1.1\r\n\r\n");
    evhttp_add_header(&mut req.output_headers, b"Connection", b"close");
    assert!(evhttp_send_done_need_close(&req));
}

/// The error page (evhttp_send_error 2801-2827, evhttp_send_page_ 3062-3077): output headers cleared, Content-Type
/// text/html and Connection: close, the ERR_FORMAT body; a request of version x.0 (or none) is answered as HTTP/1.1.
#[test]
fn rw31d_codec_error_page() {
    let (_, mut req, _, _) = read_all(b"PUT / HTTP/1.0\r\n\r\n");
    evhttp_add_header(&mut req.output_headers, b"Server", b"Transmission");
    let mut out = Vec::new();
    evhttp_send_error(&mut req, 501, None, &mut out);
    assert_eq!(
        String::from_utf8(mask_date(&out)).unwrap(),
        "HTTP/1.1 501 Not Implemented\r\nContent-Type: text/html\r\nConnection: close\r\nDate: <date>\r\nContent-Length: 102\r\n\r\n\
<HTML><HEAD>\n<TITLE>501 Not Implemented</TITLE>\n</HEAD><BODY>\n<H1>Not Implemented</H1>\n</BODY></HTML>\n"
    );
    assert!(evhttp_send_done_need_close(&req));
    // HEAD: no Content-Length, but the page is still written (C04)
    let (_, mut req, _, _) = read_all(b"HEAD / HTTP/1.1\r\n\r\n");
    let mut out = Vec::new();
    evhttp_send_error(&mut req, 501, None, &mut out);
    assert_eq!(
        String::from_utf8(mask_date(&out)).unwrap(),
        "HTTP/1.1 501 Not Implemented\r\nContent-Type: text/html\r\nConnection: close\r\nDate: <date>\r\n\r\n\
<HTML><HEAD>\n<TITLE>501 Not Implemented</TITLE>\n</HEAD><BODY>\n<H1>Not Implemented</H1>\n</BODY></HTML>\n"
    );
    // a given reason replaces the table's
    let mut req = EvhttpRequest::new_incoming();
    let mut out = Vec::new();
    evhttp_send_error(&mut req, 400, Some(b"Nope"), &mut out);
    assert!(out.starts_with(b"HTTP/1.1 400 Nope\r\n"), "{out:?}");
    assert!(
        out.ends_with(b"<TITLE>400 Nope</TITLE>\n</HEAD><BODY>\n<H1>Nope</H1>\n</BODY></HTML>\n")
    );
}

// ---- http.c URI ----

/// regress_http.c `http_parse_uri_test` (2523), the parse cases (the evhttp_uri_join and evhttp_uri_set_* parts are
/// not ported: the server does not build URIs). `nonconform` is the test's `ptr != NULL` run (EVHTTP_URI_NONCONFORMANT).
fn parse_uri_regress(nonconform: bool) {
    let flags = if nonconform {
        EVHTTP_URI_NONCONFORMANT
    } else {
        0
    };
    let parse = |s: &[u8]| evhttp_uri_parse_with_flags(s, flags);
    let bad = |s: &[u8]| {
        assert!(
            parse(s).is_none(),
            "expected error parsing {:?}",
            String::from_utf8_lossy(s)
        )
    };
    let ncf = |s: &[u8]| {
        assert_eq!(
            parse(s).is_some(),
            nonconform,
            "nonconformant {:?}",
            String::from_utf8_lossy(s)
        )
    };

    ncf(b"http://www.test.com/ why hello");
    ncf(b"http://www.test.com/why-hello\x01");
    ncf(b"http://www.test.com/why-hello?\x01");
    ncf(b"http://www.test.com/why-hello#\x01");
    bad(b"http://www.\x01.test.com/why-hello");
    bad(b"http://www.%7test.com/why-hello");
    ncf(b"http://www.test.com/why-hell%7o");
    bad(b"h%3ttp://www.test.com/why-hello");
    ncf(b"http://www.test.com/why-hello%7");
    ncf(b"http://www.test.com/why-hell%7o");
    ncf(b"http://www.test.com/foo?ba%r");
    ncf(b"http://www.test.com/foo#ba%r");
    bad(b"99:99/foo");
    bad(b"http://www.test.com:999x/");
    bad(b"http://www.test.com:x/");
    bad(b"http://[hello-there]/");
    bad(b"http://[::1]]/");
    bad(b"http://[::1/");
    bad(b"http://[foob/");
    bad(b"http://[/");
    bad(b"http://[ffff:ffff:ffff:ffff:Ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff]/");
    bad(b"http://[vX.foo]/");
    bad(b"http://[vX.foo]/");
    bad(b"http://[v.foo]/");
    bad(b"http://[v5.fo%o]/");
    bad(b"http://[v5X]/");
    bad(b"http://[v5]/");
    bad(b"http://[]/");
    bad(b"http://f\x01red@www.example.com/");
    bad(b"http://f%0red@www.example.com/");
    bad(b"http://www.example.com:9999999999999999999999999999999999999/");
    bad(b"http://www.example.com:hihi/");
    bad(b"://www.example.com/");

    type U<'a> = (
        Option<&'a str>,
        Option<&'a str>,
        Option<&'a str>,
        i32,
        &'a str,
        Option<&'a str>,
        Option<&'a str>,
    );
    let check = |s: &str, want: U| {
        let u = parse(s.as_bytes()).unwrap_or_else(|| panic!("parse {s:?}"));
        let st = |v: &Option<Vec<u8>>| v.as_ref().map(|v| String::from_utf8(v.clone()).unwrap());
        let got = (
            st(&u.scheme),
            st(&u.userinfo),
            st(&u.host),
            u.port,
            st(&u.path),
            st(&u.query),
            st(&u.fragment),
        );
        let want = (
            want.0.map(str::to_string),
            want.1.map(str::to_string),
            want.2.map(str::to_string),
            want.3,
            Some(want.4.to_string()),
            want.5.map(str::to_string),
            want.6.map(str::to_string),
        );
        assert_eq!(got, want, "{s:?}");
    };
    // (scheme, userinfo, host, port, path, query, fragment)
    check(
        "mailto:foo@bar",
        (Some("mailto"), None, None, -1, "foo@bar", None, None),
    );
    check(
        "http://www.test.com/?q=t%33est",
        (
            Some("http"),
            None,
            Some("www.test.com"),
            -1,
            "/",
            Some("q=t%33est"),
            None,
        ),
    );
    check(
        "http://%77ww.test.com",
        (
            Some("http"),
            None,
            Some("%77ww.test.com"),
            -1,
            "",
            None,
            None,
        ),
    );
    check(
        "http://www.test.com?q=test",
        (
            Some("http"),
            None,
            Some("www.test.com"),
            -1,
            "",
            Some("q=test"),
            None,
        ),
    );
    check(
        "http://www.test.com#fragment",
        (
            Some("http"),
            None,
            Some("www.test.com"),
            -1,
            "",
            None,
            Some("fragment"),
        ),
    );
    check(
        "http://8000/",
        (Some("http"), None, Some("8000"), -1, "/", None, None),
    );
    check(
        "http://:8000/",
        (Some("http"), None, Some(""), 8000, "/", None, None),
    );
    check(
        "http://www.test.com:/",
        (
            Some("http"),
            None,
            Some("www.test.com"),
            -1,
            "/",
            None,
            None,
        ),
    );
    check(
        "http://www.test.com:",
        (Some("http"), None, Some("www.test.com"), -1, "", None, None),
    );
    check(
        "ftp://www.test.com/?q=test",
        (
            Some("ftp"),
            None,
            Some("www.test.com"),
            -1,
            "/",
            Some("q=test"),
            None,
        ),
    );
    check(
        "ftp://[::1]:999/?q=test",
        (
            Some("ftp"),
            None,
            Some("[::1]"),
            999,
            "/",
            Some("q=test"),
            None,
        ),
    );
    check(
        "ftp://[ff00::127.0.0.1]/?q=test",
        (
            Some("ftp"),
            None,
            Some("[ff00::127.0.0.1]"),
            -1,
            "/",
            Some("q=test"),
            None,
        ),
    );
    check(
        "ftp://[v99.not_(any:time)_soon]/?q=test",
        (
            Some("ftp"),
            None,
            Some("[v99.not_(any:time)_soon]"),
            -1,
            "/",
            Some("q=test"),
            None,
        ),
    );
    check(
        "scheme://user:pass@foo.com:42/?q=test&s=some+thing#fragment",
        (
            Some("scheme"),
            Some("user:pass"),
            Some("foo.com"),
            42,
            "/",
            Some("q=test&s=some+thing"),
            Some("fragment"),
        ),
    );
    check(
        "scheme://user@foo.com/#fragment",
        (
            Some("scheme"),
            Some("user"),
            Some("foo.com"),
            -1,
            "/",
            None,
            Some("fragment"),
        ),
    );
    check(
        "scheme://%75ser@foo.com/#frag@ment",
        (
            Some("scheme"),
            Some("%75ser"),
            Some("foo.com"),
            -1,
            "/",
            None,
            Some("frag@ment"),
        ),
    );
    check(
        "file:///some/path/to/the/file",
        (
            Some("file"),
            None,
            Some(""),
            -1,
            "/some/path/to/the/file",
            None,
            None,
        ),
    );
    check(
        "///some/path/to/the-file",
        (
            None,
            None,
            Some(""),
            -1,
            "/some/path/to/the-file",
            None,
            None,
        ),
    );
    check(
        "/s:ome/path/to/the-file?q=99#fred",
        (
            None,
            None,
            None,
            -1,
            "/s:ome/path/to/the-file",
            Some("q=99"),
            Some("fred"),
        ),
    );
    check(
        "relative/path/with/co:lon",
        (
            None,
            None,
            None,
            -1,
            "relative/path/with/co:lon",
            None,
            None,
        ),
    );
    check(
        "bob?q=99&q2=q?33#fr?ed",
        (
            None,
            None,
            None,
            -1,
            "bob",
            Some("q=99&q2=q?33"),
            Some("fr?ed"),
        ),
    );
    check("#fr?ed", (None, None, None, -1, "", None, Some("fr?ed")));
}

#[test]
fn rw31d_codec_parse_uri_regress_http() {
    parse_uri_regress(false);
}

#[test]
fn rw31d_codec_parse_uri_regress_http_nonconformant() {
    parse_uri_regress(true);
}

/// The RPC targets Transmission sees parse under EVHTTP_URI_NONCONFORMANT (design 1.2 item 16).
#[test]
fn rw31d_codec_uri_check_rpc_targets() {
    for ok in [
        "/transmission/rpc",
        "/transmission/web/",
        "/transmission/web/index.html?x=1#y",
        "/transmission/rpc/../x",
        "/a b",
        "*",
        "http://localhost:9091/transmission/rpc",
    ] {
        assert!(
            evhttp_uri_parse_with_flags(ok.as_bytes(), EVHTTP_URI_NONCONFORMANT).is_some(),
            "{ok}"
        );
    }
    for bad in ["http://[::1/", "1http:x", "http://h:99999/"] {
        assert!(
            evhttp_uri_parse_with_flags(bad.as_bytes(), EVHTTP_URI_NONCONFORMANT).is_none(),
            "{bad}"
        );
    }
    assert_eq!(evhttp_uri_parse(b"/x").unwrap().flags, 0);
}

/// evutil_ascii_strcasecmp / strncasecmp (evutil.c 2392-2420): ASCII-only case folding.
#[test]
fn rw31d_codec_ascii_case_compare() {
    assert_eq!(evutil_ascii_strcasecmp(b"Keep-Alive", b"keep-alive"), 0);
    assert_ne!(evutil_ascii_strcasecmp(b"keep-alive ", b"keep-alive"), 0);
    assert_ne!(evutil_ascii_strcasecmp(b"\xc4", b"\xe4"), 0);
    assert_eq!(
        evutil_ascii_strncasecmp(b"keep-alive, x", b"keep-alive", 10),
        0
    );
    assert_ne!(evutil_ascii_strncasecmp(b"keep", b"keep-alive", 10), 0);
}

// ---- S1 review follow-ups (RW-31d-S1-review S1, S2) ----

/// The body limit is EV_UINT64_MAX (http.c 3893-3898, 4261), not EV_SIZE_MAX.
#[test]
fn rw31d_codec_max_body_size_is_uint64_max() {
    assert_eq!(MAX_BODY_SIZE, u64::MAX);
}

fn libc_strtoll(s: &[u8], base: i32) -> (i64, usize) {
    let mut c = s.to_vec();
    c.push(0);
    let mut endp: *mut libc::c_char = std::ptr::null_mut();
    // SAFETY: `c` is NUL-terminated and outlives the call; `endp` is a valid out pointer into `c`.
    let v = unsafe { libc::strtoll(c.as_ptr().cast(), &mut endp, base) };
    (v, (endp as usize) - (c.as_ptr() as usize))
}

const STRTOLL_CORPUS: &[&str] = &[
    "",
    " ",
    "0",
    "-0",
    "+0",
    "5",
    "+5",
    "-5",
    "  42",
    "\t\n\x0b\x0c\r 7",
    " -7",
    " +7",
    "+-5",
    "-+5",
    "--5",
    "++5",
    "5x",
    "5 ",
    "x5",
    "abc",
    "-",
    "+",
    " -",
    "0x",
    "0X",
    "0x1f",
    "0X1F",
    "-0x1f",
    "+0xff",
    "0xg",
    "0x ",
    " 0x10 ",
    "1f",
    "1F",
    "ff",
    "fg",
    "9223372036854775807",
    "9223372036854775808",
    "9223372036854775809",
    "-9223372036854775808",
    "-9223372036854775809",
    "99999999999999999999999999999999999999",
    "-99999999999999999999999999999999999999",
    "0000000000000000000000000000000000000000000012",
    "18446744073709551615",
    "18446744073709551616",
    "0x7fffffffffffffff",
    "0x8000000000000000",
    "0xffffffffffffffff",
    "0x10000000000000000",
    "1.5",
    "1e3",
    "12abc34",
    "\x0b5",
    "\x0c5",
    "5\t",
    "0x0x1",
    "00x1",
    "0x-1",
    "4294967296",
    "4294967297",
    "-4294967297",
    "2147483648",
    "-2147483649",
];

/// c_strtoll (via evutil_strtoll) agrees with libc strtoll on value and endp, for base 10 and 16.
#[test]
fn rw31d_codec_strtoll_matches_libc() {
    for s in STRTOLL_CORPUS {
        for base in [10u32, 16] {
            let ours = evutil_strtoll(s.as_bytes(), base);
            let libc = libc_strtoll(s.as_bytes(), base as i32);
            assert_eq!(ours, libc, "{s:?} base {base}");
        }
    }
}

/// The sscanf("%d") stand-in agrees with libc sscanf: success flag, stored int and consumed count (%n).
#[test]
fn rw31d_codec_scan_d_matches_libc() {
    for s in STRTOLL_CORPUS {
        let mut c = s.as_bytes().to_vec();
        c.push(0);
        let (mut v, mut n): (libc::c_int, libc::c_int) = (-12345, -1);
        // SAFETY: `c` and the format are NUL-terminated; the `%d` and `%n` args are valid c_int out pointers.
        let r = unsafe {
            libc::sscanf(
                c.as_ptr().cast(),
                b"%d%n\0".as_ptr().cast(),
                &mut v as *mut libc::c_int,
                &mut n as *mut libc::c_int,
            )
        };
        let ours = c_scan_d(s.as_bytes(), 0);
        if r == 1 {
            assert_eq!(ours, Some((v, n as usize)), "{s:?}");
        } else {
            assert_eq!(ours, None, "{s:?}");
        }
    }
}

/// Content-Length handling of evhttp_get_body_length: overflow saturates (accepted, then waits for the body),
/// leading spaces are stripped and trailing whitespace trimmed by the header parser (http.c 2136-2137), trailing junk fails, and with duplicate
/// headers evhttp_find_header returns the first.
#[test]
fn rw31d_codec_content_length_overflow_space_duplicate() {
    let bad = ReadAction::Fail(EvhttpRequestError::InvalidHeader);
    for v in [
        "9223372036854775807",
        "9223372036854775808",
        "99999999999999999999999999",
    ] {
        let raw = format!("POST / HTTP/1.1\r\nContent-Length: {v}\r\n\r\n");
        assert_eq!(read_all(raw.as_bytes()).0, ReadAction::More, "{v}");
    }
    let raw = b"POST / HTTP/1.1\r\nContent-Length: -99999999999999999999\r\n\r\n";
    assert_eq!(read_all(raw).0, bad);
    for (v, ok) in [
        ("   2", true),
        ("\t2", true),
        ("2 ", true),
        ("2\t", true),
        ("2 x", false),
    ] {
        let raw = format!("POST / HTTP/1.1\r\nContent-Length:{v}\r\n\r\nab");
        let (act, req, _, _) = read_all(raw.as_bytes());
        if ok {
            assert_eq!(
                (act, req.input_buffer.as_slice()),
                (ReadAction::Done, &b"ab"[..]),
                "{v:?}"
            );
        } else {
            assert_eq!(act, bad, "{v:?}");
        }
    }
    let (act, req, _, _) =
        read_all(b"POST / HTTP/1.1\r\nContent-Length: 2\r\nContent-Length: 9\r\n\r\nabcdefghi");
    assert_eq!(act, ReadAction::Done);
    assert_eq!(req.input_buffer, b"ab");
    let (act, _, _, _) =
        read_all(b"POST / HTTP/1.1\r\nContent-Length: 2\r\nContent-Length: x\r\n\r\nab");
    assert_eq!(act, ReadAction::Done);
    assert_eq!(
        read_all(b"POST / HTTP/1.1\r\nContent-Length: x\r\nContent-Length: 2\r\n\r\nab").0,
        bad
    );
}
