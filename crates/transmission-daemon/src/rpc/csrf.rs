//! Time-bounded RPC session tokens.

use std::io;

use http::{HeaderMap, HeaderName, HeaderValue};
use tr_engine::{EngineError, RngMode};

pub(super) const SESSION_ID: HeaderName = HeaderName::from_static("x-transmission-session-id");
pub(super) const RPC_VERSION: HeaderName = HeaderName::from_static("x-transmission-rpc-version");

const TOKEN_LENGTH: usize = 48;
const ROTATION_SECONDS: i64 = 3_600;
const ALPHABET: &[u8; 62] = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

pub(super) struct Tokens {
    rng: RngMode,
    current: HeaderValue,
    expires: i64,
}

impl Tokens {
    pub(super) fn new(mut rng: RngMode, now: i64) -> Result<Self, EngineError> {
        let current = generate(&mut rng)?;
        Ok(Self {
            rng,
            current,
            expires: now.saturating_add(ROTATION_SECONDS),
        })
    }

    pub(super) fn current(&mut self, now: i64) -> Result<&HeaderValue, EngineError> {
        if now >= self.expires {
            self.current = generate(&mut self.rng)?;
            self.expires = now.saturating_add(ROTATION_SECONDS);
        }
        Ok(&self.current)
    }
}

pub(super) fn matches(headers: &HeaderMap, token: &HeaderValue) -> bool {
    let all = headers.get_all(SESSION_ID);
    let mut values = all.iter();
    values.next() == Some(token) && values.next().is_none()
}

fn generate(rng: &mut RngMode) -> Result<HeaderValue, EngineError> {
    let mut token = [0; TOKEN_LENGTH];
    let mut entropy = [0; 64];
    let mut remaining = token.iter_mut();
    while !remaining.as_slice().is_empty() {
        rng.fill_bytes(&mut entropy)?;
        // Reject the upper eight values so all 62 characters have equal probability.
        let bytes = entropy.into_iter().filter(|&byte| byte < 248);
        for (byte, slot) in bytes.zip(&mut remaining) {
            let index = usize::from(byte) % ALPHABET.len();
            let value = ALPHABET
                .get(index)
                .ok_or_else(|| io::Error::other("invalid token character"))?;
            *slot = *value;
        }
    }
    HeaderValue::from_bytes(&token)
        .map_err(io::Error::other)
        .map_err(EngineError::from)
}
