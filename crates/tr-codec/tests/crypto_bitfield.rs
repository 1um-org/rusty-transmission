#![forbid(unsafe_code)]

use std::error::Error;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use tr_codec::bitfield::Bitfield;
use tr_codec::crypto::dh768::Dh768;
use tr_codec::crypto::{Rc4, Sha1Hasher, Xoshiro256, sha1_digest, sha256_digest, ssha1};
use tr_codec::geometry::{BlockInfo, FilePieceMap, Span};
use tr_codec::metainfo::mime_type_for_filename;
use tr_codec::{CodecError, InfoHash, InfoHashV2};

#[test]
fn digests_and_salted_passwords_match_upstream_vectors() -> Result<(), CodecError> {
    let expected = InfoHash::from_hex("a94a8fe5ccb19ba61c4c0873d391e987982fbbd3")?;
    assert_eq!(&sha1_digest(b"test"), expected.as_bytes());
    let mut streamed = Sha1Hasher::new();
    for bytes in [b"1".as_slice(), b"22", b"333"] {
        streamed.update(bytes);
    }
    assert_eq!(
        InfoHash::from_bytes(streamed.finalize()).to_hex(),
        "1f74648e50a6a6708ec54ab327a163d5536b7ced"
    );
    assert_eq!(
        InfoHashV2::from_bytes(sha256_digest(b"test")).to_hex(),
        "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"
    );
    for (plain, hash, salt) in [
        (
            "test",
            "{15ad0621b259a84d24dcd4e75b09004e98a3627bAMbyRHJy",
            "AMbyRHJy",
        ),
        ("test", "{a94a8fe5ccb19ba61c4c0873d391e987982fbbd3", ""),
        (
            "test",
            "{d209a21d3bc4f8fc4f8faf347e69f3def597eb170pySy4ai1ZPMjeU1",
            "0pySy4ai1ZPMjeU1",
        ),
        (
            "QNY)(*#$B)!_X$B !_B#($^!)*&$%CV!#)&$C!@$(P*)",
            "{10e2d7acbb104d970514a147cd16d51dfa40fb3c0OSwJtOL",
            "0OSwJtOL",
        ),
    ] {
        assert_eq!(ssha1::hash_with_salt(plain, salt), hash);
        assert!(ssha1::verify(hash, plain));
        assert!(!ssha1::verify(hash, "different password"));
    }
    Ok(())
}

#[test]
fn shared_secret_and_chunked_cipher_interoperate() -> Result<(), CodecError> {
    let alice = Dh768::from_private([0xaa; 20]);
    let bob = Dh768::from_private([0xbb; 20]);
    let secret = alice.shared_secret(&bob.public_key())?;
    assert_eq!(secret, bob.shared_secret(&alice.public_key())?);
    assert_ne!(secret, alice.public_key());
    let plaintext = b"Hello, World!";
    let mut encrypted = *plaintext;
    let mut sender = Rc4::new_mse(&secret)?;
    for chunk in encrypted.chunks_mut(4) {
        sender.apply(chunk);
    }
    assert_ne!(&encrypted, plaintext);
    Rc4::new_mse(&secret)?.apply(&mut encrypted);
    assert_eq!(&encrypted, plaintext);
    assert!(alice.shared_secret(&[0; 96]).is_err());
    Ok(())
}

#[test]
fn upstream_random_buffer_lengths_are_filled_deterministically() -> Result<(), Box<dyn Error>> {
    let seed = 42;
    for length in [32, 100, 1024, 3000] {
        let mut bytes = vec![0; length];
        Xoshiro256::from_seed(seed).fill_bytes(&mut bytes);
        assert!(bytes.iter().copied().any(|b| b != 0));
        assert!(bytes.iter().copied().any(|b| b != 0xff));
        assert_eq!(STANDARD.decode(STANDARD.encode(&bytes))?, bytes);
        let mut repeated = vec![0; length];
        Xoshiro256::from_seed(seed).fill_bytes(&mut repeated);
        assert_eq!(repeated, bytes);
    }
    Ok(())
}

#[test]
fn bitfield_range_counts_match_independent_flag_arrays() -> Result<(), CodecError> {
    let mut rng = Xoshiro256::from_seed(0x4249_5446);
    for _ in 0..10_000 {
        let size = 100 + (rng.next_u64() % 1000) as usize;
        let mid = size / 2;
        let begin = rng.next_u64() as usize % mid;
        let end = mid + rng.next_u64() as usize % mid;
        let flags: Vec<_> = (0..size).map(|_| rng.next_u64() & 1 == 1).collect();
        let mut field = Bitfield::new(size);
        field.set_from_bools(&flags)?;
        let expected = flags
            .iter()
            .skip(begin)
            .take(end - begin)
            .filter(|&&flag| flag);
        assert_eq!(field.count_range(begin, end), expected.count());
        assert!(field.is_valid());
    }
    Ok(())
}

#[test]
fn bitfield_padding_and_set_algebra_follow_the_piece_count() -> Result<(), CodecError> {
    let mut field = Bitfield::new(10);
    field.set_has_all();
    assert_eq!(field.percent(), 1.0);
    assert_eq!(field.raw(), [0xff, 0xc0]);
    assert_eq!(field.count_range(7, 30), 3);
    field.unset_span(2, 8);
    assert_eq!(field.raw(), [0xc0, 0xc0]);
    let mut other = Bitfield::new(10);
    other.set_raw(&[0x21, 0x40])?;
    assert!(field.intersects(&other));
    let mut intersection = field.clone();
    intersection.bit_and_assign(&other);
    assert_eq!(intersection.raw(), [0, 0x40]);
    field.bit_or_assign(&other);
    assert_eq!(field.raw(), [0xe1, 0xc0]);
    field.set_has_none();
    assert_eq!(field.count_range(0, 10), 0);
    assert!(!field.intersects(&other));
    assert!(field.set_raw(&[0xff]).is_err());
    Ok(())
}

#[test]
fn partial_final_piece_and_block_match_upstream_geometry() -> Result<(), CodecError> {
    let block = BlockInfo::BLOCK_SIZE;
    let piece = 4 * block;
    let total = 4 * u64::from(piece) + 1;
    let geometry = BlockInfo::new(total, piece)?;
    assert_eq!((geometry.piece_count(), geometry.block_count()), (5, 17));
    assert_eq!(
        (geometry.piece_size_at(3), geometry.piece_size_at(4)),
        (piece, 1)
    );
    assert_eq!(
        (geometry.block_size_at(15), geometry.block_size_at(16)),
        (block, 1)
    );
    for (piece, begin, end) in [(0, 0, 4), (3, 12, 16), (4, 16, 17)] {
        assert_eq!(geometry.block_span_for_piece(piece), Span { begin, end });
    }
    let loc = geometry.block_last_loc(15);
    assert_eq!(loc.byte, total - 2);
    assert_eq!(
        (loc.piece, loc.piece_offset, loc.block, loc.block_offset),
        (3, piece - 1, 15, block - 1)
    );
    let last = geometry.piece_loc(4, 0, 0);
    assert_eq!((last.byte, last.piece, last.block), (total - 1, 4, 16));
    assert_eq!(
        BlockInfo::new(0, 0)?.block_span_for_piece(0),
        Span { begin: 0, end: 0 }
    );
    Ok(())
}

#[test]
fn zero_length_files_map_to_edge_pieces_but_own_no_bytes() -> Result<(), CodecError> {
    let piece = u64::from(BlockInfo::BLOCK_SIZE);
    let info = BlockInfo::new(10 * piece, BlockInfo::BLOCK_SIZE)?;
    let first = 5 * piece;
    let last = 3 * piece + piece / 2 - 40;
    let files = [
        first,
        0,
        0,
        0,
        0,
        piece / 2,
        piece,
        10,
        9,
        8,
        7,
        6,
        last,
        0,
        0,
        0,
        0,
    ];
    let spans = [
        (0, 5),
        (5, 6),
        (5, 6),
        (5, 6),
        (5, 6),
        (5, 6),
        (5, 7),
        (6, 7),
        (6, 7),
        (6, 7),
        (6, 7),
        (6, 7),
        (6, 10),
        (9, 10),
        (9, 10),
        (9, 10),
        (9, 10),
    ];
    let map = FilePieceMap::from_file_sizes(&info, &files)?;
    assert_eq!(map.file_count(), spans.len());
    for (index, (begin, end)) in spans.into_iter().enumerate() {
        assert_eq!(map.piece_span_for_file(index), Some(Span { begin, end }));
    }
    for (offset, expected) in [
        (0, Some((0, 0))),
        (first - 1, Some((0, first - 1))),
        (first, Some((5, 0))),
        (10 * piece - 1, Some((12, last - 1))),
        (10 * piece, None),
    ] {
        assert_eq!(map.file_offset(offset), expected);
    }
    Ok(())
}

#[test]
fn upstream_filename_mime_fixtures() {
    for (path, mime) in [
        ("music.flac", "audio/x-flac"),
        ("music.FLAC", "audio/x-flac"),
        (".avi", "video/x-msvideo"),
        ("/path/to/FILENAME.AVI", "video/x-msvideo"),
        ("music.ajoijfeisfe", "application/octet-stream"),
    ] {
        assert_eq!(mime_type_for_filename(path), mime, "{path}");
    }
}
