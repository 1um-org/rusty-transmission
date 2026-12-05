use crate::CodecError;
use crate::bencode::MAX_DEPTH_DEFAULT;
use crate::resume::{ResumeData, ResumeShape, fields as F};

mod encode;
mod helpers;
mod root;
mod state;
mod stream;
mod sub;
#[cfg(test)]
mod tests;

pub use encode::encode;
use stream::ResumeVisitor;

/// Decodes all recognized resume fields from bencoded `bytes`.
pub fn decode(bytes: &[u8], shape: Option<ResumeShape<'_>>) -> Result<ResumeData, CodecError> {
    decode_fields(bytes, shape, F::ALL)
}

/// Decodes the subset of resume fields selected by `fields_to_load` from bencoded `bytes`.
pub fn decode_fields(
    bytes: &[u8],
    shape: Option<ResumeShape<'_>>,
    mut fields_to_load: u64,
) -> Result<ResumeData, CodecError> {
    if (fields_to_load & F::PROGRESS) != 0 {
        fields_to_load |= F::DOWNLOAD_DIR | F::INCOMPLETE_DIR;
    }
    let mut visitor = ResumeVisitor::new(bytes, shape, fields_to_load);
    let consumed = crate::bencode::decode_stream(bytes, MAX_DEPTH_DEFAULT, &mut visitor)?;
    if consumed < bytes.len() {
        return Err(CodecError::TrailingBytes {
            count: bytes.len() - consumed,
        });
    }
    visitor.finish()
}
