//! Decode the framed webseed batch payload.

use bytes::Bytes;

use crate::error::EngineError;

pub(super) fn invalid_ws(msg: &str) -> EngineError {
    std::io::Error::new(std::io::ErrorKind::InvalidInput, msg).into()
}

pub fn decode_webseed_batch(mut buf: &[u8]) -> Result<Vec<(u32, Bytes)>, EngineError> {
    let mut blocks = Vec::new();
    while !buf.is_empty() {
        let (head, rest) = buf
            .split_at_checked(8)
            .ok_or_else(|| invalid_ws("short webseed header"))?;
        let (idx_b, len_b) = head
            .split_at_checked(4)
            .ok_or_else(|| invalid_ws("short index"))?;
        let idx = u32::from_le_bytes(idx_b.try_into().map_err(|_| invalid_ws("bad index"))?);
        let len = u32::from_le_bytes(len_b.try_into().map_err(|_| invalid_ws("bad len"))?) as usize;
        let (data, tail) = rest
            .split_at_checked(len)
            .ok_or_else(|| invalid_ws("short webseed body"))?;
        blocks.push((idx, Bytes::copy_from_slice(data)));
        buf = tail;
    }
    Ok(blocks)
}
