use tr_codec::InfoHash;
use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};

use super::*;
use crate::torrent::Torrent;

fn dnd_entry() -> Result<TorrentEntry, Box<dyn std::error::Error>> {
    let (ps, count) = (16_384u32, 610u32);
    let file = |i, len, begin_piece, end_piece| TorrentFile {
        path: format!("f{i}"),
        length: len,
        begin_piece,
        end_piece,
    };
    let meta = TorrentMetainfo {
        info_hash: Some(InfoHash::from_bytes([1; 20])),
        name: "dnd-endgame".into(),
        piece_size: ps,
        piece_count: count,
        pieces: vec![[1; 20]; count as usize],
        total_size: u64::from(count) * u64::from(ps),
        files: vec![
            file(0, 600 * u64::from(ps), 0, 600),
            file(1, 10 * u64::from(ps), 600, 610),
        ],
        ..TorrentMetainfo::default()
    };
    Ok(TorrentEntry::new(
        Torrent::from_metainfo(TorrentId(1), meta)?,
        String::new(),
        None,
        0,
    ))
}

#[test]
fn allow_dup_gates_on_dnd_endgame_and_full_pipeline() -> Result<(), Box<dyn std::error::Error>> {
    let (mut entry, mut plans) = (dnd_entry()?, std::collections::BTreeMap::new());
    assert!(!with_plan(&mut plans, TorrentId(1), &entry, |p| {
        is_endgame(&entry, &p.wanted, p.wanted_blocks)
    }));
    entry.resume.dnd = vec![true, false];
    entry.flags.bump_dnd();
    assert!(with_plan(&mut plans, TorrentId(1), &entry, |p| {
        is_endgame(&entry, &p.wanted, p.wanted_blocks)
    }));

    let blocks = entry.torrent.blocks;
    let mut avail = Bitfield::new(blocks.piece_count() as usize);
    avail.set_has_all();
    let (completed, own, cands) = (
        &entry.torrent.completed_blocks,
        PieceIo::new(blocks),
        [600, 601, 602, 603],
    );
    let src = PickSource {
        blocks,
        completed,
        avail: &avail,
        own_pieces: &own,
    };
    let (_, reqs) = pick_requests(&cands, 4, false, &src, |_| true);
    assert!(reqs.is_empty());

    let (_, full) = pick_requests(&cands, 2, true, &src, |r| r.piece >= 602);
    assert_eq!(
        full.iter().map(|r| r.piece).collect::<Vec<_>>(),
        vec![600, 601]
    );

    let (_, dup) = pick_requests(&cands, 4, true, &src, |r| r.piece >= 602);
    assert_eq!(
        dup.iter().map(|r| r.piece).collect::<Vec<_>>(),
        vec![600, 601, 602, 603]
    );
    Ok(())
}
