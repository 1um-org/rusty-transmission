use std::collections::BTreeSet;
use std::path::Path;
use std::time::Duration;
use std::{env, fs, thread};

const MAX_SETTLE_SECS: u64 = 600;
const MAX_BENCODE_SEED: u64 = 65_536;
const MAX_JSONL_SEEDS: usize = 64;

pub(super) fn parse_bench_cfg(
    m: Option<&str>,
    s: Option<&str>,
    ncpu: usize,
    mut log: impl FnMut(&str),
) -> Result<(f64, u64), String> {
    let def_max = (ncpu as f64 * 0.5).max(2.0);
    let cap_max = (ncpu as f64 * 2.0).max(4.0);
    let max = match m.map(str::trim).filter(|v| !v.is_empty()) {
        Some(v) => {
            let raw = v
                .parse::<f64>()
                .ok()
                .filter(|x| x.is_finite() && *x > 0.0)
                .ok_or_else(|| format!("invalid TR_BENCH_MAX_LOAD `{v}`"))?;
            let clamped = raw.min(cap_max);
            if raw > cap_max {
                log(&format!(
                    "WARNING: TR_BENCH_MAX_LOAD={raw:.2} clamped to {clamped:.2} (ncpu={ncpu})"
                ));
            } else {
                log(&format!(
                    "WARNING: TR_BENCH_MAX_LOAD override active ({clamped:.2}, default {def_max:.2})"
                ));
            }
            clamped
        }
        None => def_max,
    };
    let sec = match s.map(str::trim).filter(|v| !v.is_empty()) {
        Some(v) => {
            let raw = v
                .parse::<u64>()
                .map_err(|_| format!("invalid TR_BENCH_SETTLE_SECS `{v}`"))?;
            let clamped = raw.min(MAX_SETTLE_SECS);
            if raw > MAX_SETTLE_SECS {
                log(&format!(
                    "WARNING: TR_BENCH_SETTLE_SECS={raw} clamped to {clamped}s"
                ));
            } else {
                log(&format!(
                    "WARNING: TR_BENCH_SETTLE_SECS override active ({clamped}s, default 120s)"
                ));
            }
            clamped
        }
        None => 120,
    };
    Ok((max, sec))
}

pub(super) fn check_bench_host_load(ncpu: usize) -> Result<(), String> {
    let ev = |k| env::var(k).ok();
    let (a, m, s) = (
        ev("TR_BENCH_ALLOW_BUSY"),
        ev("TR_BENCH_MAX_LOAD"),
        ev("TR_BENCH_SETTLE_SECS"),
    );
    let (max, sec) = parse_bench_cfg(m.as_deref(), s.as_deref(), ncpu, |msg| eprintln!("{msg}"))?;
    let slp = |d| thread::sleep(Duration::from_secs(d));
    let cfg = (a.as_deref() == Some("1"), ncpu, max, sec, 5);
    crate::check_load_with(cfg, crate::read_host_load1, slp, |msg| eprintln!("{msg}"))
}

pub(super) fn parse_fuzz_manifest_bins(toml: &str) -> Result<BTreeSet<String>, String> {
    let (mut in_bin, mut bins) = (false, BTreeSet::new());
    for line in toml.lines() {
        let s = line.split('#').next().unwrap_or("").trim();
        if s.starts_with('[') && s.ends_with(']') {
            in_bin = s == "[[bin]]";
        } else if in_bin
            && let Some((k, v)) = s.split_once('=')
            && k.trim().trim_matches(['"', '\'']) == "name"
        {
            let name = v.trim().trim_matches(['"', '\'']).to_owned();
            if name.is_empty() || !bins.insert(name.clone()) {
                return Err(format!(
                    "fuzz/Cargo.toml: invalid or duplicate bin `{name}`"
                ));
            }
        }
    }
    Ok(bins)
}

pub(super) fn verify_fuzz_targets(root: &Path, expected: &str) -> Result<(), String> {
    let want: BTreeSet<String> = expected.split('|').map(str::to_owned).collect();
    let mf = root.join("fuzz/Cargo.toml");
    let raw = fs::read_to_string(&mf).map_err(|e| format!("{}: {e}", mf.display()))?;
    let got = parse_fuzz_manifest_bins(&raw)?;
    if got != want {
        let miss: Vec<_> = want.difference(&got).cloned().collect();
        let extra: Vec<_> = got.difference(&want).cloned().collect();
        return Err(format!(
            "fuzz/Cargo.toml [[bin]] mismatch: missing={miss:?}, extra={extra:?}"
        ));
    }
    let dir = root.join("fuzz/fuzz_targets");
    let mut on_disk = BTreeSet::new();
    for ent in fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let p = ent.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        if p.is_file()
            && p.extension().is_some_and(|e| e == "rs")
            && let Some(stem) = p.file_stem().and_then(|s| s.to_str())
        {
            on_disk.insert(stem.to_owned());
        }
    }
    if on_disk != want {
        let miss: Vec<_> = want.difference(&on_disk).cloned().collect();
        let extra: Vec<_> = on_disk.difference(&want).cloned().collect();
        return Err(format!(
            "fuzz/fuzz_targets mismatch: missing={miss:?}, extra={extra:?}"
        ));
    }
    Ok(())
}

fn copy_ext(
    dir: &Path,
    ext: &str,
    max_bytes: Option<u64>,
    dst: &Path,
    n: &mut usize,
) -> Result<(), String> {
    if !dir.is_dir() {
        return Ok(());
    }
    let mut paths: Vec<_> = fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .into_iter()
        .map(|e| e.path())
        .collect();
    paths.sort();
    for p in paths {
        let ok_ext = p.extension().and_then(|s| s.to_str()) == Some(ext);
        let len = fs::metadata(&p).map_or(0, |m| if m.is_file() { m.len() } else { 0 });
        if ok_ext && len > 0 && max_bytes.is_none_or(|cap| len <= cap) {
            let out = dst.join(format!("seed-{:04}.{ext}", *n));
            fs::copy(&p, &out).map_err(|e| format!("seed {}: {e}", p.display()))?;
            *n += 1;
        }
    }
    Ok(())
}

fn write_seed(dst: &Path, data: &[u8], n: &mut usize) -> Result<(), String> {
    let out = dst.join(format!("inline-{:04}.seed", *n));
    fs::write(&out, data).map_err(|e| format!("seed {}: {e}", out.display()))?;
    *n += 1;
    Ok(())
}

pub(super) fn seed_fuzz_corpus(root: &Path, target: &str, corpus: &Path) -> Result<usize, String> {
    let fix = root.join("crates/tr-codec/tests/fixtures");
    let (lt, ut, ac) = (
        fix.join("libtransmission"),
        fix.join("utils"),
        fix.join("api-compat"),
    );
    let hdata = root.join("crates/tr-harness/data");
    let mut n = 0usize;
    match target {
        "metainfo" => {
            copy_ext(&lt, "torrent", None, corpus, &mut n)?;
            copy_ext(&ut, "torrent", None, corpus, &mut n)?;
        }
        "resume" => copy_ext(&ac, "benc", None, corpus, &mut n)?,
        "magnet" => copy_ext(&lt, "magnet", None, corpus, &mut n)?,
        "bencode" => {
            copy_ext(&ac, "benc", None, corpus, &mut n)?;
            copy_ext(&lt, "torrent", Some(MAX_BENCODE_SEED), corpus, &mut n)?;
            copy_ext(&ut, "torrent", Some(MAX_BENCODE_SEED), corpus, &mut n)?;
        }
        "json_rpc" | "compat" => {
            copy_ext(&hdata, "json", None, corpus, &mut n)?;
            if let Ok(text) = fs::read_to_string(hdata.join("rpc-corpus.jsonl")) {
                let it = text.lines().map(str::trim).filter(|l| !l.is_empty());
                for line in it.take(MAX_JSONL_SEEDS) {
                    write_seed(corpus, line.as_bytes(), &mut n)?;
                }
            }
        }
        "wildmat_url" => {
            copy_ext(&lt, "magnet", None, corpus, &mut n)?;
            write_seed(
                corpus,
                b"\x00https://tracker.example.com:6969/announce?a=1",
                &mut n,
            )?;
            let m = b"\x00magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567&dn=test";
            write_seed(corpus, m, &mut n)?;
        }
        "blocklist" => {
            let b =
                b"desc:1.2.3.4-1.2.3.9\n10.0.0.0/8\n001.002.003.004 - 001.002.003.009 , 000 , x\n";
            write_seed(corpus, b, &mut n)?;
        }
        "bt_wire" => {
            let hs = b"\x13BitTorrent protocol\0\0\0\0\0\x10\0\x0501234567890123456789-TR4140-000000000000";
            write_seed(corpus, hs, &mut n)?;
            write_seed(corpus, b"\0\0\0\x05\x04\0\0\0\x01", &mut n)?;
        }
        "ltep" => {
            let s = b"d1:md11:ut_metadatai1e6:ut_pexi2ee1:v18:Transmission 4.1.4e";
            write_seed(corpus, s, &mut n)?;
        }
        "tracker_udp" => {
            write_seed(
                corpus,
                b"\0\0\0\0\0\0\0\x01\x01\x02\x03\x04\x05\x06\x07\x08",
                &mut n,
            )?;
        }
        "dht_msg" => {
            let s = b"d1:ad2:id20:abcdefghij0123456789e1:q4:ping1:t2:aa1:y1:qe";
            write_seed(corpus, s, &mut n)?;
        }
        "clients" => {
            write_seed(corpus, b"-TR4140-000000000000", &mut n)?;
            write_seed(corpus, b"-qB4600-000000000000", &mut n)?;
        }
        _ => {}
    }
    if n == 0 {
        return Err(format!("{target}: seeded 0 corpus files"));
    }
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{TmpDir, temp_root::unique_temp_root};

    #[test]
    fn bench_cfg_logging_clamping_and_fuzz_seeds() -> Result<(), String> {
        let mut logs = Vec::new();
        assert_eq!(
            parse_bench_cfg(None, None, 10, |m| logs.push(m.to_owned()))?,
            (5.0, 120)
        );
        assert!(logs.is_empty());

        assert_eq!(
            parse_bench_cfg(Some("3.5"), Some("0"), 2, |m| logs.push(m.to_owned()))?,
            (3.5, 0)
        );
        assert_eq!(logs.len(), 2);
        assert!(logs.iter().all(|l| l.contains("WARNING:")));

        logs.clear();
        assert_eq!(
            parse_bench_cfg(Some("999"), Some("9999"), 4, |m| logs.push(m.to_owned()))?,
            (8.0, 600)
        );
        assert!(logs.len() == 2 && logs.iter().all(|l| l.contains("clamped")));
        assert!(parse_bench_cfg(Some("0"), None, 8, |_| {}).is_err());
        assert!(parse_bench_cfg(None, Some("x"), 8, |_| {}).is_err());

        let ws = Path::new(env!("CARGO_MANIFEST_DIR")).parent().ok_or("ws")?;
        verify_fuzz_targets(ws, crate::tier_t3::TARGETS)?;
        assert_eq!(
            parse_fuzz_manifest_bins("[[bin]]\nname = \"a\"\n[[bin]]\nname = \"b\"\n")?.len(),
            2
        );
        assert!(
            parse_fuzz_manifest_bins("[[bin]]\nname = \"a\"\n[[bin]]\nname = \"a\"\n").is_err()
        );

        let tmp = TmpDir(unique_temp_root("xtask-t3-seed"));
        for target in crate::tier_t3::TARGETS.split('|') {
            let dst = tmp.0.join(target);
            fs::create_dir_all(&dst).map_err(|e| format!("{e}"))?;
            let count = seed_fuzz_corpus(ws, target, &dst)?;
            assert!(count >= 1, "{target}: {count}");
            if target == "metainfo" {
                assert!(count >= 20, "metainfo seeds={count}");
            }
            if target == "resume" {
                assert!(count >= 2, "resume seeds={count}");
            }
            if target == "json_rpc" {
                assert!(count >= 10, "json_rpc seeds={count}");
            }
        }
        Ok(())
    }
}
