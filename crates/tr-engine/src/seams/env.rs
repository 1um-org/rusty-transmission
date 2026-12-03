//! Seeded RNG, environment, and local-zone seams.

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Component, Path};

use tr_codec::crypto::Xoshiro256;
use tr_codec::tzif::LocalZone;

#[derive(Clone, Debug, Default)]
pub enum RngMode {
    #[default]
    Os,
    Seeded(u64),
}

impl RngMode {
    pub fn fill_bytes(&mut self, bytes: &mut [u8]) -> io::Result<()> {
        if bytes.is_empty() {
            return Ok(());
        }
        match self {
            Self::Os => File::open("/dev/urandom")?.read_exact(bytes),
            Self::Seeded(seed) => {
                let mut rng = Xoshiro256::from_seed(*seed);
                *seed = rng.next_u64();
                rng.fill_bytes(bytes);
                Ok(())
            }
        }
    }

    pub fn next_u64(&mut self) -> io::Result<u64> {
        let mut bytes = [0; 8];
        self.fill_bytes(&mut bytes)?;
        Ok(u64::from_le_bytes(bytes))
    }
}

#[derive(Clone, Debug, Default)]
pub enum EnvMode {
    #[default]
    Process,
    Fixed(BTreeMap<OsString, OsString>),
}

impl EnvMode {
    pub fn var_os(&self, key: impl AsRef<OsStr>) -> Option<OsString> {
        match self {
            Self::Process => std::env::var_os(key),
            Self::Fixed(vars) => vars.get(key.as_ref()).cloned(),
        }
    }

    pub fn var(&self, key: impl AsRef<OsStr>) -> Option<String> {
        self.var_os(key)?.into_string().ok()
    }
}

pub fn load_local_zone(env: &EnvMode) -> LocalZone {
    let tz = env.var("TZ");
    if tz.as_deref() == Some("") {
        return LocalZone::utc();
    }
    if let Some(zone) = tz
        .as_deref()
        .and_then(|spec| LocalZone::from_posix_tz(spec).ok())
    {
        return zone;
    }
    if matches!(env, EnvMode::Fixed(_)) {
        return LocalZone::utc();
    }

    let zonefile = tz.as_deref().and_then(|spec| {
        let path = Path::new(spec.strip_prefix(':').map_or(spec, |value| value));
        if path.is_absolute() {
            Some(path.to_path_buf())
        } else if path
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
        {
            Some(Path::new("/usr/share/zoneinfo").join(path))
        } else {
            None
        }
    });
    let bytes = zonefile
        .as_deref()
        .and_then(|path| fs::read(path).ok())
        .or_else(|| fs::read("/etc/localtime").ok());
    LocalZone::resolve(tz.as_deref(), bytes.as_deref())
}
