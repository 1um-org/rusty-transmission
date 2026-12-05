//! Encoding and decoding of UDP relay frames.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use tr_codec::CodecError;

use super::MAX_DATAGRAM;

/// Encodes the original destination (or source on receive), followed by the raw datagram.
pub fn encode_relay_frame(addr: SocketAddr, payload: &[u8]) -> Result<Vec<u8>, CodecError> {
    let header_len = if addr.is_ipv4() { 10 } else { 22 };
    if payload.len() > MAX_DATAGRAM - header_len {
        return Err(CodecError::TooLarge {
            max: MAX_DATAGRAM - header_len,
        });
    }
    let mut out = Vec::with_capacity(header_len + payload.len());
    out.extend_from_slice(b"TR\x01");
    match addr.ip() {
        IpAddr::V4(ip) => {
            out.push(4);
            out.extend_from_slice(&ip.octets());
        }
        IpAddr::V6(ip) => {
            out.push(6);
            out.extend_from_slice(&ip.octets());
        }
    }
    out.extend_from_slice(&addr.port().to_be_bytes());
    out.extend_from_slice(payload);
    Ok(out)
}

pub fn decode_relay_frame(bytes: &[u8]) -> Result<(SocketAddr, &[u8]), CodecError> {
    let [b'T', b'R', 1, family, tail @ ..] = bytes else {
        return Err(CodecError::Invalid("invalid UDP relay header".into()));
    };
    let (ip, tail) = match family {
        4 => tail
            .split_first_chunk::<4>()
            .map(|(&ip, tail)| (Ipv4Addr::from(ip).into(), tail)),
        6 => tail
            .split_first_chunk::<16>()
            .map(|(&ip, tail)| (Ipv6Addr::from(ip).into(), tail)),
        _ => {
            return Err(CodecError::Invalid(
                "invalid UDP relay address family".into(),
            ));
        }
    }
    .ok_or(CodecError::Truncated("UDP relay address"))?;
    let (&port, payload) = tail
        .split_first_chunk::<2>()
        .ok_or(CodecError::Truncated("UDP relay port"))?;
    Ok((SocketAddr::new(ip, u16::from_be_bytes(port)), payload))
}
