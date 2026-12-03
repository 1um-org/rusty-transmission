//! HTTP Basic credentials and the bounded authentication failure ledger.

use std::collections::{BTreeMap, VecDeque};
use std::net::IpAddr;

use http::HeaderMap;
use http::header::AUTHORIZATION;
use tr_codec::crypto::ssha1;

const MAX_TRACKED_IPS: usize = 4_096;
const DECAY_SECONDS: i64 = 300;

pub(super) struct Credentials {
    pub(super) username: String,
    pub(super) salted_password: String,
}

impl Credentials {
    pub(super) fn allows(&self, headers: &HeaderMap) -> bool {
        let all = headers.get_all(AUTHORIZATION);
        let mut values = all.iter();
        let Some(value) = values.next().filter(|_| values.next().is_none()) else {
            return false;
        };
        let Some(raw) = value.to_str().ok() else {
            return false;
        };
        let mut fields = raw.split_ascii_whitespace();
        let (Some(scheme), Some(token), None) = (fields.next(), fields.next(), fields.next())
        else {
            return false;
        };
        if !scheme.eq_ignore_ascii_case("Basic") {
            return false;
        }
        let Some(decoded) = decode_base64(token) else {
            return false;
        };
        let Some((username, password)) = std::str::from_utf8(&decoded)
            .ok()
            .and_then(|text| text.split_once(':'))
        else {
            return false;
        };
        let password_matches = ssha1::verify(&self.salted_password, password);
        password_matches && username == self.username
    }
}

fn decode_base64(encoded: &str) -> Option<Vec<u8>> {
    if encoded.is_empty() || !encoded.len().is_multiple_of(4) {
        return None;
    }
    let mut decoded = Vec::with_capacity(encoded.len() / 4 * 3);
    let (chunks, _) = encoded.as_bytes().as_chunks::<4>();
    let mut chunks = chunks.iter().peekable();
    while let Some([a, b, c, d]) = chunks.next() {
        let a = digit(*a)?;
        let b = digit(*b)?;
        decoded.push((a << 2) | (b >> 4));
        if *c == b'=' && *d == b'=' {
            return (b & 15 == 0 && chunks.peek().is_none()).then_some(decoded);
        }
        let c = digit(*c)?;
        decoded.push((b << 4) | (c >> 2));
        if *d == b'=' {
            return (c & 3 == 0 && chunks.peek().is_none()).then_some(decoded);
        }
        decoded.push((c << 6) | digit(*d)?);
    }
    Some(decoded)
}

fn digit(byte: u8) -> Option<u8> {
    Some(match byte {
        b'A'..=b'Z' => byte - b'A',
        b'a'..=b'z' => byte - b'a' + 26,
        b'0'..=b'9' => byte - b'0' + 52,
        b'+' => 62,
        b'/' => 63,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{Attempts, IpAddr};

    #[test]
    fn ipv6_failures_share_a_64_bucket() {
        let mut attempts = Attempts::default();
        let a: IpAddr = "2001:db8:1:2::1".parse().unwrap_or(IpAddr::from([0; 4]));
        let b: IpAddr = "2001:db8:1:2:ffff::9"
            .parse()
            .unwrap_or(IpAddr::from([0; 4]));
        let other: IpAddr = "2001:db8:1:3::1".parse().unwrap_or(IpAddr::from([0; 4]));
        attempts.failed(a, 0);
        attempts.failed(b, 0);
        assert!(attempts.blocked(a, 2, 1));
        assert!(attempts.blocked(b, 2, 1));
        assert!(!attempts.blocked(other, 2, 1));
    }
}

struct Failure {
    count: u64,
    expires: i64,
}

#[derive(Default)]
pub(super) struct Attempts {
    failures: BTreeMap<IpAddr, Failure>,
    recency: VecDeque<IpAddr>,
}

/// IPv6 peers share one failure bucket per /64; IPv4 stays per-address.
fn bucket(address: IpAddr) -> IpAddr {
    match address {
        IpAddr::V6(v6) => IpAddr::V6((u128::from(v6) & (u128::MAX << 64)).into()),
        v4 => v4,
    }
}

impl Attempts {
    pub(super) fn blocked(&mut self, address: IpAddr, threshold: u64, now: i64) -> bool {
        let address = bucket(address);
        let count = self.count(address, now);
        if count > 0 {
            self.touch(address);
        }
        count >= threshold
    }

    pub(super) fn failed(&mut self, address: IpAddr, now: i64) {
        let address = bucket(address);
        let count = self.count(address, now);
        if count == 0
            && self.failures.len() == MAX_TRACKED_IPS
            && let Some(oldest) = self.recency.pop_front()
        {
            self.failures.remove(&oldest);
        }
        self.failures.insert(
            address,
            Failure {
                count: count.saturating_add(1),
                expires: now.saturating_add(DECAY_SECONDS),
            },
        );
        self.touch(address);
    }

    pub(super) fn succeeded(&mut self, address: IpAddr) {
        let address = bucket(address);
        if self.failures.remove(&address).is_some()
            && let Some(index) = self.recency.iter().position(|&recent| recent == address)
        {
            self.recency.remove(index);
        }
    }

    fn count(&mut self, address: IpAddr, now: i64) -> u64 {
        match self.failures.get(&address) {
            Some(previous) if now < previous.expires => previous.count,
            Some(_) => {
                self.succeeded(address);
                0
            }
            None => 0,
        }
    }

    fn touch(&mut self, address: IpAddr) {
        if let Some(index) = self.recency.iter().position(|&recent| recent == address) {
            self.recency.remove(index);
        }
        self.recency.push_back(address);
    }
}
