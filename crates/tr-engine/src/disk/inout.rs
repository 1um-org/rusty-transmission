//! Positioned I/O for a single open file.

use std::fs::File;
use std::io::{self, ErrorKind};
use std::os::unix::fs::FileExt;

/// Reads the entire buffer at the given offset, leaving the file cursor untouched.
pub fn read_at_all(file: &File, mut buffer: &mut [u8], mut offset: u64) -> io::Result<()> {
    check_range(offset, buffer.len())?;
    while !buffer.is_empty() {
        let count = match file.read_at(buffer, offset) {
            Ok(0) => return Err(ErrorKind::UnexpectedEof.into()),
            Ok(count) => count,
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        buffer = buffer.get_mut(count..).ok_or(ErrorKind::InvalidData)?;
        offset += count as u64;
    }
    Ok(())
}

/// Writes the entire buffer at the given offset, leaving the file cursor untouched.
pub fn write_at_all(file: &File, mut buffer: &[u8], mut offset: u64) -> io::Result<()> {
    check_range(offset, buffer.len())?;
    while !buffer.is_empty() {
        let count = match file.write_at(buffer, offset) {
            Ok(0) => return Err(ErrorKind::WriteZero.into()),
            Ok(count) => count,
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        buffer = buffer.get(count..).ok_or(ErrorKind::InvalidData)?;
        offset += count as u64;
    }
    Ok(())
}

fn check_range(offset: u64, len: usize) -> io::Result<()> {
    if len != 0 && offset.saturating_add(len as u64) > i64::MAX as u64 {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "file range exceeds off_t",
        ));
    }
    Ok(())
}
