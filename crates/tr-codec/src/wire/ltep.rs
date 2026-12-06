//! LTEP (BEP-10) handshake, `ut_pex` (BEP-11), and `ut_metadata` (BEP-9) codecs.

pub use super::pex::*;

use super::{
    MAX_LTEP_FRAME_LEN, MAX_METADATA_SIZE, METADATA_PIECE_SIZE, MetadataMsgType, UT_METADATA_ID,
    UT_PEX_ID,
};
use crate::bencode::{
    BencValue::{self, Bytes as B, Dict as D, Int as I},
    MAX_NODES_NETWORK, decode_budget, decode_prefix_budget, encode,
};
use crate::{CodecError, IpAddr};

pub const LTEP_MAX_BENCODE_DEPTH: usize = 32;
pub const PEER_REQQ_DEFAULT: u32 = 500;
pub const CLIENT_REQQ_DEFAULT: u32 = 2000;

pub(super) type Dict = std::collections::BTreeMap<Vec<u8>, BencValue>;

pub(super) fn inv(msg: &str) -> CodecError {
    CodecError::Invalid(msg.into())
}
pub(super) fn tl(max: usize) -> CodecError {
    CodecError::TooLarge { max }
}
pub(super) fn dec_dict(bytes: &[u8], prefix: bool) -> Result<(BencValue, usize), CodecError> {
    if bytes.len() > MAX_LTEP_FRAME_LEN {
        return Err(tl(MAX_LTEP_FRAME_LEN));
    }
    if prefix {
        decode_prefix_budget(bytes, LTEP_MAX_BENCODE_DEPTH, MAX_NODES_NETWORK)
    } else {
        decode_budget(bytes, LTEP_MAX_BENCODE_DEPTH, MAX_NODES_NETWORK).map(|v| (v, bytes.len()))
    }
}
pub(super) fn gi(d: &Dict, k: &[u8]) -> Option<i64> {
    d.get(k).and_then(BencValue::as_int)
}
pub(super) fn gb<'a>(d: &'a Dict, k: &[u8]) -> Option<&'a [u8]> {
    d.get(k).and_then(BencValue::as_bytes)
}
pub(super) fn opt_i(d: &mut Dict, k: &[u8], v: Option<i64>) {
    v.map(|x| d.insert(k.to_vec(), I(x)));
}
pub(super) fn opt_b(d: &mut Dict, k: &[u8], v: Option<impl AsRef<[u8]>>) {
    v.map(|x| d.insert(k.to_vec(), B(x.as_ref().to_vec())));
}
pub(super) fn check_meta_sz(sz: i64) -> Result<usize, CodecError> {
    if sz <= 0 {
        return Err(inv("non-positive metadata size"));
    }
    usize::try_from(sz)
        .ok()
        .filter(|&u| u <= MAX_METADATA_SIZE)
        .ok_or(tl(MAX_METADATA_SIZE))
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LtepExtIds {
    pub ut_pex: Option<u8>,
    pub ut_metadata: Option<u8>,
    pub ut_holepunch: Option<bool>,
}
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LtepHandshake {
    pub encrypt_preferred: Option<bool>,
    pub ipv4: Option<[u8; 4]>,
    pub ipv6: Option<[u8; 16]>,
    pub metadata_size: Option<usize>,
    pub listen_port: Option<u16>,
    pub reqq: Option<u32>,
    pub yourip: Option<IpAddr>,
    pub client_version: Option<String>,
    pub upload_only: Option<bool>,
    pub extensions: LtepExtIds,
}

impl LtepHandshake {
    pub fn encode(&self, allow_metadata: bool, allow_pex: bool) -> Result<Vec<u8>, CodecError> {
        let mut d = Dict::new();
        opt_i(&mut d, b"e", self.encrypt_preferred.map(i64::from));
        opt_b(&mut d, b"ipv4", self.ipv4.as_ref());
        opt_b(&mut d, b"ipv6", self.ipv6.as_ref());
        if allow_metadata && let Some(sz) = self.metadata_size.filter(|&s| s > 0) {
            let s = i64::try_from(sz).ok().filter(|_| sz <= MAX_METADATA_SIZE);
            opt_i(
                &mut d,
                b"metadata_size",
                Some(s.ok_or(tl(MAX_METADATA_SIZE))?),
            );
        }
        opt_i(&mut d, b"p", self.listen_port.map(i64::from));
        opt_i(&mut d, b"reqq", self.reqq.map(i64::from));
        if let Some(ip) = self.yourip {
            let b: &[u8] = match &ip {
                IpAddr::V4(a) => a,
                IpAddr::V6(a) => a,
            };
            opt_b(&mut d, b"yourip", Some(b));
        }
        opt_b(&mut d, b"v", self.client_version.as_deref());
        opt_i(&mut d, b"upload_only", self.upload_only.map(i64::from));
        if allow_metadata || allow_pex {
            let mut m = Dict::new();
            let (md, px) = (i64::from(UT_METADATA_ID), i64::from(UT_PEX_ID));
            opt_i(&mut m, b"ut_metadata", allow_metadata.then_some(md));
            opt_i(&mut m, b"ut_pex", allow_pex.then_some(px));
            d.insert(b"m".into(), D(m));
        }
        let out = encode(&D(d));
        (out.len() <= MAX_LTEP_FRAME_LEN)
            .then_some(out)
            .ok_or(tl(MAX_LTEP_FRAME_LEN))
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, CodecError> {
        let (root, _) = dec_dict(bytes, false)?;
        let d = root.as_dict().ok_or_else(|| inv("ltep handshake dict"))?;
        let mut ext = LtepExtIds::default();
        if let Some(m) = d.get(b"m".as_slice()).and_then(BencValue::as_dict) {
            let eid = |k| {
                gi(m, k)
                    .map(u8::try_from)
                    .transpose()
                    .map_err(|_| inv("ltep ext id"))
            };
            (ext.ut_pex, ext.ut_metadata) = (eid(b"ut_pex")?, eid(b"ut_metadata")?);
            ext.ut_holepunch = gi(m, b"ut_holepunch").map(|v| v != 0);
        }
        Ok(Self {
            encrypt_preferred: gi(d, b"e").map(|v| v != 0),
            ipv4: gb(d, b"ipv4").and_then(|b| b.try_into().ok()),
            ipv6: gb(d, b"ipv6").and_then(|b| b.try_into().ok()),
            metadata_size: gi(d, b"metadata_size").map(check_meta_sz).transpose()?,
            listen_port: gi(d, b"p").and_then(|v| u16::try_from(v).ok().filter(|&p| p > 0)),
            reqq: gi(d, b"reqq").and_then(|v| u32::try_from(v).ok().filter(|&r| r > 0)),
            yourip: gb(d, b"yourip").and_then(|b| match b.len() {
                4 => b.try_into().ok().map(IpAddr::V4),
                16 => b.try_into().ok().map(IpAddr::V6),
                _ => None,
            }),
            client_version: gb(d, b"v").map(|b| String::from_utf8_lossy(b).into_owned()),
            upload_only: gi(d, b"upload_only").map(|v| v != 0),
            extensions: ext,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UtMetadata<'a> {
    Request {
        piece: u32,
    },
    Data {
        piece: u32,
        total_size: usize,
        data: &'a [u8],
    },
    Reject {
        piece: u32,
    },
}

fn check_bounds(piece: u32, dlen: usize, total_size: usize) -> Result<(), CodecError> {
    if dlen > METADATA_PIECE_SIZE {
        return Err(tl(METADATA_PIECE_SIZE));
    }
    let tot = u64::try_from(total_size).map_err(|_| inv("total_size overflow"))?;
    let end = u64::from(piece)
        .checked_mul(METADATA_PIECE_SIZE as u64)
        .and_then(|o| o.checked_add(dlen as u64))
        .ok_or_else(|| inv("piece offset overflow"))?;
    (end <= tot)
        .then_some(())
        .ok_or_else(|| inv("piece > total_size"))
}

impl<'a> UtMetadata<'a> {
    pub fn encode(&self, out: &mut Vec<u8>) -> Result<(), CodecError> {
        use MetadataMsgType::*;
        let mut d = Dict::new();
        let (mt, piece, raw) = match *self {
            Self::Request { piece } => (Request, piece, None),
            Self::Reject { piece } => (Reject, piece, None),
            Self::Data {
                piece,
                total_size,
                data,
            } => {
                let tot = i64::try_from(total_size).map_err(|_| tl(MAX_METADATA_SIZE))?;
                check_meta_sz(tot)?;
                check_bounds(piece, data.len(), total_size)?;
                opt_i(&mut d, b"total_size", Some(tot));
                (Data, piece, Some(data))
            }
        };
        opt_i(&mut d, b"msg_type", Some(i64::from(mt as u8)));
        opt_i(&mut d, b"piece", Some(i64::from(piece)));
        let hdr = encode(&D(d));
        if hdr.len().saturating_add(raw.map_or(0, <[u8]>::len)) > MAX_LTEP_FRAME_LEN {
            return Err(tl(MAX_LTEP_FRAME_LEN));
        }
        out.extend_from_slice(&hdr);
        out.extend_from_slice(raw.unwrap_or(&[]));
        Ok(())
    }

    pub fn decode(bytes: &'a [u8]) -> Result<Self, CodecError> {
        use MetadataMsgType::*;
        let (root, used) = dec_dict(bytes, true)?;
        let d = root.as_dict().ok_or_else(|| inv("ut_metadata dict"))?;
        let r_mt = gi(d, b"msg_type").ok_or_else(|| inv("missing msg_type"))?;
        let r_pc = gi(d, b"piece").ok_or_else(|| inv("missing piece"))?;
        let mt = MetadataMsgType::try_from(u8::try_from(r_mt).map_err(|_| inv("msg_type"))?)?;
        let piece = u32::try_from(r_pc).map_err(|_| inv("invalid piece"))?;
        match mt {
            Request | Reject if used < bytes.len() => Err(CodecError::TrailingBytes {
                count: bytes.len() - used,
            }),
            Request => Ok(Self::Request { piece }),
            Reject => Ok(Self::Reject { piece }),
            Data => {
                let tot = gi(d, b"total_size").ok_or_else(|| inv("missing total_size"))?;
                let total_size = check_meta_sz(tot)?;
                let data = bytes
                    .get(used..)
                    .ok_or(CodecError::Truncated("ut_metadata"))?;
                if data.is_empty() {
                    return Err(inv("empty ut_metadata data"));
                }
                check_bounds(piece, data.len(), total_size)?;
                Ok(Self::Data {
                    piece,
                    total_size,
                    data,
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ltep_rejects_over_network_node_budget() {
        let mut hs = Vec::with_capacity(65_600 * 3 + 16);
        hs.extend_from_slice(b"d1:xl");
        for _ in 0..65_600 {
            hs.extend_from_slice(b"i1e");
        }
        hs.extend_from_slice(b"ee");
        assert_eq!(
            LtepHandshake::decode(&hs),
            Err(CodecError::TooLarge {
                max: MAX_NODES_NETWORK
            })
        );
        let mut meta = Vec::with_capacity(hs.len() + 24);
        meta.extend_from_slice(b"d8:msg_typei0e5:piecei0e1:xl");
        for _ in 0..65_600 {
            meta.extend_from_slice(b"i1e");
        }
        meta.extend_from_slice(b"ee");
        assert_eq!(
            UtMetadata::decode(&meta),
            Err(CodecError::TooLarge {
                max: MAX_NODES_NETWORK
            })
        );
    }
}
