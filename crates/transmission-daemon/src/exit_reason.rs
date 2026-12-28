//! Why the last run exited, carried to the next one for telemetry
//! (`process.prev_exit_reason`).

use std::fs;
use std::fs::{File, OpenOptions};
use std::io::{self, Read as _, Write as _};
use std::os::unix::fs::{MetadataExt as _, OpenOptionsExt as _};
use std::path::Path;

const FILE: &str = "last-exit-reason";
const NETNS_REJOIN: &str = "netns_rejoin";
const MAX_BYTES: usize = 64;
const OPEN_FLAGS: i32 = nix::libc::O_NOFOLLOW | nix::libc::O_NONBLOCK;

fn check_file(file: &File) -> io::Result<()> {
    let metadata = file.metadata()?;
    if metadata.is_file() && metadata.nlink() == 1 {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "exit reason must be a regular file with one link",
        ))
    }
}

fn write_record(path: &Path) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(OPEN_FLAGS)
        .open(path)?;
    check_file(&file)?;
    file.set_len(0)?;
    file.write_all(NETNS_REJOIN.as_bytes())
}

/// Records that this run exits to re-join the VPN sidecar's network namespace.
pub fn record_netns_rejoin(config_dir: &Path) {
    if let Err(error) = write_record(&config_dir.join(FILE)) {
        log::warn!("Could not record the exit reason: {error}");
    }
}

/// Consumes the previous run's record: 1 for `netns_rejoin`, otherwise 0.
pub fn take(config_dir: &Path) -> u64 {
    let path = config_dir.join(FILE);
    let Ok(file) = OpenOptions::new()
        .read(true)
        .custom_flags(OPEN_FLAGS)
        .open(&path)
    else {
        return 0;
    };
    let mut bytes = Vec::new();
    if check_file(&file).is_err()
        || file
            .take(MAX_BYTES as u64 + 1)
            .read_to_end(&mut bytes)
            .is_err()
    {
        return 0;
    }
    let reason = u64::from(
        bytes.len() <= MAX_BYTES && String::from_utf8_lossy(&bytes).trim() == NETNS_REJOIN,
    );
    if let Err(error) = fs::remove_file(&path) {
        log::warn!("Could not clear the exit reason: {error}");
    }
    reason
}

#[cfg(test)]
pub(crate) fn check_fifo_in_subprocess(
    test: &str,
    filename: &str,
    check: impl FnOnce(&Path),
) -> Result<(), Box<dyn std::error::Error>> {
    use std::process::Command;
    use std::time::{Duration, Instant};

    const PREFIX: &str = "tr-daemon-test-fifo";
    let cwd = std::env::current_dir()?;
    if cwd
        .file_name()
        .is_some_and(|name| name.to_string_lossy().starts_with(PREFIX))
    {
        check(&cwd.join(filename));
        return Ok(());
    }

    let dir = crate::temp_root::unique_temp_root(PREFIX);
    fs::create_dir(&dir)?;
    let result = (|| -> Result<(), Box<dyn std::error::Error>> {
        use nix::sys::stat::Mode;
        nix::unistd::mkfifo(&dir.join(filename), Mode::S_IRUSR | Mode::S_IWUSR)?;
        let mut child = Command::new(std::env::current_exe()?)
            .args([test, "--exact", "--nocapture"])
            .current_dir(&dir)
            .spawn()?;
        let deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < deadline {
            if let Some(status) = child.try_wait()? {
                return if status.success() {
                    Ok(())
                } else {
                    Err(std::io::Error::other(format!("FIFO child exited with {status}")).into())
                };
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        child.kill()?;
        child.wait()?;
        Err(std::io::Error::other(format!("{test} blocked on a FIFO")).into())
    })();
    fs::remove_dir_all(dir)?;
    result
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::symlink;

    use super::{FILE, NETNS_REJOIN, check_fifo_in_subprocess, fs, record_netns_rejoin, take};
    use crate::temp_root::unique_temp_root;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn record_is_reported_once() -> Result<(), Box<dyn std::error::Error>> {
        let dir = unique_temp_root("tr-exit-reason");
        std::fs::create_dir_all(&dir)?;
        assert_eq!(take(&dir), 0);
        record_netns_rejoin(&dir);
        assert_eq!(take(&dir), 1);
        assert_eq!(take(&dir), 0);
        std::fs::remove_dir(&dir)?;
        Ok(())
    }

    fn check_link(use_symlink: bool) -> TestResult {
        let dir = unique_temp_root("tr-exit-reason-link");
        fs::create_dir(&dir)?;
        let file = dir.join(FILE);
        let target = dir.join("target");
        let original = format!("{NETNS_REJOIN}\n");
        fs::write(&target, &original)?;
        if use_symlink {
            symlink(&target, &file)?;
        } else {
            fs::hard_link(&target, &file)?;
        }

        record_netns_rejoin(&dir);
        let count = take(&dir);
        let link_kept = fs::symlink_metadata(&file).is_ok();
        let contents = fs::read_to_string(&target)?;
        fs::remove_dir_all(dir)?;
        assert_eq!((contents, count, link_kept), (original, 0, true));
        Ok(())
    }

    #[test]
    fn symlink_is_ignored_without_touching_the_target() -> TestResult {
        check_link(true)
    }

    #[test]
    fn hard_link_is_ignored_without_touching_the_target() -> TestResult {
        check_link(false)
    }

    #[test]
    fn take_rejects_records_over_64_bytes() -> TestResult {
        let dir = unique_temp_root("tr-exit-reason-size");
        fs::create_dir(&dir)?;
        let file = dir.join(FILE);
        let record = format!("{NETNS_REJOIN:64}");
        fs::write(&file, &record)?;
        let count_at_limit = take(&dir);
        fs::write(&file, format!("{record} "))?;
        let count_over_limit = take(&dir);
        fs::remove_dir_all(dir)?;
        assert_eq!(count_at_limit, 1);
        assert_eq!(count_over_limit, 0);
        Ok(())
    }

    #[test]
    fn take_removes_non_utf8_records() -> TestResult {
        let dir = unique_temp_root("tr-exit-reason-non-utf8");
        fs::create_dir(&dir)?;
        let file = dir.join(FILE);
        fs::write(&file, [0xff])?;
        let count = take(&dir);
        let removed = !file.exists();
        fs::remove_dir_all(dir)?;
        assert_eq!((count, removed), (0, true));
        Ok(())
    }

    #[test]
    fn take_does_not_block_on_a_fifo() -> TestResult {
        check_fifo_in_subprocess(
            "exit_reason::tests::take_does_not_block_on_a_fifo",
            FILE,
            |_| {
                assert_eq!(take(std::path::Path::new(".")), 0);
            },
        )
    }

    #[test]
    fn record_does_not_block_on_a_fifo() -> TestResult {
        check_fifo_in_subprocess(
            "exit_reason::tests::record_does_not_block_on_a_fifo",
            FILE,
            |_| {
                record_netns_rejoin(std::path::Path::new("."));
            },
        )
    }
}
