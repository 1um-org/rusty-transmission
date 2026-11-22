use crate::*;
//@ upstream: libtransmission/inout.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #ifndef __TRANSMISSION__
// [no-equivalent: include restriction]
//| #error only libtransmission should #include this header.
// [no-equivalent: include restriction]
//| #endif
// [no-equivalent: include restriction]
//|
//| #include <cstddef> // size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint> // uint8_t, uint32_t
// [no-equivalent: #include of C/C++ standard library]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/block-info.h"
use crate::block_info::*;
//|
//| struct tr_torrent;
// [no-equivalent: forward declaration]
//|
//| /**
//|  * @addtogroup file_io File IO
//|  * @{
//|  */
//|
//| /**
//|  * Reads the block specified by the piece index, offset, and length.
//|  * @return 0 on success, or an errno value on failure.
//|  */
//| [[nodiscard]] int tr_ioRead(tr_torrent const& tor, tr_block_info::Location const& loc, size_t len, uint8_t* setme);
// [no-equivalent: declaration; definition in source section]
//|
//| /**
//|  * Writes the block specified by the piece index, offset, and length.
//|  * @return 0 on success, or an errno value on failure.
//|  */
//| [[nodiscard]] int tr_ioWrite(tr_torrent& tor, tr_block_info::Location const& loc, size_t len, uint8_t const* writeme);
// [no-equivalent: declaration; definition in source section]
//|
//| /**
//|  * @brief Test to see if the piece matches its metainfo's SHA1 checksum.
//|  */
//| [[nodiscard]] bool tr_ioTestPiece(tr_torrent const& tor, tr_piece_index_t piece);
// [no-equivalent: declaration; definition in source section]
//|
//| /* @} */

//@ upstream: libtransmission/inout.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cerrno>
// [no-equivalent: #include of C/C++ standard library]
use libc;
//| #include <cstddef>
// [no-equivalent: #include of C/C++ standard library]
use std::ffi::c_void;
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #include "libtransmission/transmission.h"
// [no-equivalent: already imported]
//|
//| #include "libtransmission/block-info.h" // tr_block_info
// [no-equivalent: already imported]
//| #include "libtransmission/crypto-utils.h"
use crate::crypto_utils::*;
//| #include "libtransmission/error.h"
use crate::error::*;
//| #include "libtransmission/file.h"
use crate::file::*;
//| #include "libtransmission/inout.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/session.h"
use crate::session::*;
//| #include "libtransmission/torrent.h"
use crate::torrent::*;
//| #include "libtransmission/torrent-files.h"
use crate::torrent_files::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-macros.h" // tr_sha1_digest_t
use crate::tr_macros::*;
//| #include "libtransmission/tr-strbuf.h" // tr_pathbuf
use crate::tr_strbuf::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
// [deviation: inout.003]
use crate::open_files::*;
// [deviation: inout.003]
use crate::file_piece_map::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| bool read_entire_buf(tr_sys_file_t const fd, uint64_t file_offset, uint8_t* buf, uint64_t buflen, tr_error& error)
//| {
// [deviation: inout.011]
fn read_entire_buf(fd: tr_sys_file_t, mut file_offset: u64, mut buf: &mut [u8], error: &mut tr_error) -> bool {
//|     while (buflen > 0U)
//|     {
while !buf.is_empty() {
//|         auto n_read = uint64_t{};
let mut n_read: u64 = 0;
//|
//|         if (!tr_sys_file_read_at(fd, buf, buflen, file_offset, &n_read, &error))
//|         {
if !tr_sys_file_read_at_slice(fd, buf, file_offset, Some(&mut n_read), Some(&mut *error)) {
//|             return false;
// [deviation: inout.007]
// [p6-fix: UB-inout-001] tr_sys_file_read_at returns false with no error at EOF (0 bytes read): the file is shorter than recorded
if !error.operator_bool() {
    error.set_from_errno(libc::EIO);
}
return false;
//|         }
}
//|
//|         buf += n_read;
buf = &mut std::mem::take(&mut buf)[n_read as usize..];
//|         buflen -= n_read;
//|         file_offset += n_read;
file_offset = file_offset.wrapping_add(n_read);
//|     }
}
//|
//|     return true;
return true;
//| }
}
//|
//| bool write_entire_buf(tr_sys_file_t const fd, uint64_t file_offset, uint8_t const* buf, uint64_t buflen, tr_error& error)
//| {
// [deviation: inout.011]
fn write_entire_buf(fd: tr_sys_file_t, mut file_offset: u64, mut buf: &[u8], error: &mut tr_error) -> bool {
//|     while (buflen > 0U)
//|     {
while !buf.is_empty() {
//|         auto n_written = uint64_t{};
let mut n_written: u64 = 0;
//|
//|         if (!tr_sys_file_write_at(fd, buf, buflen, file_offset, &n_written, &error))
//|         {
if !tr_sys_file_write_at(fd, buf, file_offset, Some(&mut n_written), Some(&mut *error)) {
//|             return false;
return false;
//|         }
}
// [deviation: inout.010]
// [p6-fix: BUG-36] a 0-byte write makes no progress: fail instead of looping forever
if n_written == 0 {
    error.set_from_errno(libc::EIO);
    return false;
}
//|
//|         buf += n_written;
buf = &buf[n_written as usize..];
//|         buflen -= n_written;
//|         file_offset += n_written;
file_offset = file_offset.wrapping_add(n_written);
//|     }
}
//|
//|     return true;
return true;
//| }
}
//|
//| [[nodiscard]] std::optional<tr_sys_file_t> get_fd(
//|     tr_session& session,
//|     tr_open_files& open_files,
//|     tr_torrent const& tor,
//|     bool const writable,
//|     tr_file_index_t const file_index,
//|     tr_error& error)
//| {
// [deviation: inout.011]
fn get_fd(session: &mut IoSession<'_>, tor: &tr_torrent, writable: bool, file_index: tr_file_index_t, error: &mut tr_error) -> Option<tr_sys_file_t> {
//|     auto const tor_id = tor.id();
let tor_id = tor.id();
//|
//|     // is the file already open in the fd pool?
//|     if (auto const fd = open_files.get(tor_id, file_index, writable); fd)
//|     {
// [deviation: inout.004]
{ let fd = session.open_files.get(tor_id, file_index, writable); if fd.is_some() {
//|         return fd;
return fd;
//|     }
} }
//|
// [deviation: inout.014]
let mut open_failed = false;
// [deviation: inout.014]
let mut err: i32 = libc::ENOENT;
//|     // does the file exist?
//|     auto const file_size = tor.file_size(file_index);
let file_size: u64 = tor.file_size(file_index);
//|     auto const prealloc = writable && tor.file_is_wanted(file_index) ? session.preallocationMode() :
//|                                                                        tr_open_files::Preallocation::None;
// [deviation: inout.004]
let prealloc = if writable && tor.file_is_wanted(file_index) { session.preallocation } else { tr_open_files__Preallocation::None };
//|     if (auto const found = tor.find_file(file_index); found)
//|     {
{ let found = tor.find_file(file_index); if found.is_some() {
//|         return open_files.get(tor_id, file_index, writable, found->filename(), prealloc, file_size);
// [deviation: inout.003]
// [deviation: inout.004]
// [deviation: inout.014]
// [upstream-bug: UB-inout-002]
// upstream returns the failed open as {} with `error` unset (the data is dropped, no local error); here it is an error, reported below
let fd = session.open_files.get__2(tor_id, file_index, writable, found.as_ref().unwrap().filename().sv(), prealloc, file_size);
if fd.is_some() { return fd; }
open_failed = true;
err = errno();
if err == 0 { err = libc::EIO; }
//|     }
} }
//|
//|     // do we want to create it?
//|     auto err = ENOENT;
//|     if (writable)
//|     {
if writable && !open_failed {
//|         auto const base = tor.current_dir();
let base = tor.current_dir();
//|         auto const suffix = session.isIncompleteFileNamingEnabled() ? tr_torrent_files::PartialFileSuffix : ""sv;
// [deviation: inout.004]
let suffix: &[u8] = if session.incomplete_naming { tr_torrent_files::PartialFileSuffix } else { sv!("") };
//|         auto const filename = tr_pathbuf{ base, '/', tor.file_subpath(file_index), suffix };
// [deviation: inout.003]
let filename = tr_pathbuf::from_parts(&[&base.sv(), b"/", &tor.file_subpath(file_index).as_slice(), &suffix]);
//|         if (auto const fd = open_files.get(tor_id, file_index, writable, filename, prealloc, file_size); fd)
//|         {
// [deviation: inout.003]
// [deviation: inout.004]
{ let fd = session.open_files.get__2(tor_id, file_index, writable, filename.sv(), prealloc, file_size); if fd.is_some() {
//|             // make a note that we just created a file
//|             session.add_file_created();
// [deviation: inout.004]
session.stats.add_file_created();
//|             return fd;
return fd;
//|         }
} }
//|
//|         err = errno;
err = errno();
//|     }
}
//|
//|     error.set(
//|         err,
//|         fmt::format(
//|             fmt::runtime(_("Couldn't get '{path}': {error} ({error_code})")),
//|             fmt::arg("path", tor.file_subpath(file_index)),
//|             fmt::arg("error", tr_strerror(err)),
//|             fmt::arg("error_code", err)));
// [deviation: inout.001]
let mut strerr = tr_error::new();
// [deviation: inout.012]
strerr.set_from_errno(err);
error.set(err, shim::fmt_runtime(__!(b"Couldn't get '{path}': {error} ({error_code})"), &[("path", &B(tor.file_subpath(file_index))), ("error", &B(strerr.message())), ("error_code", &err)]));
//|     return {};
return None;
//| }
}
//|
//| void read_or_write_bytes(
//|     tr_session& session,
//|     tr_open_files& open_files,
//|     tr_torrent const& tor,
//|     bool const writable,
//|     tr_file_index_t const file_index,
//|     uint64_t const file_offset,
//|     uint8_t* const buf,
//|     uint64_t const buflen,
//|     tr_error& error)
//| {
/// The session state one read or write uses, borrowed field by field (RW-19b S2, item 26e): the fd pool and the stats
/// mutably, the two settings by value. No whole-session `&mut` is formed, so the IO can run under a caller's shared
/// borrow of another session field (the registry `torrents_` the Cache holds).
// [deviation: inout.011]
struct IoSession<'a> {
    open_files: &'a mut tr_open_files,
    preallocation: tr_open_files__Preallocation,
    incomplete_naming: bool,
    stats: &'a mut crate::stats::tr_stats,
}
/// The caller's buffer for one read or write: filled by a read, written out by a write.
// [deviation: inout.011]
enum PieceBuf<'a> {
    Read(&'a mut [u8]),
    Write(&'a [u8]),
}
impl<'a> PieceBuf<'a> {
    fn len(&self) -> usize {
        match self {
            PieceBuf::Read(b) => b.len(),
            PieceBuf::Write(b) => b.len(),
        }
    }
    fn split_at(self, mid: usize) -> (PieceBuf<'a>, PieceBuf<'a>) {
        match self {
            PieceBuf::Read(b) => { let (h, t) = b.split_at_mut(mid); (PieceBuf::Read(h), PieceBuf::Read(t)) }
            PieceBuf::Write(b) => { let (h, t) = b.split_at(mid); (PieceBuf::Write(h), PieceBuf::Write(t)) }
        }
    }
}
// [deviation: inout.011]
fn read_or_write_bytes(session: &mut IoSession<'_>, tor: &tr_torrent, file_index: tr_file_index_t, file_offset: u64, buf: PieceBuf<'_>, error: &mut tr_error) {
let buflen: u64 = buf.len() as u64;
let writable: bool = matches!(buf, PieceBuf::Write(_));
//|     TR_ASSERT(file_index < tor.file_count());
TR_ASSERT!(file_index < tor.file_count());
//|     auto const file_size = tor.file_size(file_index);
let file_size: u64 = tor.file_size(file_index);
//|     TR_ASSERT(file_size == 0U || file_offset < file_size);
TR_ASSERT!(file_size == 0 || file_offset < file_size);
//|     TR_ASSERT(file_offset + buflen <= file_size);
TR_ASSERT!(file_offset.checked_add(buflen).is_some_and(|end| end <= file_size));
//|     if (file_size == 0U)
//|     {
if file_size == 0 {
//|         return;
return;
//|     }
}
//|
//|     auto const fd = get_fd(session, open_files, tor, writable, file_index, error);
let fd = get_fd(session, tor, writable, file_index, error);
//|     if (!fd || error)
//|     {
if fd.is_none() || error.operator_bool() {
//|         return;
return;
//|     }
}
//|
//|     auto fmtstr = ""sv;
let mut fmtstr: &[u8] = sv!("");
//|     if (writable)
//|     {
if writable {
//|         fmtstr = _("Couldn't save '{path}': {error} ({error_code})");
fmtstr = __!(b"Couldn't save '{path}': {error} ({error_code})");
//|         write_entire_buf(*fd, file_offset, buf, buflen, error);
// [upstream-bug: UB-inout-001]
if let PieceBuf::Write(b) = buf { write_entire_buf(fd.unwrap(), file_offset, b, error); }
//|     }
//|     else
//|     {
} else {
//|         fmtstr = _("Couldn't read '{path}': {error} ({error_code})");
fmtstr = __!(b"Couldn't read '{path}': {error} ({error_code})");
//|         read_entire_buf(*fd, file_offset, buf, buflen, error);
// [upstream-bug: UB-inout-001]
if let PieceBuf::Read(b) = buf { read_entire_buf(fd.unwrap(), file_offset, b, error); }
//|     }
}
//|
//|     if (error)
//|     {
if error.operator_bool() {
//|         tr_logAddErrorTor(
//|             &tor,
//|             fmt::format(
//|                 fmt::runtime(fmtstr),
//|                 fmt::arg("path", tor.file_subpath(file_index)),
//|                 fmt::arg("error", error.message()),
//|                 fmt::arg("error_code", error.code())));
// [deviation: inout.002]
tr_logAddErrorTor!(tor, shim::fmt_runtime(fmtstr, &[("path", &B(tor.file_subpath(file_index))), ("error", &B(error.message())), ("error_code", &error.code())]));
//|     }
}
//| }
}
//|
//| void read_or_write_piece(
//|     tr_torrent const& tor,
//|     bool const writable,
//|     tr_block_info::Location const loc,
//|     uint8_t* buf,
//|     uint64_t buflen,
//|     tr_error& error)
//| {
// [deviation: inout.011]
fn read_or_write_piece(tor: &tr_torrent, loc: tr_block_info__Location, mut buf: PieceBuf<'_>, error: &mut tr_error) {
//|     if (loc.piece >= tor.piece_count())
//|     {
if loc.piece >= tor.piece_count() {
//|         error.set_from_errno(EINVAL);
error.set_from_errno(libc::EINVAL);
//|         return;
return;
//|     }
}
//|
//|     auto [file_index, file_offset] = tor.file_offset(loc);
// [gap: structured binding over a struct (file_offset_t); fields bound by name]
let tr_file_piece_map__file_offset_t { index: mut file_index, offset: mut file_offset } = tor.file_offset(loc);
//|     auto& session = *tor.session;
// [deviation: inout.008]
let s: *mut tr_session = tor.session;
// SAFETY: tor.session is the live session that owns this torrent, as upstream; this is the only place it is dereferenced. Only the fields the IO uses are borrowed (the fd pool and the stats `&mut`, two settings read), never the whole session, so a caller's shared borrow of another field (the Cache's `&tr_torrents`) stays valid. The torrent is reached through `tor`, not through the session.
let mut io = unsafe { IoSession { open_files: &mut (*s).open_files_, preallocation: (*s).settings_.preallocation_mode, incomplete_naming: (*s).settings_.is_incomplete_file_naming_enabled, stats: &mut (*s).session_stats_ } };
let session = &mut io;
//|     auto& open_files = session.openFiles();
//|     while (buflen != 0U && !error)
//|     {
while buf.len() != 0 && !error.operator_bool() {
//|         auto const bytes_this_pass = std::min(buflen, tor.file_size(file_index) - file_offset);
let bytes_this_pass: u64 = std::cmp::min(buf.len() as u64, tor.file_size(file_index).wrapping_sub(file_offset));
//|         read_or_write_bytes(session, open_files, tor, writable, file_index, file_offset, buf, bytes_this_pass, error);
// [deviation: inout.003]
let (head, tail) = buf.split_at(bytes_this_pass as usize);
read_or_write_bytes(session, tor, file_index, file_offset, head, error);
buf = tail;
//|         if (buf != nullptr)
//|         {
//|             buf += bytes_this_pass;
//|         }
//|         buflen -= bytes_this_pass;
//|         ++file_index;
file_index = file_index.wrapping_add(1);
//|         file_offset = 0U;
file_offset = 0;
//|     }
}
//| }
}
//|
//| std::optional<tr_sha1_digest_t> recalculate_hash(tr_torrent const& tor, tr_piece_index_t const piece)
//| {
fn recalculate_hash(tor: &tr_torrent, piece: tr_piece_index_t) -> Option<tr_sha1_digest_t> {
//|     TR_ASSERT(piece < tor.piece_count());
TR_ASSERT!(piece < tor.piece_count());
//|
//|     auto sha = tr_sha1{};
let mut sha = tr_sha1::new();
//|     auto buffer = std::array<uint8_t, tr_block_info::BlockSize>{};
let mut buffer: [u8; tr_block_info::BlockSize as usize] = [0; tr_block_info::BlockSize as usize];
//|
//|     auto& cache = tor.session->cache;
// [deviation: inout.005]
//|     auto const [begin_byte, end_byte] = tor.block_info().byte_span_for_piece(piece);
// [gap: structured binding over a struct (tr_byte_span_t); fields bound by name]
let tr_byte_span_t { begin: begin_byte, end: end_byte } = tor.block_info().byte_span_for_piece(piece);
//|     auto const [begin_block, end_block] = tor.block_span_for_piece(piece);
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
let tr_block_span_t { begin: begin_block, end: end_block } = tor.block_span_for_piece(piece);
//|     [[maybe_unused]] auto n_bytes_checked = size_t{};
let mut n_bytes_checked: usize = 0;
//|     for (auto block = begin_block; block < end_block; ++block)
//|     {
{ let mut block: tr_block_index_t = begin_block; while block < end_block {
//|         auto const block_loc = tor.block_loc(block);
let block_loc = tor.block_loc(block);
//|         auto const block_len = tor.block_size(block);
let block_len: u32 = tor.block_size(block);
//|         if (auto const success = cache->read_block(tor, block_loc, block_len, std::data(buffer)) == 0; !success)
//|         {
// [deviation: cache.005]
// RW-19b S8a: the session's read entry (place borrows of the Cache and the registry per block; a verify read never flushes, G25v)
{ let success = tr_session::cache_read(tor.session, tor, &block_loc, &mut buffer[..block_len as usize]) == 0; if !success {
//|             return {};
return None;
//|         }
} }
//|
//|         auto begin = std::data(buffer);
// [deviation: inout.009]
let mut begin: usize = 0;
//|         auto end = begin + block_len;
let mut end: usize = begin.wrapping_add(block_len as usize);
//|
//|         // handle edge case where blocks aren't on piece boundaries:
//|         if (block == begin_block) // `block` may begin before `piece` does
//|         {
if block == begin_block {
//|             begin += (begin_byte - block_loc.byte);
begin = begin.wrapping_add(begin_byte.wrapping_sub(block_loc.byte) as usize);
//|         }
}
//|         if (block + 1U == end_block) // `block` may end after `piece` does
//|         {
if block.wrapping_add(1) == end_block {
//|             end -= (block_loc.byte + block_len - end_byte);
end = end.wrapping_sub(block_loc.byte.wrapping_add(block_len as u64).wrapping_sub(end_byte) as usize);
//|         }
}
//|
//|         sha.add(begin, end - begin);
sha.add_slice(&buffer[begin..end]);
//|         n_bytes_checked += (end - begin);
n_bytes_checked = n_bytes_checked.wrapping_add(end.wrapping_sub(begin));
//|     }
block = block.wrapping_add(1); } }
//|
//|     TR_ASSERT(tor.piece_size(piece) == n_bytes_checked);
TR_ASSERT!(tor.piece_size__2(piece) as usize == n_bytes_checked);
//|     return sha.finish();
return Some(sha.finish());
//| }
}
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| int tr_ioRead(tr_torrent const& tor, tr_block_info::Location const& loc, size_t const len, uint8_t* const setme)
//| {
pub fn tr_ioRead(tor: &tr_torrent, loc: &tr_block_info__Location, setme: &mut [u8]) -> i32 {
//|     auto error = tr_error{};
let mut error = tr_error::new();
//|     read_or_write_piece(tor, false /*writable*/, loc, setme, len, error);
// the buffer is a slice (its length is `len`)
read_or_write_piece(tor, loc.clone(), PieceBuf::Read(setme), &mut error);
//|     return error.code();
return error.code();
//| }
}
//|
//| int tr_ioWrite(tr_torrent& tor, tr_block_info::Location const& loc, size_t const len, uint8_t const* const writeme)
//| {
/// # Safety
/// `tor` is non-null and points at a live torrent with no reference to it live across the call: a failed write stops the
/// torrent (`tr_torrentStop`, inline on the session thread), which writes it through the session's table.
// SAFETY: the caller upholds the `# Safety` contract above (RW-19b S8a, item 28)
pub unsafe fn tr_ioWrite(tor: *mut tr_torrent, loc: &tr_block_info__Location, writeme: &[u8]) -> i32 {
// SAFETY: `tor` is live and unreferenced (the `# Safety` contract); each reborrow below ends with its statement, so none is live across tr_torrentStop, which gets the raw pointer
let code = unsafe {
//|     auto error = tr_error{};
//|     read_or_write_piece(tor, true /*writable*/, loc, const_cast<uint8_t*>(writeme), len, error);
// [deviation: inout.013]
let error = tr_ioWrite_io(&*tor, loc, writeme);
//|
//|     // if IO failed, set torrent's error if not already set
//|     if (error && tor.error().error_type() != TR_STAT_LOCAL_ERROR)
//|     {
//|         tor.error().set_local_error(error.message());
//|         tr_torrentStop(&tor);
//|     }
// [deviation: inout.013]
if tr_ioWrite_failed(&mut *tor, &error) {
    crate::torrent::tr_torrentStop(tor);
}
//|
//|     return error.code();
error.code()
};
return code;
//| }
}

/// tr_ioWrite's IO step: writes `writeme` at `loc` through a shared reference to the torrent and returns the error.
// [deviation: inout.013]
pub(crate) fn tr_ioWrite_io(tor: &tr_torrent, loc: &tr_block_info__Location, writeme: &[u8]) -> tr_error {
    let mut error = tr_error::new();
    // the buffer is a slice (its length is `len`)
    read_or_write_piece(tor, loc.clone(), PieceBuf::Write(writeme), &mut error);
    error
}

/// tr_ioWrite's error step, first part: on a failed write, sets the torrent's local error if not already set and
/// returns true; the caller then runs `tr_torrentStop` on its raw pointer once this `&mut` has ended (RW-19b S8a).
// [deviation: inout.013]
pub(crate) fn tr_ioWrite_failed(tor: &mut tr_torrent, error: &tr_error) -> bool {
    if error.operator_bool() && tor.error().error_type() != TR_STAT_LOCAL_ERROR {
        tor.error().set_local_error(error.message());
        return true;
    }
    false
}
//|
//| bool tr_ioTestPiece(tr_torrent const& tor, tr_piece_index_t const piece)
//| {
pub fn tr_ioTestPiece(tor: &tr_torrent, piece: tr_piece_index_t) -> bool {
//|     auto const hash = recalculate_hash(tor, piece);
let hash = recalculate_hash(tor, piece);
//|     return hash && *hash == tor.piece_hash(piece);
// [deviation: inout.003]
return hash.is_some() && hash.unwrap() == *tor.piece_hash(piece);
//| }
}

// P6 U-C: regression test for UB-inout-001. Not translated.
#[cfg(test)]
mod p6_uc_tests {
    use super::*;
    use crate::shim::gtest::*;
    use crate::tests::test_fixtures::*;

    pub type P6UcInoutTest = SessionTest;

    // A data file shorter than recorded (truncated outside the daemon) must make tr_ioRead report an error
    // instead of succeeding with stale buffer contents.
    TEST_F!(P6UcInoutTest, truncated_file_read_reports_error, |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
        this.blockingTorrentVerify(tor);
        // SAFETY: tor is the live torrent returned by zeroTorrentInit above.
        let tor_ref = unsafe { &*tor };
        let loc = tor_ref.block_loc(0);
        let mut buf = vec![0xAAu8; 16384];
        // intact file: the read succeeds
        EXPECT_EQ!(0, tr_ioRead(tor_ref, &loc, &mut buf));

        // truncate file 0 (1 MiB of zeroes) to half of the first block, behind the daemon's back
        let path = String::from_utf8(tr_torrentFindFile(tor_ref, 0)).unwrap();

        std::fs::OpenOptions::new().write(true).open(&path).unwrap().set_len(8192).unwrap();
        let mut buf = vec![0xAAu8; 16384];
        EXPECT_NE!(0, tr_ioRead(tor_ref, &loc, &mut buf));
    });
}
