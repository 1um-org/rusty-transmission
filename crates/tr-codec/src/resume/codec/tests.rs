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

#[test]
fn queue_stalled_round_trips_and_is_written_only_when_set() -> Result<(), crate::CodecError> {
    for (value, written) in [(Some(true), true), (Some(false), false), (None, false)] {
        let data = crate::resume::ResumeData {
            queue_stalled: value,
            ..Default::default()
        };
        let bytes = super::encode(&data, crate::compat::Style::Tr4);
        assert_eq!(bytes.windows(13).any(|w| w == b"queue_stalled"), written);
        let back = super::decode(&bytes, None)?;
        assert_eq!(back.queue_stalled, value.filter(|&v| v));
    }
    Ok(())
}
