// RW-31d phase 2 stage S1: golden bytes of the replies evhttp itself writes (framing errors and 100 Continue), checked
// three ways: the bytes the RPC server sends (on the evhttp build: the C oracle), the bytes the ported codec
// (rpc_http.rs) produces for the same request, and the bytes fixed below. The Date value is masked ("<date>"); every
// other byte must match. Requests that reach Transmission's handler are not codec replies and are covered by the
// phase-1 rw31d_* tests. Sources: libevent http.c evhttp_send_error (2801), evhttp_send_page_ (3062),
// evhttp_make_header_response (531), evhttp_connection_incoming_fail (656), evhttp_handle_request (3465),
// evhttp_get_body (2215); regress_http.c http_bad_request_test (684), http_allowed_methods_test (951),
// http_negative_content_length_test (3975), http_data_length_constraints_test (4039) analogs.
use super::rw31d_codec::mask_date;
use super::rw31d_common::*;
use crate::rpc_http::*;
use std::io::{Read, Write};

/// The reply the codec writes for `raw` when evhttp answers it itself (the S2 state machine's job, run here on one
/// fully buffered request): the error page of a failed read, the 417, or the 501 of a disallowed method; the 100
/// Continue line when the read waits for a body.
fn codec_reply(raw: &[u8]) -> Vec<u8> {
    let mut buf = raw.to_vec();
    let mut req = EvhttpRequest::new_incoming();
    let mut state = EvconState::ReadingFirstline;
    let mut out = Vec::new();
    let code = match evhttp_read_firstline(&mut state, &mut req, &mut buf, &mut out) {
        ReadAction::More => return out,
        ReadAction::Fail(error) => {
            if evhttp_connection_incoming_fail(&mut req, error) == -1 {
                return out;
            }
            match evhttp_handle_request(&mut req, RPC_ALLOWED_METHODS) {
                HandleRequest::SendError(code) => code,
                HandleRequest::Gencb => panic!("a failed request reached the handler: {raw:?}"),
            }
        }
        ReadAction::SendError(code) => code,
        ReadAction::Done => match evhttp_handle_request(&mut req, RPC_ALLOWED_METHODS) {
            HandleRequest::SendError(code) => code,
            HandleRequest::Gencb => {
                panic!("not a codec reply (Transmission's handler answers): {raw:?}")
            }
        },
        ReadAction::Canceled => panic!("canceled: {raw:?}"),
    };
    evhttp_send_error(&mut req, code, None, &mut out);
    out
}

fn page(code: u16, reason: &str) -> String {
    format!("<HTML><HEAD>\n<TITLE>{code} {reason}</TITLE>\n</HEAD><BODY>\n<H1>{reason}</H1>\n</BODY></HTML>\n")
}

/// The golden error reply: Content-Type, Connection, Date, Content-Length (HEAD: none), in evhttp's order.
fn golden(code: u16, reason: &str, head: bool) -> String {
    let body = page(code, reason);
    let len = if head {
        String::new()
    } else {
        format!("Content-Length: {}\r\n", body.len())
    };
    format!("HTTP/1.1 {code} {reason}\r\nContent-Type: text/html\r\nConnection: close\r\nDate: <date>\r\n{len}\r\n{body}")
}

/// (label, request, golden reply with the Date masked)
fn cases() -> Vec<(&'static str, Vec<u8>, String)> {
    let host = "Host: localhost\r\n";
    vec![
        // P08: no version, no blank line: 400 at once; the request never had a version, so the page is HTTP/1.1
        ("illegal request", b"illegal request\r\n".to_vec(), golden(400, "Bad Request", false)),
        ("version 2.0", b"GET /transmission/rpc HTTP/2.0\r\n\r\n".to_vec(), golden(400, "Bad Request", false)),
        ("bad uri", format!("GET http://[::1/ HTTP/1.1\r\n{host}\r\n").into_bytes(), golden(400, "Bad Request", false)),
        // P18: a header line without a colon
        ("no colon", format!("GET /transmission/rpc HTTP/1.1\r\n{host}NoColon\r\n\r\n").into_bytes(), golden(400, "Bad Request", false)),
        // P12/P13: a negative or non-numeric Content-Length on a method that reads a body
        (
            "negative length",
            format!("POST /transmission/rpc HTTP/1.1\r\n{host}Content-Length: -1\r\n\r\n").into_bytes(),
            golden(400, "Bad Request", false),
        ),
        (
            "non-numeric length",
            format!("POST /transmission/rpc HTTP/1.1\r\n{host}Content-Length: 12abc\r\n\r\n").into_bytes(),
            golden(400, "Bad Request", false),
        ),
        // C01/C02/C03: methods outside GET/POST/OPTIONS
        ("PUT", format!("PUT /transmission/rpc HTTP/1.1\r\n{host}\r\n").into_bytes(), golden(501, "Not Implemented", false)),
        ("PUT 1.0", b"PUT /transmission/rpc HTTP/1.0\r\n\r\n".to_vec(), golden(501, "Not Implemented", false)),
        ("FLOOP", format!("FLOOP /transmission/rpc HTTP/1.1\r\n{host}\r\n").into_bytes(), golden(501, "Not Implemented", false)),
        // C04 without the body bytes (no RST over the reply): HEAD has no Content-Length, the page is still sent
        ("HEAD", format!("HEAD /transmission/rpc HTTP/1.1\r\n{host}\r\n").into_bytes(), golden(501, "Not Implemented", true)),
        // Expect other than 100-continue
        (
            "expect other",
            format!("POST /transmission/rpc HTTP/1.1\r\n{host}Expect: something\r\nContent-Length: 2\r\n\r\n").into_bytes(),
            golden(417, "Expectation Failed", false),
        ),
        // a corrupt chunk size is DATA_TOO_LONG: 413
        (
            "bad chunk",
            format!("POST /transmission/rpc HTTP/1.1\r\n{host}Transfer-Encoding: chunked\r\n\r\nzz\r\n").into_bytes(),
            golden(413, "Request Entity Too Large", false),
        ),
        // a request Connection: close parsed before the error moves the page's Connection header to the end
        (
            "close then bad header",
            format!("GET /transmission/rpc HTTP/1.1\r\n{host}Connection: close\r\nX: a\rb\r\n\r\n").into_bytes(),
            format!(
                "HTTP/1.1 400 Bad Request\r\nContent-Type: text/html\r\nDate: <date>\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                page(400, "Bad Request").len(),
                page(400, "Bad Request")
            ),
        ),
    ]
}

/// The codec's reply for each case is the golden bytes (no server needed).
#[test]
fn rw31d_codec_golden_codec_replies() {
    for (label, raw, want) in cases() {
        assert_eq!(
            String::from_utf8_lossy(&mask_date(&codec_reply(&raw))),
            want,
            "{label}"
        );
    }
}

/// The RPC server (the evhttp build until stage S3) sends the golden bytes for each case, then closes.
#[test]
fn rw31d_codec_golden_server_replies() {
    let rpc = RpcSession::start(|_| {});
    for (label, raw, want) in cases() {
        let got = roundtrip(rpc.port, &raw);
        assert_eq!(String::from_utf8_lossy(&mask_date(&got)), want, "{label}");
    }
}

/// 100 Continue (evhttp_send_continue, http.c 398-412): the server and the codec both write exactly
/// "HTTP/1.1 100 Continue\r\n\r\n" before the body is sent.
#[test]
fn rw31d_codec_golden_100_continue() {
    let raw = b"POST /transmission/rpc HTTP/1.1\r\nHost: localhost\r\nExpect: 100-continue\r\nContent-Length: 2\r\n\r\n";
    let want = b"HTTP/1.1 100 Continue\r\n\r\n";
    assert_eq!(codec_reply(raw), want);
    let rpc = RpcSession::start(|_| {});
    let mut s = connect(rpc.port);
    s.write_all(raw).unwrap();
    let mut got = vec![0u8; want.len()];
    s.read_exact(&mut got).unwrap();
    assert_eq!(got, want);
}
