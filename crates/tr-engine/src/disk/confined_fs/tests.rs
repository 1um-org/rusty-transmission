use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::ConfinedDir;
use crate::error::EngineError;
use crate::seams::PrivacyProfile;

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct Temp(PathBuf);

impl Temp {
    fn new() -> std::io::Result<Self> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let tid = std::thread::current().id();
        let path = std::env::temp_dir().canonicalize()?.join(format!(
            "tr-confstat-{}-{tid:?}-{nanos}",
            std::process::id()
        ));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn stat_len_reports_size_and_absence() -> TestResult {
    let temp = Temp::new()?;
    fs::write(temp.0.join("data"), [7u8; 123])?;
    fs::create_dir(temp.0.join("sub"))?;
    for profile in [PrivacyProfile::VpnStrict, PrivacyProfile::UpstreamCompat] {
        let root = ConfinedDir::open_root(&temp.0, profile)?;
        assert_eq!(root.stat_len("data", profile)?, Some(123));
        assert_eq!(root.stat_len("missing", profile)?, None);
        assert!(matches!(
            root.stat_len("sub", profile),
            Err(EngineError::PathEscape(_))
        ));
        assert!(root.stat_len("../data", profile).is_err());
    }
    Ok(())
}

#[test]
fn stat_len_strict_rejects_symlink() -> TestResult {
    let temp = Temp::new()?;
    fs::write(temp.0.join("real"), b"x")?;
    std::os::unix::fs::symlink("real", temp.0.join("link"))?;
    let strict = PrivacyProfile::VpnStrict;
    let root = ConfinedDir::open_root(&temp.0, strict)?;
    assert!(root.stat_len("link", strict).is_err());
    let compat = PrivacyProfile::UpstreamCompat;
    assert_eq!(root.stat_len("link", compat)?, Some(1));
    Ok(())
}
