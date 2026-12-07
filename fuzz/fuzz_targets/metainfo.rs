#![no_main]
#![forbid(unsafe_code)]

use libfuzzer_sys::fuzz_target;
use tr_codec::crypto::sha1_digest;
use tr_codec::metainfo::{
    is_subpath_sanitized, makemeta, parse_torrent, sanitize_subpath, MakemetaInput,
};
use tr_codec::InfoHash;

const MAX_RAW_METAINFO: usize = 1_048_576;
const MAX_RAW_PATH: usize = 4_096;

fuzz_target!(|input: &[u8]| {
    let raw = input
        .get(..input.len().min(MAX_RAW_METAINFO))
        .unwrap_or_default();
    if !check_raw(raw) {
        std::process::abort();
    }
    if let Some(&[name, size, flags]) = input.first_chunk::<3>() {
        if !check(name, size, flags) {
            std::process::abort();
        }
    }
});

fn check_raw(data: &[u8]) -> bool {
    let path_slice = data.get(..data.len().min(MAX_RAW_PATH)).unwrap_or_default();
    let text = String::from_utf8_lossy(path_slice);
    for os_specific in [false, true] {
        let out = sanitize_subpath(&text, os_specific);
        if out.starts_with('/')
            || out.ends_with('/')
            || out.split('/').any(|p| matches!(p, "." | ".."))
            || (os_specific && sanitize_subpath(&out, os_specific) != out)
        {
            return false;
        }
        let parts_strict: Vec<_> = text
            .split('/')
            .map(|part| sanitize_subpath(part, os_specific))
            .filter(|part| !part.is_empty())
            .collect();
        let parts_nonempty_in: Vec<_> = text
            .split('/')
            .filter(|part| !part.is_empty())
            .map(|part| sanitize_subpath(part, os_specific))
            .collect();
        let strict = parts_strict.join("/");
        let fallback = parts_nonempty_in.join("/").trim_matches('/').to_owned();
        if out != strict && (os_specific || out != fallback) {
            return false;
        }
    }
    let Ok(meta) = parse_torrent(data) else {
        return true;
    };
    if meta.info_dict_size == 0 {
        return meta.info_hash.is_some();
    }
    let raw_info = meta
        .info_dict_offset
        .checked_add(meta.info_dict_size)
        .and_then(|end| data.get(meta.info_dict_offset..end));
    matches!((raw_info, meta.info_hash),
        (Some(info), Some(hash)) if !info.is_empty() && sha1_digest(info) == *hash.as_bytes())
}

fn check(name: u8, size: u8, flags: u8) -> bool {
    let root = format!("fixture-{name}");
    let original = match (flags / 4) % 5 {
        0 => ".",
        1 => "..",
        2 => "  folder.  ",
        3 => "COM1",
        _ => "résumé.txt",
    };
    let expected = match original {
        "." => "_.",
        ".." => "_..",
        "  folder.  " => "folder",
        "COM1" => "_COM1",
        _ => "résumé.txt",
    };
    let clean = sanitize_subpath(original, false);
    let first = format!("{root}/entry-{clean}.txt");
    if clean != expected || !is_subpath_sanitized(&first, false) {
        return false;
    }
    let second = format!("{root}/empty");
    let payload = vec![name; usize::from(size) + 1];
    let piece = sha1_digest(&payload);
    let files = [(first.as_str(), payload.len() as u64), (second.as_str(), 0)];
    let is_private = flags & 1 != 0;
    let input = MakemetaInput {
        name: &root,
        files: &files,
        piece_size: 16_384,
        piece_hashes: &[piece],
        is_private,
        ..MakemetaInput::default()
    };
    let Ok(bytes) = makemeta(&input) else {
        return false;
    };
    let Ok(meta) = parse_torrent(&bytes) else {
        return false;
    };
    let Some(info) = meta
        .info_dict_offset
        .checked_add(meta.info_dict_size)
        .and_then(|end| bytes.get(meta.info_dict_offset..end))
    else {
        return false;
    };
    meta.name == root
        && meta.is_private == is_private
        && meta.total_size == payload.len() as u64
        && meta.piece_size == input.piece_size
        && meta.piece_count == 1
        && meta.pieces == [piece]
        && meta
            .files
            .iter()
            .map(|file| (file.path.as_str(), file.length))
            .eq(files)
        && meta.info_hash == Some(InfoHash::from_bytes(sha1_digest(info)))
}
