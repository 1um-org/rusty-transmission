use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::{Preallocation, ZERO_CHUNK, extend_with_zeroes};

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct Temp(PathBuf);

impl Temp {
    fn new() -> std::io::Result<Self> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let tid = std::thread::current().id();
        let path = std::env::temp_dir().canonicalize()?.join(format!(
            "tr-prealloc-{}-{tid:?}-{nanos}",
            std::process::id()
        ));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }

    fn create(&self, name: &str) -> std::io::Result<File> {
        File::options()
            .read(true)
            .write(true)
            .create_new(true)
            .open(self.0.join(name))
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn all_zero(file: &mut File) -> std::io::Result<bool> {
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok(bytes.iter().all(|&b| b == 0))
}

#[test]
fn zero_fill_exactly_one_chunk() -> TestResult {
    let temp = Temp::new()?;
    let mut file = temp.create("a")?;
    extend_with_zeroes(&file, ZERO_CHUNK as u64)?;
    assert_eq!(ZERO_CHUNK, 256 * 1024);
    assert_eq!(file.metadata()?.len(), 256 * 1024);
    assert!(all_zero(&mut file)?);
    Ok(())
}

#[test]
fn zero_fill_spans_chunks_and_resumes() -> TestResult {
    let temp = Temp::new()?;
    let mut file = temp.create("b")?;
    let sentinel = *b"0123456789";
    file.write_all(&sentinel)?;
    let length = ZERO_CHUNK as u64 * 2 + 17;
    extend_with_zeroes(&file, length)?;
    assert_eq!(file.metadata()?.len(), length);
    file.seek(SeekFrom::Start(0))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    assert_eq!(bytes.len(), length as usize);
    assert_eq!(bytes.get(..sentinel.len()), Some(sentinel.as_slice()));
    assert!(
        bytes
            .get(sentinel.len()..)
            .is_some_and(|tail| tail.iter().all(|&b| b == 0))
    );
    Ok(())
}

#[test]
fn preallocation_preserves_nonzero_prefix_sentinel() -> TestResult {
    let temp = Temp::new()?;
    let sentinel = *b"PREALLOC-SENTINEL!";
    let length = 256 * 1024;
    for (name, policy) in [
        ("sparse-sentinel", Preallocation::Sparse),
        ("full-sentinel", Preallocation::Full),
    ] {
        let mut file = temp.create(name)?;
        file.write_all(&sentinel)?;
        policy.apply(&file, length)?;
        assert_eq!(file.metadata()?.len(), length);
        file.seek(SeekFrom::Start(0))?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        assert_eq!(bytes.get(..sentinel.len()), Some(sentinel.as_slice()));
        assert!(
            bytes
                .get(sentinel.len()..)
                .is_some_and(|tail| tail.iter().all(|&b| b == 0))
        );
    }
    Ok(())
}

#[test]
fn full_preallocation_256_kib() -> TestResult {
    let temp = Temp::new()?;
    let length = 256 * 1024;
    for (name, policy) in [
        ("none", Preallocation::None),
        ("sparse", Preallocation::Sparse),
        ("full", Preallocation::Full),
    ] {
        let file = temp.create(name)?;
        policy.apply(&file, length)?;
        let expected = if policy == Preallocation::None {
            0
        } else {
            length
        };
        assert_eq!(file.metadata()?.len(), expected);
    }
    let empty = temp.create("empty")?;
    Preallocation::Full.apply(&empty, 0)?;
    assert_eq!(empty.metadata()?.len(), 0);
    Ok(())
}
