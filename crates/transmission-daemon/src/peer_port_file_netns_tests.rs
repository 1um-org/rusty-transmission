use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::Duration;

use tr_engine::EnvMode;

use super::{ENV, NETNS_FILE, NETNS_MISMATCH_POLLS, POLL_INTERVAL, PeerPortFile, read_netns};
use crate::temp_root::unique_temp_root;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const OURS: &str = "net:[4026532771]";
const NEW: &str = "net:[4026532999]";

struct TempDir(PathBuf);

impl TempDir {
    fn new(label: &str) -> io::Result<Self> {
        let path = unique_temp_root(&format!("tr-netns-{label}"));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A poller on `dir/forwarded_port` (holding 51413) whose own namespace id is `OURS`.
fn watcher(dir: &TempDir) -> Result<PeerPortFile, Box<dyn std::error::Error>> {
    let port_file = dir.0.join("forwarded_port");
    fs::write(&port_file, "51413\n")?;
    let path = port_file.to_string_lossy().into_owned();
    let env = EnvMode::Fixed([(ENV.into(), path.into())].into_iter().collect());
    let mut watcher =
        PeerPortFile::from_env(&env, 51413).ok_or_else(|| io::Error::other("no watcher"))?;
    watcher.netns = Some((OURS.into(), dir.0.join(NETNS_FILE)));
    Ok(watcher)
}

#[test]
fn read_netns_trims_and_treats_missing_or_empty_as_unknown() -> TestResult {
    let dir = TempDir::new("read")?;
    let file = dir.0.join(NETNS_FILE);
    assert_eq!(read_netns(&file), None);
    fs::write(&file, "\n")?;
    assert_eq!(read_netns(&file), None);
    fs::write(&file, format!("{OURS}\n"))?;
    assert_eq!(read_netns(&file).as_deref(), Some(OURS));
    Ok(())
}

#[test]
fn netns_symlink_to_regular_file_is_read() -> TestResult {
    let dir = TempDir::new("symlink")?;
    let target = dir.0.join("target");
    fs::write(&target, OURS)?;
    let path = dir.0.join(NETNS_FILE);
    std::os::unix::fs::symlink(target, &path)?;
    assert_eq!(read_netns(&path).as_deref(), Some(OURS));
    Ok(())
}

#[test]
fn netns_fifo_is_ignored_without_blocking() -> TestResult {
    crate::exit_reason::check_fifo_in_subprocess(
        "peer_port_file::netns_tests::netns_fifo_is_ignored_without_blocking",
        NETNS_FILE,
        |path| assert_eq!(read_netns(path), None),
    )
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn mismatch_fails_only_after_consecutive_polls_and_a_match_resets() -> TestResult {
    let dir = TempDir::new("mismatch")?;
    let file = dir.0.join(NETNS_FILE);
    let mut watcher = watcher(&dir)?;

    fs::write(&file, format!("{OURS}\n"))?;
    watcher.check_netns()?;
    fs::write(&file, format!("{NEW}\n"))?;
    for _ in 1..NETNS_MISMATCH_POLLS {
        watcher.check_netns()?;
    }
    // Back to ours before the limit: the count starts over.
    fs::write(&file, format!("{OURS}\n"))?;
    watcher.check_netns()?;
    fs::write(&file, format!("{NEW}\n"))?;
    for _ in 1..NETNS_MISMATCH_POLLS {
        watcher.check_netns()?;
    }
    let error = watcher
        .check_netns()
        .err()
        .ok_or_else(|| io::Error::other("no exit"))?;
    assert!(error.to_string().contains(NEW), "{error}");
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn missing_file_or_unknown_own_namespace_skips_the_check() -> TestResult {
    let dir = TempDir::new("skip")?;
    let mut watcher = watcher(&dir)?;
    for _ in 0..=NETNS_MISMATCH_POLLS {
        watcher.check_netns()?;
    }
    fs::write(dir.0.join(NETNS_FILE), format!("{NEW}\n"))?;
    watcher.netns = None;
    for _ in 0..=NETNS_MISMATCH_POLLS {
        watcher.check_netns()?;
    }
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn next_port_fails_after_the_namespace_stays_different() -> TestResult {
    let dir = TempDir::new("poll")?;
    let mut watcher = watcher(&dir)?;
    fs::write(dir.0.join(NETNS_FILE), format!("{NEW}\n"))?;
    let start = tokio::time::Instant::now();
    let polls = POLL_INTERVAL * u32::from(NETNS_MISMATCH_POLLS) + Duration::from_secs(1);
    let result = tokio::time::timeout(polls, watcher.next_port()).await?;
    assert!(result.is_err());
    assert!(start.elapsed() >= POLL_INTERVAL * u32::from(NETNS_MISMATCH_POLLS));
    // The restart policy must get the daemon back within seconds, not a minute.
    assert!(start.elapsed() <= Duration::from_secs(10));
    Ok(())
}

#[cfg(target_os = "linux")]
#[test]
fn own_namespace_is_read_from_proc() {
    let id = super::own_netns().unwrap_or_default();
    assert!(id.starts_with("net:["), "{id}");
}
