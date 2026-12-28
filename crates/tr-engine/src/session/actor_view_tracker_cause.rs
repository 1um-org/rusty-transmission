//! Log-safe causes of failed tracker requests.
//!
//! Every label is a fixed text or a status code: never a URL, a body, a passkey or a hash.

use std::io::ErrorKind;

use http::StatusCode;
use tr_codec::CodecError;

use crate::discovery::TrackerErrorKind;
use crate::error::EngineError;
use crate::net::http_fetch::UNSUPPORTED_CODING;

/// Why the HTTP exchange itself failed.
pub(super) fn http_cause(error: &EngineError, status: Option<StatusCode>) -> String {
    if let Some(code) = status {
        return format!("HTTP status {}", code.as_u16());
    }
    let kind = TrackerErrorKind::http(error, None);
    if kind != TrackerErrorKind::InvalidResponse {
        return kind.as_str().to_owned();
    }
    let detail = match error {
        EngineError::Codec(CodecError::TooLarge { .. }) => "response body is too large",
        EngineError::Codec(_) => "gzip body could not be decoded",
        EngineError::Io(io) if io.kind() == ErrorKind::InvalidData => {
            if io.to_string() == UNSUPPORTED_CODING {
                "unsupported content encoding"
            } else {
                "malformed HTTP response"
            }
        }
        _ => "other",
    };
    format!("invalid tracker response ({detail})")
}

/// Why an HTTP 200 body is not a tracker reply, with the kind of content it looks like.
pub(super) fn body_cause(error: &CodecError, body: &[u8]) -> String {
    let detail = match error {
        CodecError::Truncated(_) | CodecError::UnexpectedEof(_) => "cut-off bencode",
        CodecError::TooDeep { .. } => "bencode nested too deeply",
        CodecError::TooLarge { .. } => "too many bencode values",
        CodecError::Invalid(_) => "not a dictionary",
        CodecError::Bencode(_) | CodecError::TrailingBytes { .. } | CodecError::Json(_) => {
            "bencode syntax"
        }
    };
    let looks = match body.trim_ascii_start() {
        [] => "empty",
        [0x1f, 0x8b, ..] => "undeclared gzip",
        [b'<', ..] => "HTML or XML",
        [b'{' | b'[', ..] => "JSON",
        [b'd', ..] => "bencode dictionary",
        _ => "other",
    };
    format!("invalid tracker response ({detail}, body looks like: {looks})")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::tracker_http::parse_announce;

    fn io_error(kind: ErrorKind, message: &str) -> EngineError {
        std::io::Error::new(kind, message.to_owned()).into()
    }

    #[test]
    fn http_causes_name_the_failing_layer_without_the_error_text() {
        let secret = "https://t.test/PASSKEY/announce";
        let other = || io_error(ErrorKind::Other, secret);
        let bad_header = format!("invalid HTTP header parsed {secret}");
        let cases = [
            (other(), Some(StatusCode::NO_CONTENT), "HTTP status 204"),
            (other(), Some(StatusCode::FORBIDDEN), "HTTP status 403"),
            (other(), None, "tracker request failed"),
            (
                CodecError::Invalid(secret.into()).into(),
                None,
                "invalid tracker response (gzip body could not be decoded)",
            ),
            (
                CodecError::TooLarge { max: 4 }.into(),
                None,
                "invalid tracker response (response body is too large)",
            ),
            (
                io_error(ErrorKind::InvalidData, UNSUPPORTED_CODING),
                None,
                "invalid tracker response (unsupported content encoding)",
            ),
            (
                io_error(ErrorKind::InvalidData, &bad_header),
                None,
                "invalid tracker response (malformed HTTP response)",
            ),
        ];
        for (error, status, expected) in cases {
            assert_eq!(http_cause(&error, status), expected);
        }
    }

    #[test]
    fn body_causes_describe_the_shape_and_never_quote_it() {
        let cases: [(&[u8], &str); 6] = [
            (b"", "cut-off bencode, body looks like: empty"),
            (
                b"<html>PASSKEY",
                "bencode syntax, body looks like: HTML or XML",
            ),
            (b"{\"PASSKEY\":1}", "bencode syntax, body looks like: JSON"),
            (
                b"\x1f\x8b\x08PASSKEY",
                "bencode syntax, body looks like: undeclared gzip",
            ),
            (
                b"d7:PASSKEY",
                "cut-off bencode, body looks like: bencode dictionary",
            ),
            (b"7:PASSKEY", "not a dictionary, body looks like: other"),
        ];
        for (body, expected) in cases {
            let cause = parse_announce(body, true)
                .err()
                .map(|e| body_cause(&e, body));
            let expected = format!("invalid tracker response ({expected})");
            assert_eq!(cause, Some(expected));
        }
    }
}
