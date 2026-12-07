use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use tr_codec::geometry::{BlockInfo, FilePieceMap};
use tr_codec::metainfo::parse_torrent;
use tr_codec::{CodecError, InfoHash};

use super::ConfinedDir;
use super::cache::{
    BlockStorage, TorrentDiskIo, TorrentFileLayout, is_pad_path, layout_paths_with_pads,
};
use super::open_files::OpenFiles;
use super::prealloc::Preallocation;
use super::relocate::{
    RelocateOutcome, RelocateRequest, read_journal_file, relocate_cross_fs, relocate_files,
};
use super::relocate_fs::{MoveCtx, reloc_names};
use super::relocate_journal::{MAX_STATE_FILE, rollback_renames};
use crate::error::EngineError;
use crate::seams::PrivacyProfile;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const STRICT: PrivacyProfile = PrivacyProfile::VpnStrict;
const COMPAT: PrivacyProfile = PrivacyProfile::UpstreamCompat;

struct TempRoots {
    base: PathBuf,
    src: PathBuf,
    dst: PathBuf,
    cfg: PathBuf,
}

impl TempRoots {
    fn new(label: &str) -> std::io::Result<Self> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let tid = std::thread::current().id();
        let base = std::env::temp_dir().canonicalize()?.join(format!(
            "tr-rb-{label}-{}-{tid:?}-{nanos}",
            std::process::id()
        ));
        let (src, dst, cfg) = (base.join("src"), base.join("dst"), base.join("cfg"));
        fs::create_dir(&base)?;
        for dir in [&src, &dst, &cfg] {
            fs::create_dir(dir)?;
        }
        Ok(Self {
            base,
            src,
            dst,
            cfg,
        })
    }

    fn open(
        &self,
        profile: PrivacyProfile,
    ) -> Result<(ConfinedDir, ConfinedDir, ConfinedDir), EngineError> {
        Ok((
            ConfinedDir::open_root(&self.src, profile)?,
            ConfinedDir::open_root(&self.dst, profile)?,
            ConfinedDir::open_root(&self.cfg, profile)?,
        ))
    }

    fn req<'a>(
        &'a self,
        tag: u8,
        dirs: &'a (ConfinedDir, ConfinedDir, ConfinedDir),
        files: &'a [PathBuf],
        profile: PrivacyProfile,
    ) -> RelocateRequest<'a> {
        RelocateRequest {
            info_hash: InfoHash([tag; 20]),
            source_root_path: &self.src,
            destination_root_path: &self.dst,
            source_dir: &dirs.0,
            destination_dir: &dirs.1,
            config_dir: &dirs.2,
            files,
            profile,
        }
    }
}

impl Drop for TempRoots {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

#[test]
fn rollback_failed_reverse_rename_never_overwrites_moved_destination_with_bak() -> TestResult {
    let t = TempRoots::new("rb-bak")?;
    let dirs = t.open(COMPAT)?;
    // Non-empty dir at `src/a.mkv` guarantees reverse rename fails (EISDIR) even as root.
    fs::create_dir(t.src.join("a.mkv"))?;
    fs::write(t.src.join("a.mkv/blocker"), b"x")?;
    for (name, data) in [
        ("a.mkv", b"MOVED-A".as_slice()),
        ("a.mkv.tr-reloc.1.0.bak", b"OLD-A"),
        ("b.mkv", b"MOVED-B"),
        ("b.mkv.tr-reloc.1.0.bak", b"OLD-B"),
    ] {
        fs::write(t.dst.join(name), data)?;
    }
    let ctx = MoveCtx {
        src_root: &t.src,
        dst_root: &t.dst,
        src_dir: &dirs.0,
        dst_dir: &dirs.1,
        cfg_dir: &dirs.2,
        profile: COMPAT,
    };
    rollback_renames(
        &ctx,
        vec![
            (
                Path::new("b.mkv"),
                Some(OsString::from("b.mkv.tr-reloc.1.0.bak")),
            ),
            (
                Path::new("a.mkv"),
                Some(OsString::from("a.mkv.tr-reloc.1.0.bak")),
            ),
        ],
    );
    assert_eq!(fs::read(t.dst.join("a.mkv"))?, b"MOVED-A");
    assert_eq!(fs::read(t.dst.join("a.mkv.tr-reloc.1.0.bak"))?, b"OLD-A");
    assert!(t.src.join("a.mkv/blocker").is_file());
    assert_eq!(fs::read(t.src.join("b.mkv"))?, b"MOVED-B");
    assert_eq!(fs::read(t.dst.join("b.mkv"))?, b"OLD-B");
    assert!(!t.dst.join("b.mkv.tr-reloc.1.0.bak").exists());
    Ok(())
}

#[test]
fn same_fs_prepare_pair_error_rolls_back_and_o1_fds() -> TestResult {
    let t = TempRoots::new("prep-o1")?;
    let dirs = t.open(STRICT)?;
    fs::write(t.src.join("01_ok.bin"), b"NEW-1")?;
    fs::write(t.dst.join("01_ok.bin"), b"OLD-1")?;
    symlink(t.src.join("01_ok.bin"), t.src.join("02_sym.bin"))?;
    let pair = [PathBuf::from("01_ok.bin"), PathBuf::from("02_sym.bin")];
    let err = relocate_files(&t.req(0x22, &dirs, &pair, STRICT))
        .err()
        .ok_or("expected prepare_pair PathEscape")?;
    assert!(matches!(err.source, EngineError::PathEscape(_)));
    assert_eq!(fs::read(t.src.join("01_ok.bin"))?, b"NEW-1");
    assert_eq!(fs::read(t.dst.join("01_ok.bin"))?, b"OLD-1");
    assert_eq!(fs::read_dir(&t.dst)?.count(), 1);

    // 600 distinct subdirs would open 1,200 FDs simultaneously under the old O(N) vector.
    let many = TempRoots::new("o1-fds")?;
    let mdirs = many.open(COMPAT)?;
    let mut files = Vec::with_capacity(600);
    for i in 0..600usize {
        let sub = format!("d{i:03}");
        fs::create_dir(many.src.join(&sub))?;
        let rel = PathBuf::from(format!("{sub}/f.bin"));
        fs::write(many.src.join(&rel), i.to_string().as_bytes())?;
        files.push(rel);
    }
    let moved = relocate_files(&many.req(0x33, &mdirs, &files, COMPAT))?;
    assert_eq!(
        moved,
        RelocateOutcome::Moved {
            files_moved: 600,
            cross_fs: false,
        }
    );
    assert_eq!(fs::read(many.dst.join("d000/f.bin"))?, b"0");
    assert_eq!(fs::read(many.dst.join("d599/f.bin"))?, b"599");
    assert!(!many.src.join("d000").exists() && !many.src.join("d599").exists());
    Ok(())
}

#[test]
fn relocate_truncates_255_byte_leaf_names_safely() -> TestResult {
    let ascii = "a".repeat(255);
    let ascii_b = format!("{}b", "a".repeat(254));
    let utf8 = "あ".repeat(85);
    assert_eq!((ascii.len(), ascii_b.len(), utf8.len()), (255, 255, 255));
    let n1 = reloc_names(OsStr::new(&ascii), "tmp").next().ok_or("n1")?;
    let n2 = reloc_names(OsStr::new(&ascii_b), "tmp")
        .next()
        .ok_or("n2")?;
    let nu = reloc_names(OsStr::new(&utf8), "bak").next().ok_or("nu")?;
    assert_ne!(n1, n2);
    for cand in [&n1, &n2, &nu] {
        let s = cand.to_str().ok_or("valid utf8")?;
        assert!(s.len() <= 255, "len={}", s.len());
    }
    for (label, name, cross) in [
        ("255-a-same", &ascii, false),
        ("255-u-same", &utf8, false),
        ("255-a-xfs", &ascii, true),
        ("255-u-xfs", &utf8, true),
    ] {
        let t = TempRoots::new(label)?;
        let dirs = t.open(STRICT)?;
        fs::write(t.src.join(name), b"SRC-255")?;
        fs::write(t.dst.join(name), b"OLD-255")?;
        let files = [PathBuf::from(name)];
        let req = t.req(0x44, &dirs, &files, STRICT);
        let out = if cross {
            relocate_cross_fs(&req)?
        } else {
            relocate_files(&req)?
        };
        assert_eq!(
            out,
            RelocateOutcome::Moved {
                files_moved: 1,
                cross_fs: cross,
            }
        );
        assert_eq!(fs::read(t.dst.join(name))?, b"SRC-255");
        assert!(!t.src.join(name).exists() && fs::read_dir(&t.dst)?.count() == 1);
    }
    Ok(())
}

#[test]
fn read_journal_file_rejects_oversized_journal_before_reading() -> TestResult {
    let t = TempRoots::new("journal-cap")?;
    let dirs = t.open(COMPAT)?;
    File::create(t.cfg.join("big.move.pending"))?.set_len(MAX_STATE_FILE as u64 + 1)?;
    let err = read_journal_file(&dirs.2, "big.move.pending", COMPAT)
        .err()
        .ok_or("expected TooLarge")?;
    assert!(matches!(
        err,
        EngineError::Codec(CodecError::TooLarge { max }) if max == MAX_STATE_FILE
    ));
    Ok(())
}

#[test]
fn pad_files_zero_fill_reads_and_noop_writes() -> TestResult {
    let hybrid = b"d4:infod5:filesld6:lengthi16388e4:pathl5:a.mp4eed4:attr1:p6:lengthi16380e\
        4:pathl4:.pad5:16380eed6:lengthi4e4:pathl5:b.txt\
        eee4:name3:pkg12:piece lengthi16384e\
        6:pieces60:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaee";
    let meta = parse_torrent(hybrid)?;
    let lengths: Vec<u64> = meta.files.iter().map(|f| f.length).collect();
    let blocks = BlockInfo::new(meta.total_size, meta.piece_size)?;
    let map = FilePieceMap::from_file_sizes(&blocks, &lengths)?;
    let paths = layout_paths_with_pads(&meta.files, |_, f| PathBuf::from(&f.path));
    assert_eq!(
        paths.iter().map(|p| is_pad_path(p)).collect::<Vec<_>>(),
        [false, true, false]
    );
    let t = TempRoots::new("pad-io")?;
    let root = ConfinedDir::open_root(&t.dst, STRICT)?;
    let mut open_files = OpenFiles::new();
    let mut disk_io = TorrentDiskIo {
        open_files: &mut open_files,
        resolve: |id| {
            (id == 1).then_some(TorrentFileLayout {
                root: &root,
                file_pieces: &map,
                paths: &paths,
                preallocation: Preallocation::None,
                profile: STRICT,
            })
        },
    };
    let mut payload = vec![0x11u8; 16_388];
    payload.extend_from_slice(&[0xAAu8; 16_380]);
    payload.extend_from_slice(&[0x22u8; 4]);
    disk_io.write_torrent_bytes(1, 0, &payload)?;
    assert_eq!(fs::read(t.dst.join("pkg/a.mp4"))?, vec![0x11u8; 16_388]);
    assert_eq!(fs::read(t.dst.join("pkg/b.txt"))?, vec![0x22u8; 4]);
    assert!(!t.dst.join("pkg/.pad").exists());
    assert!(disk_io.open_files.get_cached(1, 1, false).is_none());

    let mut read_back = vec![0xFFu8; payload.len()];
    disk_io.read_torrent_bytes(1, 0, &mut read_back)?;
    assert_eq!(
        read_back.get(..16_388),
        Some(vec![0x11u8; 16_388].as_slice())
    );
    assert!(
        read_back
            .get(16_388..32_768)
            .is_some_and(|pad| pad.iter().all(|&b| b == 0))
    );
    assert_eq!(read_back.get(32_768..), Some([0x22u8; 4].as_slice()));
    assert!(!t.dst.join("pkg/.pad").exists());
    Ok(())
}
