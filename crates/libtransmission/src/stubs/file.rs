// FORWARD-STUB (D-022): libtransmission/file.h, file.cc, file-posix.cc; replaced by the translation in wave 1
use crate::error::*;
use crate::*;
use std::ffi::{c_char, c_void};

pub type tr_sys_file_t = i32;
pub const TR_BAD_SYS_FILE: tr_sys_file_t = -1;

macro_rules! stub_enum {
    ($name:ident { $($c:ident = $v:expr),* }) => {
        #[repr(transparent)]
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
        pub struct $name(pub u8);
        $(pub const $c: $name = $name($v);)*
    };
}
stub_enum!(tr_sys_file_open_flags_t { TR_SYS_FILE_READ = 1, TR_SYS_FILE_WRITE = 2, TR_SYS_FILE_CREATE = 4, TR_SYS_FILE_TRUNCATE = 8, TR_SYS_FILE_SEQUENTIAL = 16 });
stub_enum!(tr_sys_dir_create_flags_t { TR_SYS_DIR_CREATE_PARENTS = 1 });
stub_enum!(tr_sys_path_type_t { TR_SYS_PATH_IS_FILE = 0, TR_SYS_PATH_IS_DIRECTORY = 1, TR_SYS_PATH_IS_OTHER = 2 });

#[derive(Clone, Copy, Debug, Default)]
pub struct tr_sys_path_info {
    pub r#type: tr_sys_path_type_t,
    pub size: u64,
    pub last_modified_at: i64,
}

pub fn tr_sys_path_get_info(
    path: &[u8],
    flags: i32,
    error: Option<&mut tr_error>,
) -> Option<tr_sys_path_info> {
    unimplemented!("forward stub: tr_sys_path_get_info")
}
pub fn tr_sys_path_copy(
    src_path: *const c_char,
    dst_path: *const c_char,
    error: Option<&mut tr_error>,
) -> bool {
    unimplemented!("forward stub: tr_sys_path_copy")
}
pub fn tr_sys_path_resolve(path: &[u8], error: Option<&mut tr_error>) -> Vec<u8> {
    unimplemented!("forward stub: tr_sys_path_resolve")
}
pub fn tr_sys_path_basename<'a>(path: &'a [u8], error: Option<&mut tr_error>) -> &'a [u8] {
    unimplemented!("forward stub: tr_sys_path_basename")
}
pub fn tr_sys_path_dirname(path: &[u8]) -> &[u8] {
    unimplemented!("forward stub: tr_sys_path_dirname")
}
pub fn tr_sys_path_rename__2<T, U>(
    src_path: &T,
    dst_path: &U,
    error: Option<&mut tr_error>,
) -> bool {
    unimplemented!("forward stub: tr_sys_path_rename__2")
}
pub fn tr_sys_path_remove__2<T>(path: &T, error: Option<&mut tr_error>) -> bool {
    unimplemented!("forward stub: tr_sys_path_remove__2")
}
pub fn tr_sys_file_open(
    path: *const c_char,
    flags: i32,
    permissions: i32,
    error: Option<&mut tr_error>,
) -> tr_sys_file_t {
    unimplemented!("forward stub: tr_sys_file_open")
}
pub fn tr_sys_file_open_temp(
    path_template: *mut c_char,
    error: Option<&mut tr_error>,
) -> tr_sys_file_t {
    unimplemented!("forward stub: tr_sys_file_open_temp")
}
pub fn tr_sys_file_close(handle: tr_sys_file_t, error: Option<&mut tr_error>) -> bool {
    unimplemented!("forward stub: tr_sys_file_close")
}
pub fn tr_sys_file_read(
    handle: tr_sys_file_t,
    buffer: *mut c_void,
    size: u64,
    bytes_read: Option<&mut u64>,
    error: Option<&mut tr_error>,
) -> bool {
    unimplemented!("forward stub: tr_sys_file_read")
}
pub fn tr_sys_file_write(
    handle: tr_sys_file_t,
    buffer: *const c_void,
    size: u64,
    bytes_written: Option<&mut u64>,
    error: Option<&mut tr_error>,
) -> bool {
    unimplemented!("forward stub: tr_sys_file_write")
}
pub fn tr_sys_dir_create__2<T>(
    path: &T,
    flags: i32,
    permissions: i32,
    error: Option<&mut tr_error>,
) -> bool {
    unimplemented!("forward stub: tr_sys_dir_create__2")
}

impl tr_sys_path_info {
    pub fn isFile(&self) -> bool {
        unimplemented!("forward stub: tr_sys_path_info::isFile")
    }
    pub fn isFolder(&self) -> bool {
        unimplemented!("forward stub: tr_sys_path_info::isFolder")
    }
}

pub type tr_sys_dir_t = *mut c_void;
pub const TR_BAD_SYS_DIR: tr_sys_dir_t = std::ptr::null_mut();

pub fn tr_sys_dir_open(path: &[u8], error: Option<&mut tr_error>) -> tr_sys_dir_t {
    unimplemented!("forward stub: tr_sys_dir_open")
}
pub fn tr_sys_dir_read_name(handle: tr_sys_dir_t, error: Option<&mut tr_error>) -> *const c_char {
    unimplemented!("forward stub: tr_sys_dir_read_name")
}
pub fn tr_sys_dir_close(handle: tr_sys_dir_t, error: Option<&mut tr_error>) -> bool {
    unimplemented!("forward stub: tr_sys_dir_close")
}
pub fn tr_sys_dir_create_temp(path_template: *mut c_char, error: Option<&mut tr_error>) -> bool {
    unimplemented!("forward stub: tr_sys_dir_create_temp")
}
pub fn tr_sys_path_native_separators(path: *mut c_char) -> *mut c_char {
    unimplemented!("forward stub: tr_sys_path_native_separators")
}
pub fn tr_sys_dir_get_current(error: Option<&mut tr_error>) -> Vec<u8> {
    unimplemented!("forward stub: tr_sys_dir_get_current")
}
pub fn tr_sys_path_remove(path: *const c_char, error: Option<&mut tr_error>) -> bool {
    unimplemented!("forward stub: tr_sys_path_remove")
}
