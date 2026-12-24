//! BEP 29 v1 wire format and the extension chain.

use std::net::SocketAddr;

use tr_codec::CodecError;

pub const HEADER_LEN: usize = 20;
pub const IPV4_MTU: usize = 1402;
pub const IPV6_MTU: usize = 1232;
const EXT_SACK: u8 = 1;
const EXT_BITS: u8 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PacketKind {
    Data = 0,
    Fin = 1,
    State = 2,
    Reset = 3,
    Syn = 4,
}

impl TryFrom<u8> for PacketKind {
    type Error = CodecError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Data),
            1 => Ok(Self::Fin),
            2 => Ok(Self::State),
            3 => Ok(Self::Reset),
            4 => Ok(Self::Syn),
            _ => Err(invalid("unknown uTP packet type")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub kind: PacketKind,
    pub connection_id: u16,
    pub timestamp: u32,
    pub timestamp_delta: u32,
    pub window: u32,
    pub seq: u16,
    pub ack: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Packet<'a> {
    pub header: Header,
    pub sack: &'a [u8],
    pub payload: &'a [u8],
}

impl Header {
    /// Decodes the fixed header; also returns the first extension type and the bytes after it.
    pub fn decode(bytes: &[u8]) -> Result<(Self, u8, &[u8]), CodecError> {
        let [
            version_type,
            ext,
            ci0,
            ci1,
            ts0,
            ts1,
            ts2,
            ts3,
            td0,
            td1,
            td2,
            td3,
            w0,
            w1,
            w2,
            w3,
            s0,
            s1,
            a0,
            a1,
            body @ ..,
        ] = bytes
        else {
            return Err(CodecError::Truncated("uTP packet header"));
        };
        if version_type & 15 != 1 {
            return Err(invalid("unsupported uTP version"));
        }
        let header = Self {
            kind: PacketKind::try_from(version_type >> 4)?,
            connection_id: u16::from_be_bytes([*ci0, *ci1]),
            timestamp: u32::from_be_bytes([*ts0, *ts1, *ts2, *ts3]),
            timestamp_delta: u32::from_be_bytes([*td0, *td1, *td2, *td3]),
            window: u32::from_be_bytes([*w0, *w1, *w2, *w3]),
            seq: u16::from_be_bytes([*s0, *s1]),
            ack: u16::from_be_bytes([*a0, *a1]),
        };
        Ok((header, *ext, body))
    }
}

impl<'a> Packet<'a> {
    pub fn decode(bytes: &'a [u8]) -> Result<Self, CodecError> {
        let (header, mut extension, body) = Header::decode(bytes)?;
        let mut payload = body;
        let mut sack = &[][..];
        while extension != 0 {
            let [next, len, rest @ ..] = payload else {
                return Err(CodecError::Truncated("uTP extension header"));
            };
            let Some((data, tail)) = rest.split_at_checked(usize::from(*len)) else {
                return Err(CodecError::Truncated("uTP extension payload"));
            };
            match extension {
                EXT_SACK => sack = data,
                EXT_BITS if data.len() != 8 => return Err(invalid("invalid uTP extension bits")),
                _ => {}
            }
            extension = *next;
            payload = tail;
        }
        Ok(Self {
            header,
            sack,
            payload,
        })
    }

    pub fn encode(self, max_size: usize) -> Result<Vec<u8>, CodecError> {
        let ext_size = if self.sack.is_empty() {
            0
        } else {
            self.sack.len() + 2
        };
        let size = HEADER_LEN
            .saturating_add(ext_size)
            .saturating_add(self.payload.len());
        if size > max_size {
            return Err(CodecError::TooLarge { max: max_size });
        }
        let sack_len = u8::try_from(self.sack.len())
            .map_err(|_| invalid("uTP SACK extension is too large"))?;
        let Header {
            kind,
            connection_id,
            timestamp,
            timestamp_delta,
            window,
            seq,
            ack,
        } = self.header;
        let mut out = Vec::with_capacity(size);
        out.extend([
            (kind as u8) << 4 | 1,
            if sack_len == 0 { 0 } else { EXT_SACK },
        ]);
        out.extend(connection_id.to_be_bytes());
        out.extend(timestamp.to_be_bytes());
        out.extend(timestamp_delta.to_be_bytes());
        out.extend(window.to_be_bytes());
        out.extend(seq.to_be_bytes());
        out.extend(ack.to_be_bytes());
        if sack_len != 0 {
            out.extend([0, sack_len]);
            out.extend(self.sack);
        }
        out.extend(self.payload);
        Ok(out)
    }

    pub fn reset_for(received: Header, now_ms: u64) -> Vec<u8> {
        Self {
            header: Header {
                kind: PacketKind::Reset,
                connection_id: received.connection_id,
                timestamp: timestamp(now_ms),
                timestamp_delta: 0,
                window: 0,
                seq: 0,
                ack: received.seq,
            },
            sack: &[],
            payload: &[],
        }
        .encode(HEADER_LEN)
        .unwrap_or_default()
    }

    pub fn acknowledges(&self, seq: u16) -> bool {
        let relative = seq.wrapping_sub(self.header.ack);
        relative == 0
            || relative > 0x8000
            || relative.checked_sub(2).is_some_and(|bit| {
                self.sack
                    .get(usize::from(bit / 8))
                    .is_some_and(|byte| byte & (1 << (bit % 8)) != 0)
            })
    }
}

pub const fn udp_mtu(addr: SocketAddr) -> usize {
    if addr.is_ipv4() { IPV4_MTU } else { IPV6_MTU }
}

pub(crate) const fn timestamp(now_ms: u64) -> u32 {
    (now_ms as u32).wrapping_mul(1000)
}

fn invalid(message: &str) -> CodecError {
    CodecError::Invalid(message.into())
}
