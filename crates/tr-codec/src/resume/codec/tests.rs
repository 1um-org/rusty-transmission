use super::{decode, encode};
use crate::{Style, bitfield::Bitfield};

/// 10 TiB of 16 KiB pieces.
const TEN_TIB_PIECES: usize = 10 * 1024 * 1024 * 1024 * 1024 / (16 * 1024);

#[test]
fn roundtrips_ten_tib_bitfield() -> Result<(), Box<dyn std::error::Error>> {
    let mut bf = Bitfield::new(TEN_TIB_PIECES);
    bf.set(0, true);
    bf.set(TEN_TIB_PIECES - 1, true);
    let d = crate::resume::ResumeData {
        pieces: Some(bf),
        ..Default::default()
    };
    let bytes = encode(&d, Style::Tr5);
    let back = decode(&bytes, None)?;
    assert_eq!(
        back.pieces.as_ref().map(Bitfield::raw),
        d.pieces.as_ref().map(Bitfield::raw)
    );
    Ok(())
}
