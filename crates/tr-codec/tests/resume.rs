#![forbid(unsafe_code)]

mod common;

use std::error::Error;

use tr_codec::bencode::{self, MAX_DEPTH_DEFAULT};
use tr_codec::compat::{convert_benc_incoming, convert_benc_outgoing};
use tr_codec::resume::{self, ResumeData, ResumeShape, fields};
use tr_codec::{InfoHash, Style};

use common::fixture;

fn shape(file_sizes: &[u64]) -> ResumeShape<'_> {
    ResumeShape {
        file_sizes,
        piece_count: 4,
        block_count: 8,
    }
}

#[test]
fn upstream_resume_conversion_all_four_directions() -> Result<(), Box<dyn Error>> {
    let legacy = fixture("api-compat/legacy_resume.benc")?;
    let modern = fixture("api-compat/modern_resume.benc")?;
    for source in [legacy, modern] {
        for (style, expected) in [(Style::Tr4, legacy), (Style::Tr5, modern)] {
            let mut tree = bencode::decode(source, MAX_DEPTH_DEFAULT)?;
            convert_benc_outgoing(&mut tree, style);
            assert_eq!(bencode::encode(&tree), expected, "{style:?}");

            let mut tree = bencode::decode(source, MAX_DEPTH_DEFAULT)?;
            convert_benc_incoming(&mut tree, style);
            assert_eq!(bencode::encode(&tree), expected, "{style:?}");
        }
    }
    Ok(())
}

#[test]
fn resume_fixture_tr4_and_tr5_decode_and_roundtrip() -> Result<(), Box<dyn Error>> {
    let legacy = fixture("api-compat/legacy_resume.benc")?;
    let modern = fixture("api-compat/modern_resume.benc")?;
    let shape = shape(&[1; 7]);
    let legacy_decoded = resume::decode(legacy, Some(shape))?;
    let modern_decoded = resume::decode(modern, Some(shape))?;
    assert_eq!(legacy_decoded, modern_decoded);
    assert_eq!(modern_decoded.downloaded, Some(4_830_420_542));
    assert_eq!(modern_decoded.uploaded, Some(98_667_375_637));
    assert_eq!(modern_decoded.paused, Some(false));
    assert_eq!(modern_decoded.peers_v4.len(), 14);
    assert_eq!(modern_decoded.mtimes.len(), 7);
    assert_eq!(
        modern_decoded
            .speed_limit_down
            .and_then(|limit| limit.speed_bps),
        Some(2_000_000)
    );
    assert!(
        modern_decoded
            .blocks
            .as_ref()
            .is_some_and(|blocks| blocks.has_all())
    );
    // The upstream fixture stores an explicit empty labels list.
    assert_ne!(modern_decoded.fields_loaded & fields::LABELS, 0);
    let mut expected = modern_decoded.clone();
    expected.fields_loaded &= !fields::LABELS;
    for style in [Style::Tr4, Style::Tr5] {
        let encoded = resume::encode(&modern_decoded, style);
        assert_eq!(resume::decode(&encoded, Some(shape))?, expected);
    }
    Ok(())
}

#[test]
fn upstream_resume_legacy_lists_realign_around_empty_files() -> Result<(), Box<dyn Error>> {
    for sizes in [
        [0, 1, 1, 1],
        [1, 0, 1, 1],
        [1, 1, 1, 0],
        [1, 0, 0, 1],
        [0, 1, 0, 1],
    ] {
        let last = sizes
            .iter()
            .rposition(|&size| size != 0)
            .ok_or("nonempty file")?;
        let mut saved = ResumeData::default();
        let mut expected = ResumeData::default();
        for (index, size) in sizes.into_iter().enumerate() {
            let name = if index == last {
                "root/renamed".into()
            } else {
                format!("root/f{index}")
            };
            let dnd = index == last;
            let priority = i8::from(dnd);
            let mtime = if index == last { 1_756_689_844 } else { 0 };
            if size != 0 {
                saved.filenames.push(name.clone());
                saved.dnd.push(dnd);
                saved.file_priorities.push(priority);
                saved.mtimes.push(mtime);
            }
            expected
                .filenames
                .push(if size == 0 { String::new() } else { name });
            expected.dnd.push(dnd);
            expected.file_priorities.push(priority);
            expected.mtimes.push(mtime);
        }
        for style in [Style::Tr4, Style::Tr5] {
            let loaded = resume::decode(&resume::encode(&saved, style), Some(shape(&sizes)))?;
            assert_eq!(loaded.filenames, expected.filenames, "{sizes:?}");
            assert_eq!(loaded.dnd, expected.dnd, "{sizes:?}");
            assert_eq!(
                loaded.file_priorities, expected.file_priorities,
                "{sizes:?}"
            );
            assert_eq!(loaded.mtimes, expected.mtimes, "{sizes:?}");
        }
    }
    Ok(())
}

#[test]
fn upstream_resume_full_length_and_unusable_lists() -> Result<(), Box<dyn Error>> {
    let sizes = [1, 0, 1, 1];
    let shape = shape(&sizes);
    let mut saved = ResumeData {
        filenames: ["root/f0", "root/f1", "root/renamed", "root/f3"]
            .map(String::from)
            .to_vec(),
        dnd: vec![false, true, false, true],
        file_priorities: vec![0, 1, -1, 0],
        ..ResumeData::default()
    };
    let loaded = resume::decode(&resume::encode(&saved, Style::Tr5), Some(shape))?;
    assert_eq!(loaded.filenames, saved.filenames);
    assert_eq!(loaded.dnd, saved.dnd);
    assert_eq!(loaded.file_priorities, saved.file_priorities);

    for (file_sizes, length) in [([1, 1, 1, 1], 3), (sizes, 2), (sizes, 5)] {
        saved.filenames = (0..length).map(|index| format!("root/f{index}")).collect();
        saved.dnd = vec![true; length];
        saved.file_priorities = vec![1; length];
        let loaded = resume::decode(
            &resume::encode(&saved, Style::Tr4),
            Some(self::shape(&file_sizes)),
        )?;
        assert!(loaded.filenames.is_empty(), "{file_sizes:?}, {length}");
        assert!(loaded.dnd.is_empty(), "{file_sizes:?}, {length}");
        assert!(
            loaded.file_priorities.is_empty(),
            "{file_sizes:?}, {length}"
        );
    }
    saved.filenames = ["root/renamed", "root/f2", "root/f3", "root/f3"]
        .map(String::from)
        .to_vec();
    assert!(
        resume::decode(&resume::encode(&saved, Style::Tr4), Some(shape))?
            .filenames
            .is_empty()
    );

    let invalid_entry = b"d5:filesl12:root/renamedi0e17:root/also-renamedee";
    let loaded = resume::decode(invalid_entry, Some(shape))?;
    assert_eq!(
        loaded.filenames,
        ["root/renamed", "", "", "root/also-renamed"]
    );
    Ok(())
}

#[test]
fn paused_legacy_resume_without_blocks_preserves_run_flag_and_names() -> Result<(), Box<dyn Error>>
{
    let data = b"d6:pausedi1e8:progressd6:mtimesli0eeee";
    let legacy = resume::decode(data, Some(shape(&[1])))?;
    assert_eq!(legacy.paused, Some(true));
    assert_eq!(legacy.blocks, None);
    let run = resume::decode_fields(data, Some(shape(&[1])), fields::RUN)?;
    assert_eq!(run.fields_loaded, fields::RUN);
    assert_eq!(run.paused, Some(true));
    for style in [Style::Tr4, Style::Tr5] {
        let bytes = resume::encode(&legacy, style);
        let reloaded = resume::decode(&bytes, Some(shape(&[1])))?;
        assert_eq!(reloaded.paused, Some(true));
        assert_eq!(reloaded.blocks, None);
    }

    let hash = InfoHash::from_hex("0123456789abcdef1023456789abcdef01234567")?;
    assert_eq!(
        resume::legacy_resume_filename("book", &hash),
        "book.0123456789abcdef.resume"
    );
    assert_eq!(
        resume::resume_filename(&hash),
        "0123456789abcdef1023456789abcdef01234567.resume"
    );
    Ok(())
}
