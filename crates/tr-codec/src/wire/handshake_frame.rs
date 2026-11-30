use super::{
    BT_FLAG_DHT, BT_FLAG_FEXT, BT_FLAG_LTEP, BT_HANDSHAKE_LEN, BT_INCOMING_HANDSHAKE_LEN,
    BT_PROTOCOL_HEADER, CRYPTO_PROVIDE_PLAINTEXT, CRYPTO_PROVIDE_RC4, MSE_MAX_IA_LEN,
    MSE_MAX_PAD_LEN,
};
use crate::crypto::sha1_digest;
use crate::{CodecError, InfoHash, PeerId};

pub const MSE_VC: [u8; 8] = [0u8; 8];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum EncryptionMode {
    ClearPreferred = 0,
    EncryptionPreferred = 1,
    EncryptionRequired = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BtHandshakeFlags {
    pub ltep: bool,
    pub fext: bool,
    pub dht: bool,
}

impl BtHandshakeFlags {
    pub const fn for_dht(allows_dht: bool) -> Self {
        Self {
            ltep: true,
            fext: true,
            dht: allows_dht,
        }
    }

    pub fn to_bytes(self) -> [u8; 8] {
        let mut bytes = [0u8; 8];
        for (bit, on) in [
            (BT_FLAG_LTEP, self.ltep),
            (BT_FLAG_FEXT, self.fext),
            (BT_FLAG_DHT, self.dht),
        ] {
            if let (true, Some(slot)) = (on, bytes.get_mut(bit / 8)) {
                *slot |= 0x80u8 >> (bit % 8);
            }
        }
        bytes
    }

    pub fn from_bytes(raw: [u8; 8]) -> Self {
        let on = |bit: usize| {
            raw.get(bit / 8)
                .is_some_and(|b| (*b & (0x80u8 >> (bit % 8))) != 0)
        };
        Self {
            ltep: on(BT_FLAG_LTEP),
            fext: on(BT_FLAG_FEXT),
            dht: on(BT_FLAG_DHT),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BtHandshake {
    pub flags: BtHandshakeFlags,
    pub info_hash: InfoHash,
    pub peer_id: PeerId,
}

fn add(a: usize, b: usize) -> Result<usize, CodecError> {
    a.checked_add(b)
        .ok_or_else(|| CodecError::Invalid("offset overflow".into()))
}

fn read_array<const N: usize>(buf: &[u8], start: usize) -> Result<[u8; N], CodecError> {
    let end = add(start, N)?;
    buf.get(start..end)
        .and_then(|s| s.try_into().ok())
        .ok_or(CodecError::Truncated("unexpected end of buffer"))
}

pub fn encode_bt_handshake(
    flags: BtHandshakeFlags,
    info_hash: &InfoHash,
    peer_id: &PeerId,
) -> [u8; BT_HANDSHAKE_LEN] {
    let mut out = [0u8; BT_HANDSHAKE_LEN];
    let fb = flags.to_bytes();
    for (off, src) in [
        (0, BT_PROTOCOL_HEADER.as_slice()),
        (20, fb.as_slice()),
        (28, info_hash.as_bytes()),
        (48, peer_id.as_bytes()),
    ] {
        if let Some(dst) = add(off, src.len())
            .ok()
            .and_then(|end| out.get_mut(off..end))
        {
            dst.copy_from_slice(src);
        }
    }
    out
}

pub fn decode_bt_handshake_prefix(buf: &[u8]) -> Result<(BtHandshakeFlags, InfoHash), CodecError> {
    if buf.len() < BT_INCOMING_HANDSHAKE_LEN {
        return Err(CodecError::Truncated("bt handshake prefix"));
    }
    if buf.get(..20) != Some(BT_PROTOCOL_HEADER.as_slice()) {
        return Err(CodecError::Invalid("invalid bt protocol header".into()));
    }
    Ok((
        BtHandshakeFlags::from_bytes(read_array(buf, 20)?),
        InfoHash::from_bytes(read_array(buf, 28)?),
    ))
}

pub fn decode_bt_handshake(buf: &[u8]) -> Result<BtHandshake, CodecError> {
    if buf.len() < BT_HANDSHAKE_LEN {
        return Err(CodecError::Truncated("bt handshake"));
    }
    let (flags, info_hash) = decode_bt_handshake_prefix(buf)?;
    Ok(BtHandshake {
        flags,
        info_hash,
        peer_id: PeerId::from_bytes(read_array(buf, 48)?),
    })
}

pub const fn crypto_provide(mode: EncryptionMode) -> u32 {
    match mode {
        EncryptionMode::ClearPreferred => CRYPTO_PROVIDE_PLAINTEXT | CRYPTO_PROVIDE_RC4,
        EncryptionMode::EncryptionPreferred | EncryptionMode::EncryptionRequired => {
            CRYPTO_PROVIDE_RC4
        }
    }
}

pub fn crypto_select(mode: EncryptionMode, peer_provide: u32) -> Result<u32, CodecError> {
    let prefs: &[u32] = match mode {
        EncryptionMode::EncryptionRequired => &[CRYPTO_PROVIDE_RC4],
        EncryptionMode::EncryptionPreferred => &[CRYPTO_PROVIDE_RC4, CRYPTO_PROVIDE_PLAINTEXT],
        EncryptionMode::ClearPreferred => &[CRYPTO_PROVIDE_PLAINTEXT, CRYPTO_PROVIDE_RC4],
    };
    prefs
        .iter()
        .copied()
        .find(|&c| (peer_provide & c) != 0)
        .ok_or_else(|| CodecError::Invalid("no compatible MSE crypto mode".into()))
}

fn check_single_mode(val: u32) -> Result<u32, CodecError> {
    if val == CRYPTO_PROVIDE_PLAINTEXT || val == CRYPTO_PROVIDE_RC4 {
        Ok(val)
    } else {
        Err(CodecError::Invalid(
            "invalid MSE crypto_select value".into(),
        ))
    }
}

pub fn validate_crypto_select(local_provide: u32, peer_select: u32) -> Result<u32, CodecError> {
    check_single_mode(peer_select)?;
    if (local_provide & peer_select) == 0 {
        return Err(CodecError::Invalid(
            "peer selected unoffered MSE crypto mode".into(),
        ));
    }
    Ok(peer_select)
}

fn req_secret_hash(prefix: &[u8; 4], secret: &[u8; 96]) -> [u8; 20] {
    let mut buf = [0u8; 100];
    if let Some(dst) = buf.get_mut(..4) {
        dst.copy_from_slice(prefix);
    }
    if let Some(dst) = buf.get_mut(4..100) {
        dst.copy_from_slice(secret);
    }
    sha1_digest(&buf)
}

fn xor_20(a: &[u8; 20], b: &[u8; 20]) -> [u8; 20] {
    let mut out = [0u8; 20];
    for (dst, (&x, &y)) in out.iter_mut().zip(a.iter().zip(b.iter())) {
        *dst = x ^ y;
    }
    out
}

pub fn req1_hash(secret: &[u8; 96]) -> [u8; 20] {
    req_secret_hash(b"req1", secret)
}

pub fn req2_hash(info_hash: &InfoHash) -> [u8; 20] {
    let mut buf = [0u8; 24];
    if let Some(dst) = buf.get_mut(..4) {
        dst.copy_from_slice(b"req2");
    }
    if let Some(dst) = buf.get_mut(4..24) {
        dst.copy_from_slice(info_hash.as_bytes());
    }
    sha1_digest(&buf)
}

pub fn req3_xor_hash(secret: &[u8; 96], info_hash: &InfoHash) -> [u8; 20] {
    xor_20(&req2_hash(info_hash), &req_secret_hash(b"req3", secret))
}
pub fn recover_req2_hash(xored: &[u8; 20], secret: &[u8; 96]) -> [u8; 20] {
    xor_20(xored, &req_secret_hash(b"req3", secret))
}

fn validate_bounded_len(len: usize, max: usize) -> Result<u16, CodecError> {
    if len > max {
        return Err(CodecError::TooLarge { max });
    }
    u16::try_from(len).map_err(|_| CodecError::TooLarge { max })
}

pub fn validate_pad_len(len: usize) -> Result<u16, CodecError> {
    validate_bounded_len(len, MSE_MAX_PAD_LEN)
}
pub fn validate_ia_len(len: usize) -> Result<u16, CodecError> {
    validate_bounded_len(len, MSE_MAX_IA_LEN)
}

fn write_mse_header(word: u32, pad: &[u8], out: &mut Vec<u8>) -> Result<(), CodecError> {
    let pad_len = validate_pad_len(pad.len())?;
    out.extend_from_slice(&MSE_VC);
    out.extend_from_slice(&word.to_be_bytes());
    out.extend_from_slice(&pad_len.to_be_bytes());
    out.extend_from_slice(pad);
    Ok(())
}

fn read_mse_header(buf: &[u8], ctx: &'static str) -> Result<(u32, usize), CodecError> {
    if buf.len() < 14 {
        return Err(CodecError::Truncated(ctx));
    }
    if buf.get(..8) != Some(MSE_VC.as_slice()) {
        return Err(CodecError::Invalid("invalid MSE VC".into()));
    }
    Ok((
        u32::from_be_bytes(read_array(buf, 8)?),
        usize::from(u16::from_be_bytes(read_array(buf, 12)?)),
    ))
}

pub fn encode_mse_step3_payload(
    provide: u32,
    pad_c: &[u8],
    ia: &[u8],
    out: &mut Vec<u8>,
) -> Result<(), CodecError> {
    let ia_len = validate_ia_len(ia.len())?;
    write_mse_header(provide, pad_c, out)?;
    out.extend_from_slice(&ia_len.to_be_bytes());
    out.extend_from_slice(ia);
    Ok(())
}

pub fn decode_mse_step3_payload(buf: &[u8]) -> Result<(u32, &[u8], usize), CodecError> {
    let (provide, pad_c_len) = read_mse_header(buf, "mse step3 header")?;
    validate_pad_len(pad_c_len)?;
    let ia_len_pos = add(14, pad_c_len)?;
    let ia_start = add(ia_len_pos, 2)?;
    if buf.len() < ia_start {
        return Err(CodecError::Truncated("mse step3 pad_c / ia_len"));
    }
    let ia_len = usize::from(u16::from_be_bytes(read_array(buf, ia_len_pos)?));
    validate_ia_len(ia_len)?;
    let end = add(ia_start, ia_len)?;
    let ia_slice = buf
        .get(ia_start..end)
        .ok_or(CodecError::Truncated("mse step3 initial payload"))?;
    Ok((provide, ia_slice, end))
}

pub fn encode_mse_step4_payload(
    select: u32,
    pad_d: &[u8],
    out: &mut Vec<u8>,
) -> Result<(), CodecError> {
    write_mse_header(check_single_mode(select)?, pad_d, out)
}

pub fn decode_mse_step4_payload(buf: &[u8]) -> Result<(u32, usize), CodecError> {
    let (select, pad_d_len) = read_mse_header(buf, "mse step4 header")?;
    check_single_mode(select)?;
    validate_pad_len(pad_d_len)?;
    let end = add(14, pad_d_len)?;
    if buf.len() < end {
        return Err(CodecError::Truncated("mse step4 pad_d"));
    }
    Ok((select, end))
}
