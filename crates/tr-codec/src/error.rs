/// Errors produced by `tr-codec` parsers, decoders, and encoders.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CodecError {
    #[error("truncated input: {0}")]
    Truncated(&'static str),
    #[error("unexpected end of input: {0}")]
    UnexpectedEof(&'static str),
    #[error("invalid value: {0}")]
    Invalid(String),
    #[error("nesting depth exceeded max {max}")]
    TooDeep { max: usize },
    #[error("payload size exceeded max {max}")]
    TooLarge { max: usize },
    #[error("{count} trailing byte(s) remaining")]
    TrailingBytes { count: usize },
    #[error("unsupported feature: {0}")]
    Unsupported(&'static str),
    #[error("json error: {0}")]
    Json(String),
    #[error("bencode error: {0}")]
    Bencode(String),
}

impl From<serde_json::Error> for CodecError {
    fn from(e: serde_json::Error) -> Self {
        Self::Json(e.to_string())
    }
}
