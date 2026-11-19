use crate::*;
//@ upstream: libtransmission/torrent-metainfo.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <cstdint> // uint32_t, uint64_t
// [no-equivalent: #include of C++ standard library]
//| #include <ctime>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/block-info.h"
use crate::block_info::*;
//| #include "libtransmission/magnet-metainfo.h"
use crate::magnet_metainfo::*;
//| #include "libtransmission/torrent-files.h"
use crate::torrent_files::*;
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
//|
//| struct tr_error;
// [no-equivalent: forward declaration]
//|
//| struct tr_torrent_metainfo : public tr_magnet_metainfo
//| {
//| public:
// [no-equivalent: access specifier]
//|     [[nodiscard]] TR_CONSTEXPR20 auto empty() const noexcept
//|     {
impl tr_torrent_metainfo {
    pub fn empty(&self) -> bool {
//|         return std::empty(files_);
        return self.files_.empty();
//|     }
    }
}
//|
//|     bool parse_benc(std::string_view benc, tr_error* error = nullptr);
// [no-equivalent: declaration; definition in source section]
//|
//|     // Helper function wrapper around parseBenc().
//|     // If you're looping through several files, passing in a non-nullptr
//|     // `contents` can reduce the number of memory allocations needed to
//|     // load multiple files.
//|     bool parse_torrent_file(std::string_view benc_filename, std::vector<char>* contents = nullptr, tr_error* error = nullptr);
// [no-equivalent: declaration; definition in source section]
//|
//|     // FILES
//|
//|     [[nodiscard]] constexpr auto const& files() const noexcept
//|     {
impl tr_torrent_metainfo {
    pub fn files(&self) -> &tr_torrent_files {
//|         return files_;
        return &self.files_;
//|     }
    }
}
//|     [[nodiscard]] TR_CONSTEXPR20 auto file_count() const noexcept
//|     {
impl tr_torrent_metainfo {
    pub fn file_count(&self) -> usize {
//|         return files().file_count();
        return self.files().file_count();
//|     }
    }
}
//|     [[nodiscard]] TR_CONSTEXPR20 auto file_size(tr_file_index_t i) const
//|     {
impl tr_torrent_metainfo {
    pub fn file_size(&self, i: tr_file_index_t) -> u64 {
//|         return files().file_size(i);
        return self.files().file_size(i);
//|     }
    }
}
//|     [[nodiscard]] TR_CONSTEXPR20 auto const& file_subpath(tr_file_index_t i) const
//|     {
impl tr_torrent_metainfo {
    pub fn file_subpath(&self, i: tr_file_index_t) -> &Vec<u8> {
//|         return files().path(i);
        return self.files().path(i);
//|     }
    }
}
//|
//|     void set_file_subpath(tr_file_index_t i, std::string_view subpath)
//|     {
impl tr_torrent_metainfo {
    pub fn set_file_subpath(&mut self, i: tr_file_index_t, subpath: &[u8]) {
//|         files_.set_path(i, subpath);
        self.files_.set_path(i, subpath);
//|     }
    }
}
//|
//|     /// BLOCK INFO
//|
//|     [[nodiscard]] constexpr auto const& block_info() const noexcept
//|     {
impl tr_torrent_metainfo {
    pub fn block_info(&self) -> &tr_block_info {
//|         return block_info_;
        return &self.block_info_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto block_count() const noexcept
//|     {
impl tr_torrent_metainfo {
    pub fn block_count(&self) -> u32 {
//|         return block_info().block_count();
        return self.block_info().block_count();
//|     }
    }
}
//|     [[nodiscard]] constexpr auto byte_loc(uint64_t nth_byte) const noexcept
//|     {
impl tr_torrent_metainfo {
    pub fn byte_loc(&self, nth_byte: u64) -> tr_block_info__Location {
//|         return block_info().byte_loc(nth_byte);
        return self.block_info().byte_loc(nth_byte);
//|     }
    }
}
//|     [[nodiscard]] constexpr auto block_loc(tr_block_index_t block) const noexcept
//|     {
impl tr_torrent_metainfo {
    pub fn block_loc(&self, block: tr_block_index_t) -> tr_block_info__Location {
//|         return block_info().block_loc(block);
        return self.block_info().block_loc(block);
//|     }
    }
}
//|     [[nodiscard]] constexpr auto block_last_loc(tr_block_index_t block) const noexcept
//|     {
impl tr_torrent_metainfo {
    pub fn block_last_loc(&self, block: tr_block_index_t) -> tr_block_info__Location {
//|         return block_info().block_last_loc(block);
        return self.block_info().block_last_loc(block);
//|     }
    }
}
//|     [[nodiscard]] constexpr auto piece_loc(tr_piece_index_t piece, uint32_t offset = 0, uint32_t length = 0) const noexcept
//|     {
impl tr_torrent_metainfo {
    pub fn piece_loc(&self, piece: tr_piece_index_t, offset: u32, length: u32) -> tr_block_info__Location {
//|         return block_info().piece_loc(piece, offset, length);
        return self.block_info().piece_loc(piece, offset, length);
//|     }
    }
}
//|     [[nodiscard]] constexpr auto block_size(tr_block_index_t block) const noexcept
//|     {
impl tr_torrent_metainfo {
    pub fn block_size(&self, block: tr_block_index_t) -> u32 {
//|         return block_info().block_size(block);
        return self.block_info().block_size(block);
//|     }
    }
}
//|     [[nodiscard]] constexpr auto block_span_for_piece(tr_piece_index_t piece) const noexcept
//|     {
impl tr_torrent_metainfo {
    pub fn block_span_for_piece(&self, piece: tr_piece_index_t) -> tr_block_span_t {
//|         return block_info().block_span_for_piece(piece);
        return self.block_info().block_span_for_piece(piece);
//|     }
    }
}
//|     [[nodiscard]] constexpr auto piece_count() const noexcept
//|     {
impl tr_torrent_metainfo {
    pub fn piece_count(&self) -> u32 {
//|         return block_info().piece_count();
        return self.block_info().piece_count();
//|     }
    }
}
//|     [[nodiscard]] constexpr auto piece_size() const noexcept
//|     {
impl tr_torrent_metainfo {
    pub fn piece_size(&self) -> u32 {
//|         return block_info().piece_size();
        return self.block_info().piece_size();
//|     }
    }
}
//|     [[nodiscard]] constexpr auto piece_size(tr_piece_index_t piece) const noexcept
//|     {
impl tr_torrent_metainfo {
    pub fn piece_size__2(&self, piece: tr_piece_index_t) -> u32 {
//|         return block_info().piece_size(piece);
        return self.block_info().piece_size__2(piece);
//|     }
    }
}
//|     [[nodiscard]] constexpr auto total_size() const noexcept
//|     {
impl tr_torrent_metainfo {
    pub fn total_size(&self) -> u64 {
//|         return block_info().total_size();
        return self.block_info().total_size();
//|     }
    }
}
//|
//|     // OTHER PROPERTIES
//|
//|     [[nodiscard]] constexpr auto const& comment() const noexcept
//|     {
impl tr_torrent_metainfo {
    pub fn comment(&self) -> &Vec<u8> {
//|         return comment_;
        return &self.comment_;
//|     }
    }
}
//|     [[nodiscard]] constexpr auto const& creator() const noexcept
//|     {
impl tr_torrent_metainfo {
    pub fn creator(&self) -> &Vec<u8> {
//|         return creator_;
        return &self.creator_;
//|     }
    }
}
//|     [[nodiscard]] constexpr auto const& source() const noexcept
//|     {
impl tr_torrent_metainfo {
    pub fn source(&self) -> &Vec<u8> {
//|         return source_;
        return &self.source_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto is_private() const noexcept
//|     {
impl tr_torrent_metainfo {
    pub fn is_private(&self) -> bool {
//|         return is_private_;
        return self.is_private_;
//|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 tr_sha1_digest_t const& piece_hash(tr_piece_index_t piece) const
//|     {
impl tr_torrent_metainfo {
    pub fn piece_hash(&self, piece: tr_piece_index_t) -> &tr_sha1_digest_t {
//|         return pieces_[piece];
        return &self.pieces_[piece as usize];
//|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 bool has_v1_metadata() const noexcept
//|     {
impl tr_torrent_metainfo {
    pub fn has_v1_metadata(&self) -> bool {
//|         // need 'pieces' field and 'files' or 'length'
//|         // TODO check for 'files' or 'length'
//|         return !std::empty(pieces_);
        return !self.pieces_.is_empty();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool has_v2_metadata() const noexcept
//|     {
impl tr_torrent_metainfo {
    pub fn has_v2_metadata(&self) -> bool {
//|         return is_v2_;
        return self.is_v2_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& date_created() const noexcept
//|     {
impl tr_torrent_metainfo {
    pub fn date_created(&self) -> &i64 {
//|         return date_created_;
        return &self.date_created_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto info_dict_size() const noexcept
//|     {
impl tr_torrent_metainfo {
    pub fn info_dict_size(&self) -> u64 {
//|         return info_dict_size_;
        return self.info_dict_size_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto info_dict_offset() const noexcept
//|     {
impl tr_torrent_metainfo {
    pub fn info_dict_offset(&self) -> u64 {
//|         return info_dict_offset_;
        return self.info_dict_offset_;
//|     }
    }
}
//|
//|     // UTILS
//|
//|     [[nodiscard]] auto torrent_file(std::string_view torrent_dir = {}) const
//|     {
impl tr_torrent_metainfo {
    pub fn torrent_file(&self, torrent_dir: &[u8]) -> Vec<u8> {
//|         return make_filename(torrent_dir, name(), info_hash_string(), BasenameFormat::Hash, ".torrent");
        return tr_torrent_metainfo::make_filename(torrent_dir, self.base.name(), self.base.info_hash_string().operator_string_view(), tr_torrent_metainfo__BasenameFormat::Hash, b".torrent");
//|     }
    }
}
//|
//|     [[nodiscard]] auto magnet_file(std::string_view torrent_dir = {}) const
//|     {
impl tr_torrent_metainfo {
    pub fn magnet_file(&self, torrent_dir: &[u8]) -> Vec<u8> {
//|         return make_filename(torrent_dir, name(), info_hash_string(), BasenameFormat::Hash, ".magnet");
        return tr_torrent_metainfo::make_filename(torrent_dir, self.base.name(), self.base.info_hash_string().operator_string_view(), tr_torrent_metainfo__BasenameFormat::Hash, b".magnet");
//|     }
    }
}
//|
//|     [[nodiscard]] auto resume_file(std::string_view resume_dir = {}) const
//|     {
impl tr_torrent_metainfo {
    pub fn resume_file(&self, resume_dir: &[u8]) -> Vec<u8> {
//|         return make_filename(resume_dir, name(), info_hash_string(), BasenameFormat::Hash, ".resume");
        return tr_torrent_metainfo::make_filename(resume_dir, self.base.name(), self.base.info_hash_string().operator_string_view(), tr_torrent_metainfo__BasenameFormat::Hash, b".resume");
//|     }
    }
}
//|
//|     static bool migrate_file(
//|         std::string_view dirname,
//|         std::string_view name,
//|         std::string_view info_hash_string,
//|         std::string_view suffix);
// [no-equivalent: declaration; definition in source section]
//|
//|     static void remove_file(
//|         std::string_view dirname,
//|         std::string_view name,
//|         std::string_view info_hash_string,
//|         std::string_view suffix);
// [no-equivalent: declaration; definition in source section]
//|
//| private:
// [no-equivalent: access specifier]
//|     friend struct MetainfoHandler;
// [no-equivalent: friend]
//|     static bool parse_impl(tr_torrent_metainfo& setme, std::string_view benc, tr_error* error);
// [no-equivalent: declaration never defined upstream]
//|     static std::string fix_webseed_url(tr_torrent_metainfo const& tm, std::string_view url);
// [no-equivalent: declaration; definition in source section]
//|
//|     enum class BasenameFormat : uint8_t
//|     {
//|         Hash,
//|         NameAndPartialHash
//|     };
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub enum tr_torrent_metainfo__BasenameFormat {
    #[default]
    Hash = 0,
    NameAndPartialHash = 1,
}
//|
//|     [[nodiscard]] static std::string make_filename(
//|         std::string_view dirname,
//|         std::string_view name,
//|         std::string_view info_hash_string,
//|         BasenameFormat format,
//|         std::string_view suffix);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] auto make_filename(std::string_view dirname, BasenameFormat format, std::string_view suffix) const
//|     {
impl tr_torrent_metainfo {
    fn make_filename__2(&self, dirname: &[u8], format: tr_torrent_metainfo__BasenameFormat, suffix: &[u8]) -> Vec<u8> {
//|         return make_filename(dirname, name(), info_hash_string(), format, suffix);
        return tr_torrent_metainfo::make_filename(dirname, self.base.name(), self.base.info_hash_string().operator_string_view(), format, suffix);
//|     }
    }
}
//|
//|     tr_block_info block_info_ = tr_block_info{ 0, 0 };
// [no-equivalent: field; see struct tr_torrent_metainfo below]
//|
//|     tr_torrent_files files_;
// [no-equivalent: field; see struct tr_torrent_metainfo below]
//|
//|     std::vector<tr_sha1_digest_t> pieces_;
// [no-equivalent: field; see struct tr_torrent_metainfo below]
//|
//|     std::string comment_;
// [no-equivalent: field; see struct tr_torrent_metainfo below]
//|     std::string creator_;
// [no-equivalent: field; see struct tr_torrent_metainfo below]
//|     std::string source_;
// [no-equivalent: field; see struct tr_torrent_metainfo below]
//|
//|     time_t date_created_ = 0;
// [no-equivalent: field; see struct tr_torrent_metainfo below]
//|
//|     // Offset + size of the bencoded info dict subset of the bencoded data.
//|     // Used when loading pieces of it to sent to magnet peers.
//|     // See https://www.bittorrent.org/beps/bep_0009.html
//|     uint64_t info_dict_size_ = 0;
// [no-equivalent: field; see struct tr_torrent_metainfo below]
//|     uint64_t info_dict_offset_ = 0;
// [no-equivalent: field; see struct tr_torrent_metainfo below]
//|
//|     bool has_magnet_info_hash_ = false;
// [no-equivalent: field; see struct tr_torrent_metainfo below]
//|     bool is_private_ = false;
// [no-equivalent: field; see struct tr_torrent_metainfo below]
//|     bool is_v2_ = false;
// [no-equivalent: field; see struct tr_torrent_metainfo below]
//| };
#[derive(Clone)]
pub struct tr_torrent_metainfo {
    pub base: tr_magnet_metainfo,
    pub(crate) block_info_: tr_block_info,
    pub(crate) files_: tr_torrent_files,
    pub(crate) pieces_: Vec<tr_sha1_digest_t>,
    pub(crate) comment_: Vec<u8>,
    pub(crate) creator_: Vec<u8>,
    pub(crate) source_: Vec<u8>,
    pub(crate) date_created_: i64,
    pub(crate) info_dict_size_: u64,
    pub(crate) info_dict_offset_: u64,
    pub(crate) has_magnet_info_hash_: bool,
    pub(crate) is_private_: bool,
    pub(crate) is_v2_: bool,
}
impl tr_torrent_metainfo {
    pub fn new() -> Self {
        Self {
            base: tr_magnet_metainfo::new(),
            block_info_: tr_block_info::new__2(0, 0),
            files_: tr_torrent_files::new(),
            pieces_: Vec::new(),
            comment_: Vec::new(),
            creator_: Vec::new(),
            source_: Vec::new(),
            date_created_: 0,
            info_dict_size_: 0,
            info_dict_offset_: 0,
            has_magnet_info_hash_: false,
            is_private_: false,
            is_v2_: false,
        }
    }
}
impl Default for tr_torrent_metainfo {
    fn default() -> Self {
        Self::new()
    }
}

// rewritten-from: libtransmission/torrent-metainfo.cc (RW-07, B45; last-1to1 commit bd7484fe)
// The `//@ upstream:` marker of this section is dropped (PLAN.md section 4): the 1:1 text of the .cc part is `git show bd7484fe:crates/libtransmission/src/torrent_metainfo.rs`.
// (The marker keeps its plain-comment form here because line-check rejects a `//@ rewritten-from:` line in a file that still has the .h `//@ upstream:` section above.)
// [no-equivalent: #include of C++ standard library]
use libc;
// [no-equivalent: #include of C++ standard library]
// [no-equivalent: #include of C++ standard library]
// [no-equivalent: #include of C++ standard library]
// [no-equivalent: #include of C++ standard library]
// [no-equivalent: #include of C++ standard library]
// [no-equivalent: replaced library fmt]
use crate::shim::*;
use crate::transmission::*;
use crate::benc::*;
use crate::benc::benc;
use crate::crypto_utils::*;
use crate::error::*;
use crate::file::*;
use crate::log::*;
use crate::torrent_files::*;
// [no-equivalent: header of this module is in the same file]
use crate::tr_assert::*;
use crate::tr_macros::*;
use crate::tr_strbuf::*;
use crate::utils::*;
// [no-equivalent: using-directive]
impl tr_torrent_metainfo {
    fn fix_webseed_url(tm: &tr_torrent_metainfo, mut url: &[u8]) -> Vec<u8> {
        url = tr_strv_strip(url);
        if tm.file_count() > 1 && !url.is_empty() && *url.last().unwrap() != b'/' {
            return [url.to_vec(), vec![b'/']].concat();
        }
        return url.to_vec();
    }
}
// RW-07 (B45): `MetainfoHandler` rewritten. The 1:1 text of this module is retrievable at last-1to1 commit bd7484fe.
//
// The handler borrows the metainfo it fills (`tm`) instead of holding a raw pointer. The old 64 one-constant impl blocks and
// the if/else chains of `pathIs` calls are two const rule tables (`INT_RULES`, `STR_RULES`), each entry `(match, key path, action)`,
// first match wins in the table order (= the order of the old chains). Callbacks return `Result<(), tr_error>`: `Err(e)` with a
// set `e` is a failure with that message, an unset `e` is a failure without one (as the old `return false`); `adapt` hands it to the
// parser through the context.
const MAX_BENC_DEPTH: usize = 32;
type BasicHandler<'a> = benc::BasicHandler<'a, MAX_BENC_DEPTH>;
// The two-lifetime form of benc's `Handler__Context` (the context itself is renamed in benc.rs by a later unit).
type Context<'a, 'e> = benc::Handler__Context<'a, 'e>;

/// One element of a key path: `Some(name)` is a dict key, `None` is a list element.
type PathKey = Option<&'static [u8]>;
const fn k(name: &'static str) -> PathKey {
    Some(name.as_bytes())
}
/// A list element in a key path.
const ANY: PathKey = None;

#[derive(Clone, Copy)]
enum Match {
    /// The current path is exactly the rule's path.
    Is,
    /// The current path starts with the rule's path.
    Prefix,
    /// The current path starts with the rule's path and has exactly this depth.
    PrefixAtDepth(usize),
}

#[derive(Clone, Copy)]
struct Rule<A: Copy + 'static> {
    how: Match,
    path: &'static [PathKey],
    action: A,
}
impl<A: Copy + 'static> Rule<A> {
    const fn is(path: &'static [PathKey], action: A) -> Self {
        Self { how: Match::Is, path, action }
    }
    const fn prefix(path: &'static [PathKey], action: A) -> Self {
        Self { how: Match::Prefix, path, action }
    }
    const fn prefix_at(depth: usize, path: &'static [PathKey], action: A) -> Self {
        Self { how: Match::PrefixAtDepth(depth), path, action }
    }
}

#[derive(Clone, Copy)]
enum IntAction {
    CreationDate,
    Private,
    PieceLength,
    Length,
    MetaVersion,
    Ignore,
}

#[derive(Clone, Copy)]
enum StrAction {
    Comment,
    Creator,
    Source,
    Announce,
    AnnounceTiered,
    Webseed,
    Name,
    Pieces,
    MagnetName,
    MagnetInfoHash,
    Ignore,
}

const INT_RULES: &[Rule<IntAction>] = &[
    Rule::is(&[k("creation date")], IntAction::CreationDate),
    Rule::is(&[k("info"), k("creation date")], IntAction::CreationDate),
    Rule::is(&[k("info"), k("private")], IntAction::Private),
    Rule::is(&[k("piece length")], IntAction::PieceLength),
    Rule::is(&[k("info"), k("piece length")], IntAction::PieceLength),
    Rule::is(&[k("info"), k("length")], IntAction::Length),
    Rule::is(&[k("info"), k("meta version")], IntAction::MetaVersion),
    // known keys of other clients and tools whose integers are ignored
    Rule::is(&[k("duration")], IntAction::Ignore),
    Rule::is(&[k("encoded rate")], IntAction::Ignore),
    Rule::is(&[k("height")], IntAction::Ignore),
    Rule::is(&[k("info"), k("entropy")], IntAction::Ignore),
    Rule::is(&[k("info"), k("unique")], IntAction::Ignore),
    Rule::is(&[k("profiles"), k("height")], IntAction::Ignore),
    Rule::is(&[k("profiles"), k("width")], IntAction::Ignore),
    Rule::is(&[k("width")], IntAction::Ignore),
    Rule::prefix(&[k("azureus_properties")], IntAction::Ignore),
    Rule::prefix(&[k("info"), k("file-duration")], IntAction::Ignore),
    Rule::prefix(&[k("info"), k("file-media")], IntAction::Ignore),
    Rule::prefix(&[k("info"), k("profiles")], IntAction::Ignore),
    Rule::prefix(&[k("libtorrent_resume")], IntAction::Ignore),
    Rule::prefix(&[k("nodes")], IntAction::Ignore),
];

const STR_RULES: &[Rule<StrAction>] = &[
    Rule::is(&[k("comment")], StrAction::Comment),
    Rule::is(&[k("comment.utf-8")], StrAction::Comment),
    Rule::is(&[k("created by")], StrAction::Creator),
    Rule::is(&[k("created by.utf-8")], StrAction::Creator),
    Rule::is(&[k("source")], StrAction::Source),
    Rule::is(&[k("info"), k("source")], StrAction::Source),
    Rule::is(&[k("publisher")], StrAction::Source),
    Rule::is(&[k("info"), k("publisher")], StrAction::Source),
    Rule::is(&[k("publisher.utf-8")], StrAction::Source),
    Rule::is(&[k("info"), k("publisher.utf-8")], StrAction::Source),
    Rule::is(&[k("announce")], StrAction::Announce),
    // "encoding" was parsed and stored by the old handler but never used
    Rule::is(&[k("encoding")], StrAction::Ignore),
    Rule::is(&[k("url-list")], StrAction::Webseed),
    Rule::is(&[k("info"), k("name")], StrAction::Name),
    Rule::is(&[k("info"), k("name.utf-8")], StrAction::Name),
    Rule::is(&[k("info"), k("pieces")], StrAction::Pieces),
    Rule::prefix(&[k("piece layers")], StrAction::Ignore),
    Rule::prefix(&[k("announce-list")], StrAction::AnnounceTiered),
    Rule::prefix_at(2, &[k("httpseeds")], StrAction::Webseed),
    Rule::prefix_at(2, &[k("url-list")], StrAction::Webseed),
    Rule::is(&[k("magnet-info"), k("display-name")], StrAction::MagnetName),
    Rule::is(&[k("magnet-info"), k("info_hash")], StrAction::MagnetInfoHash),
    // known keys of other clients and tools whose strings are ignored
    Rule::is(&[k("checksum")], StrAction::Ignore),
    Rule::is(&[k("err_callback")], StrAction::Ignore),
    Rule::is(&[k("info"), k("cross_seed_entry")], StrAction::Ignore),
    Rule::is(&[k("info"), k("ed2k")], StrAction::Ignore),
    Rule::is(&[k("info"), k("entropy")], StrAction::Ignore),
    Rule::is(&[k("info"), k("md5sum")], StrAction::Ignore),
    Rule::is(&[k("info"), k("publisher-url")], StrAction::Ignore),
    Rule::is(&[k("info"), k("publisher-url.utf-8")], StrAction::Ignore),
    Rule::is(&[k("info"), k("sha1")], StrAction::Ignore),
    Rule::is(&[k("info"), k("unique")], StrAction::Ignore),
    Rule::is(&[k("info"), k("x_cross_seed")], StrAction::Ignore),
    Rule::is(&[k("locale")], StrAction::Ignore),
    Rule::is(&[k("log_callback")], StrAction::Ignore),
    Rule::is(&[k("publisher-url")], StrAction::Ignore),
    Rule::is(&[k("publisher-url.utf-8")], StrAction::Ignore),
    Rule::is(&[k("title")], StrAction::Ignore),
    Rule::is(&[k("uid")], StrAction::Ignore),
    Rule::prefix(&[k("azureus_private_properties")], StrAction::Ignore),
    Rule::prefix(&[k("azureus_properties")], StrAction::Ignore),
    Rule::prefix(&[k("info"), k("collections")], StrAction::Ignore),
    Rule::prefix(&[k("info"), k("file-duration")], StrAction::Ignore),
    Rule::prefix(&[k("info"), k("profiles")], StrAction::Ignore),
    Rule::prefix(&[k("libtorrent_resume")], StrAction::Ignore),
    Rule::prefix(&[k("magnet-info")], StrAction::Ignore),
    Rule::prefix(&[k("nodes")], StrAction::Ignore),
];

/// Strings of a v1 `files[]` entry that are ignored (`[info][files][<list element>][<key>]`).
const FILE_ENTRY_IGNORED_STR: &[&str] = &["crc32", "ed2k", "filehash", "md5", "md5sum", "mtime", "sha1"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    UsePath,
    FileTree,
    Files,
    FilesIgnored,
    PieceLayers,
}

/// An error with a message and code EINVAL.
fn einval(msg: Vec<u8>) -> tr_error {
    let mut e = tr_error::new();
    e.set(libc::EINVAL, msg);
    e
}

/// A failure without a message (the parse then fails with whatever the parser reports, as the old `return false`).
fn silent() -> tr_error {
    tr_error::new()
}

/// Hands a callback result to the parser: a set error goes into the context, any `Err` cancels the parse.
fn adapt(r: Result<(), tr_error>, context: &mut Context<'_, '_>) -> Result<(), benc::Cancel> {
    r.map_err(|e| {
        // first error wins, as before: an error that is already set is kept
        if e.operator_bool() && !context.error.operator_bool() {
            context.error.set(e.code(), e.message().to_vec());
        }
        benc::Cancel
    })
}

struct MetainfoHandler<'a> {
    base: BasicHandler<'a>,
    tm: &'a mut tr_torrent_metainfo,
    piece_size: u32,
    length: i64,
    /// Stream offsets of the info dict: `(begin, end)`; `end` is set when the dict is closed.
    info_span: Option<(usize, usize)>,
    tier: tr_tracker_tier_t,
    file_subpath: tr_pathbuf,
    file_length: i64,
    // [deviation: torrent_metainfo.014] safe running sum of the sizes passed to files_.add (equals files_.total_size())
    total_size: u64,
    state: State,
}

impl<'a> MetainfoHandler<'a> {
    fn new(tm: &'a mut tr_torrent_metainfo) -> Self {
        Self {
            base: BasicHandler::new(),
            tm,
            piece_size: 0,
            length: 0,
            info_span: None,
            tier: 0,
            file_subpath: tr_pathbuf::new(),
            file_length: 0,
            total_size: 0,
            state: State::UsePath,
        }
    }

    /// Whether the current key path matches `path` the way `how` says.
    fn path_matches(&self, how: Match, path: &[PathKey]) -> bool {
        let depth = self.base.depth();
        let depth_ok = match how {
            Match::Is => depth == path.len(),
            Match::Prefix => depth >= path.len(),
            Match::PrefixAtDepth(d) => depth == d && depth >= path.len(),
        };
        depth_ok && path.iter().enumerate().all(|(i, want)| self.base.key(i + 1) == *want)
    }

    fn path_is(&self, path: &[PathKey]) -> bool {
        self.path_matches(Match::Is, path)
    }

    fn find<A: Copy + 'static>(&self, rules: &'static [Rule<A>]) -> Option<A> {
        rules.iter().find(|r| self.path_matches(r.how, r.path)).map(|r| r.action)
    }

    fn start_dict(&mut self, context: &mut Context<'a, '_>) -> Result<(), tr_error> {
        // TODO Bittorrent v2. For now just parse and throw away.
        if self.state == State::FileTree {
            let Some(path_element) = self.base.currentKey() else { return Err(silent()) };
            if !self.file_subpath.empty() {
                self.file_subpath.operator_add_assign(&b'/');
            }
            tr_torrent_files::sanitize_subpath(&tr_strv_convert_utf8(path_element), &mut self.file_subpath, true);
        } else if self.path_is(&[k("info")]) {
            // [deviation: torrent_metainfo.012]
            // BENC-B6: the dict's stream offset borrows the input; no raw span.
            let begin = context.tokenSpan().0 as usize;
            self.info_span = Some((begin, begin));
            self.tm.info_dict_offset_ = begin as u64;
        } else if self.path_is(&[k("info"), k("file tree")]) {
            self.state = State::FileTree;
            self.file_subpath.clear();
            self.file_length = 0;
        } else if self.path_is(&[k("piece layers")]) {
            self.state = State::PieceLayers;
        }
        self.base.StartDict(context);
        Ok(())
    }

    fn end_dict(&mut self, context: &mut Context<'a, '_>) -> Result<(), tr_error> {
        self.base.EndDict(context);
        if self.path_is(&[k("info")]) {
            return self.finish_info_dict(context);
        }
        if self.base.depth() == 0 {
            // top
            return self.finish();
        }
        match self.state {
            State::FileTree => {
                // bittorrent v2 format: v2, ignore for today
                tr_logAddInfo!(b"'file tree' is ignored".to_vec());
                self.state = State::UsePath;
            }
            State::Files => {
                // bittorrent v1 format
                self.add_file()?;
                self.file_subpath.clear();
            }
            State::PieceLayers => self.state = State::UsePath,
            State::UsePath | State::FilesIgnored => {}
        }
        Ok(())
    }

    fn start_array(&mut self, context: &mut Context<'a, '_>) -> Result<(), tr_error> {
        if self.path_is(&[k("info"), k("files")]) {
            self.state = if self.tm.files_.empty() { State::Files } else { State::FilesIgnored };
            self.file_subpath.clear();
            self.file_length = 0;
        } else if self.path_matches(Match::Prefix, &[k("info"), k("files"), ANY, k("path.utf-8")]) {
            self.file_subpath.clear();
        }
        self.base.StartArray(context);
        Ok(())
    }

    fn end_array(&mut self, context: &mut Context<'a, '_>) -> Result<(), tr_error> {
        self.base.EndArray(context);
        if matches!(self.state, State::Files | State::FilesIgnored) && self.base.currentKey() == k("files") {
            self.state = State::UsePath;
            return Ok(());
        }
        if self.base.depth() == 2 && self.base.key(1) == k("announce-list") {
            self.tier = self.tier.wrapping_add(1);
        }
        Ok(())
    }

    fn on_int(&mut self, value: i64) -> Result<(), tr_error> {
        let mut unhandled = false;
        if self.state == State::FilesIgnored {
            // ignore
        } else if matches!(self.state, State::FileTree | State::Files) {
            if self.base.currentKey() == k("length") {
                // [deviation: torrent_metainfo.014] [p6-fix: A07-B1] reject a negative length instead of casting it to a huge u64
                if value < 0 {
                    return Err(einval(bformat!("invalid 'length': {}", value)));
                }
                self.file_length = value;
            }
            // [upstream-bug: UB-torrent_metainfo-003]
            else if self.path_is(&[k("info"), k("files"), ANY, k("mtime")]) {
                // ignore
            } else {
                unhandled = true;
            }
        } else {
            match self.find(INT_RULES) {
                Some(IntAction::CreationDate) => self.tm.date_created_ = value,
                Some(IntAction::Private) => self.tm.is_private_ = value != 0,
                Some(IntAction::PieceLength) => {
                    // [upstream-bug: UB-torrent_metainfo-002]
                    // [deviation: torrent_metainfo.013] [p6-fix: UB-torrent_metainfo-002] reject a value outside 1..=u32::MAX instead of truncating it to u32
                    if !(i64::from(tr_block_info::BlockSize)..=i64::from(u32::MAX)).contains(&value) { // [deviation: torrent_metainfo.015] [p6-fix: X-DEBUG-ASSERTS] piece length below one block is rejected here, so block_info never asserts
                        return Err(einval(bformat!("invalid 'piece length': {}", value)));
                    }
                    self.piece_size = value as u32;
                }
                Some(IntAction::Length) => {
                    // [deviation: torrent_metainfo.014] [p6-fix: A07-B1] reject a negative length instead of casting it to a huge u64
                    if value < 0 {
                        return Err(einval(bformat!("invalid 'length': {}", value)));
                    }
                    self.length = value;
                }
                Some(IntAction::MetaVersion) => self.tm.is_v2_ = value == 2,
                Some(IntAction::Ignore) => {}
                None => unhandled = true,
            }
        }
        if unhandled {
            // [deviation: torrent_metainfo.001]
            tr_logAddWarn!(bformat!("unexpected: path '{}', int '{}'", B(&self.base.path()), value));
        }
        Ok(())
    }

    fn on_string(&mut self, value: &[u8]) -> Result<(), tr_error> {
        let depth = self.base.depth();
        let current_key = self.base.currentKey();
        let mut unhandled = false;
        if self.state == State::FilesIgnored {
            // ignore
        } else if self.state == State::FileTree {
            if current_key != k("attr") && current_key != k("pieces root") {
                unhandled = true;
            }
        } else if self.state == State::Files {
            let parent = if depth > 1 { self.base.key(depth - 1) } else { None };
            if depth > 1 && (parent == k("path") || parent == k("path.utf-8")) {
                if !self.file_subpath.empty() {
                    self.file_subpath.operator_add_assign(&b'/');
                }
                tr_torrent_files::sanitize_subpath(&tr_strv_convert_utf8(value), &mut self.file_subpath, true);
            } else if current_key == k("attr") {
                // ignore
            }
            // [upstream-bug: UB-torrent_metainfo-003]
            else if !FILE_ENTRY_IGNORED_STR.iter().any(|name| self.path_is(&[k("info"), k("files"), ANY, k(name)])) {
                unhandled = true;
            }
        } else {
            match self.find(STR_RULES) {
                Some(StrAction::Comment) => self.tm.comment_ = tr_strv_convert_utf8(value),
                Some(StrAction::Creator) => self.tm.creator_ = tr_strv_convert_utf8(value),
                Some(StrAction::Source) => self.tm.source_ = tr_strv_convert_utf8(value),
                Some(StrAction::Announce | StrAction::AnnounceTiered) => {
                    self.tm.base.announce_list().add__2(value, self.tier);
                }
                Some(StrAction::Webseed) => self.tm.base.add_webseed(value),
                Some(StrAction::Name) => self.tm.base.set_name(value),
                Some(StrAction::Pieces) => self.set_pieces(value)?,
                Some(StrAction::MagnetName) => {
                    if self.tm.base.name().is_empty() {
                        self.tm.base.set_name(value);
                    }
                }
                Some(StrAction::MagnetInfoHash) => {
                    if value.len() == std::mem::size_of::<tr_sha1_digest_t>() {
                        self.tm.base.info_hash_.copy_from_slice(value);
                        let mut hex = tr_sha1_to_string(&self.tm.base.info_hash_);
                        self.tm.base.info_hash_str_.operator_move_assign(&mut hex);
                        self.tm.has_magnet_info_hash_ = true;
                    }
                }
                Some(StrAction::Ignore) => {}
                None => unhandled = true,
            }
        }
        if unhandled {
            // [deviation: torrent_metainfo.003]
            tr_logAddWarn!(bformat!("unexpected: path '{}', str '{}'", B(&self.base.path()), B(value)));
        }
        Ok(())
    }

    fn set_pieces(&mut self, value: &[u8]) -> Result<(), tr_error> {
        if self.tm.has_v1_metadata() {
            return Err(einval(b"invalid duplicate 'pieces'".to_vec()));
        }
        const SHA1_LEN: usize = std::mem::size_of::<tr_sha1_digest_t>();
        if value.len() % SHA1_LEN != 0 {
            // [deviation: torrent_metainfo.002]
            return Err(einval(bformat!("invalid 'pieces' size: {}", value.len())));
        }
        self.tm.pieces_.resize(value.len() / SHA1_LEN, Default::default());
        for (piece, src) in self.tm.pieces_.iter_mut().zip(value.chunks_exact(SHA1_LEN)) {
            piece.copy_from_slice(src);
        }
        Ok(())
    }

    fn add_file(&mut self) -> Result<(), tr_error> {
        if self.file_subpath.empty() {
            // [deviation: torrent_metainfo.004]
            return Err(einval(bformat!("invalid path [{}]", B(self.file_subpath.sv()))));
        }
        // [deviation: torrent_metainfo.014] [p6-fix: A07-B1] a total size that overflows u64 is rejected before the file is added
        let Some(new_total) = self.total_size.checked_add(self.file_length as u64) else {
            return Err(einval(bformat!("total size overflows: {}", self.file_length)));
        };
        self.total_size = new_total;
        self.tm.files_.add(self.file_subpath.operator_string_view(), self.file_length as u64);
        self.file_length = 0;
        Ok(())
    }

    fn finish_info_dict(&mut self, context: &mut Context<'a, '_>) -> Result<(), tr_error> {
        let Some((begin, _)) = self.info_span else {
            return Err(einval(b"no info_dict found".to_vec()));
        };
        if !self.tm.has_v1_metadata() {
            return Err(einval(b"missing v1 metadata".to_vec()));
        }
        let sorted_paths = self.tm.files_.sorted_by_path();
        if let Some(pair) = sorted_paths.windows(2).find(|w| w[0].0 == w[1].0) {
            // [deviation: torrent_metainfo.005]
            return Err(einval(bformat!("duplicate path [{}]", B(&pair[0].0))));
        }
        let mut root = tr_pathbuf::new();
        tr_torrent_files::sanitize_subpath(&self.tm.base.name_, &mut root, true);
        if !root.empty() {
            self.tm.files_.insert_subpath_prefix(root.operator_string_view());
        }
        // [deviation: torrent_metainfo.012]
        let end = context.tokenSpan().1 as usize;
        self.info_span = Some((begin, end));
        let info_dict_benc: &[u8] = context.stream_to_token_end(begin);
        TR_ASSERT!(info_dict_benc.first() == Some(&b'd'));
        TR_ASSERT!(context.raw().last() == Some(&b'e'));
        debug_assert_eq!(info_dict_benc.len(), end - begin);
        let hash = tr_sha1::digest((info_dict_benc,));
        let hash2 = tr_sha256::digest((info_dict_benc,));
        self.tm.base.info_hash_ = hash;
        let mut hex = tr_sha1_to_string(&self.tm.base.info_hash_);
        self.tm.base.info_hash_str_.operator_move_assign(&mut hex);
        self.tm.base.info_hash2_ = hash2;
        let mut hex2 = tr_sha256_to_string(&self.tm.base.info_hash2_);
        self.tm.base.info_hash2_str_.operator_move_assign(&mut hex2);
        self.tm.info_dict_size_ = info_dict_benc.len() as u64;
        Ok(())
    }

    /// The checks at the end of the top-level dict (BUG-26: negative lengths, u64 size overflow, block count over u32 and
    /// piece length below one block are rejected here or in the callbacks).
    fn finish(&mut self) -> Result<(), tr_error> {
        if self.tm.file_count() == 0 && self.length != 0 && !self.tm.base.name_.is_empty() {
            // [deviation: torrent_metainfo.014] [p6-fix: A07-B1] length is already known to be >= 0 (checked in on_int)
            self.tm.files_.add(&tr_torrent_files::sanitize_subpath__2(&self.tm.base.name_, true), self.length as u64);
            self.total_size = self.total_size.saturating_add(self.length as u64);
        }
        if self.tm.info_dict_size() != 0 {
            if self.tm.file_count() == 0 {
                return Err(einval(b"no files found".to_vec()));
            }
            if self.piece_size == 0 {
                // [deviation: torrent_metainfo.006]
                return Err(einval(bformat!("invalid 'piece length': {}", self.piece_size)));
            }
            // [deviation: torrent_metainfo.014] [p6-fix: A07-B3] reject a torrent whose block count does not fit u32
            if self.total_size.div_ceil(u64::from(tr_block_info::BlockSize)) > u64::from(u32::MAX) {
                return Err(einval(bformat!("torrent too large: {} bytes", self.total_size)));
            }
            self.tm.block_info_ = tr_block_info::new__2(self.total_size, self.piece_size);
            if self.tm.block_info_.piece_count() as usize != self.tm.pieces_.len() {
                // [deviation: torrent_metainfo.007]
                return Err(einval(bformat!("'pieces' and torrent size mismatch: {}, {}", self.tm.block_info_.piece_count(), self.tm.pieces_.len())));
            }
            return Ok(());
        }
        if self.tm.has_magnet_info_hash_ {
            Ok(())
        } else {
            Err(silent())
        }
    }
}

impl<'a> benc::Handler<'a> for MetainfoHandler<'a> {
    fn Int64(&mut self, a: i64, context: &mut Context<'a, '_>) -> Result<(), benc::Cancel> {
        let r = self.on_int(a);
        adapt(r, context)
    }
    fn String(&mut self, a: &[u8], context: &mut Context<'a, '_>) -> Result<(), benc::Cancel> {
        let r = self.on_string(a);
        adapt(r, context)
    }
    fn StartDict(&mut self, context: &mut Context<'a, '_>) -> Result<(), benc::Cancel> {
        let r = self.start_dict(context);
        adapt(r, context)
    }
    fn Key(&mut self, a: &'a [u8], context: &mut Context<'a, '_>) -> Result<(), benc::Cancel> {
        benc::Cancel::check(self.base.Key(a, context))
    }
    fn EndDict(&mut self, context: &mut Context<'a, '_>) -> Result<(), benc::Cancel> {
        let r = self.end_dict(context);
        adapt(r, context)
    }
    fn StartArray(&mut self, context: &mut Context<'a, '_>) -> Result<(), benc::Cancel> {
        let r = self.start_array(context);
        adapt(r, context)
    }
    fn EndArray(&mut self, context: &mut Context<'a, '_>) -> Result<(), benc::Cancel> {
        let r = self.end_array(context);
        adapt(r, context)
    }
}
impl tr_torrent_metainfo {
    pub fn parse_benc(&mut self, benc: &[u8], error: Option<&mut tr_error>) -> bool {
        *self = tr_torrent_metainfo::new();
        let mut stack = benc::ParserStack::<MAX_BENC_DEPTH>::new();
        let mut handler = MetainfoHandler::new(self);
        let mut local_error = tr_error::new();
        // [deviation: torrent_metainfo.008]
        let error: &mut tr_error = if error.is_none() {
            &mut local_error
        } else {
            error.unwrap()
        };
        let ok = benc::parse_with_error(benc, &mut stack, &mut handler, &mut *error).is_ok();
        if error.operator_bool() {
            // [deviation: torrent_metainfo.009]
            tr_logAddError!(bformat!("{} ({})", B(error.message()), error.code()));
        }
        if !ok {
            return false;
        }
        if self.base.name_.is_empty() {
        }
        return true;
    }
}
impl tr_torrent_metainfo {
    pub fn parse_torrent_file(&mut self, filename: &[u8], contents: Option<&mut Vec<u8>>, mut error: Option<&mut tr_error>) -> bool {
        let mut local_contents: Vec<u8> = Vec::new();
        // [deviation: torrent_metainfo.010]
        let contents: &mut Vec<u8> = if contents.is_none() {
            &mut local_contents
        } else {
            contents.unwrap()
        };
        return tr_file_read(filename, &mut *contents, error.as_deref_mut()) && self.parse_benc(&contents[..], error.as_deref_mut());
    }
}
impl tr_torrent_metainfo {
    fn make_filename(dirname: &[u8], name: &[u8], info_hash_string: &[u8], format: tr_torrent_metainfo__BasenameFormat, suffix: &[u8]) -> Vec<u8> {
        let mut filename = if dirname.is_empty() { tr_pathbuf::new() } else { tr_pathbuf::new__2((dirname, &b'/')) };
        if format == tr_torrent_metainfo__BasenameFormat::Hash {
            filename.append__2(&info_hash_string);
        }
        else {
            filename.append__4((name, &b'.', &info_hash_string[0..std::cmp::min(16, info_hash_string.len())]));
        }
        filename.append__2(&suffix);
        return filename.sv().to_vec();
    }
}
impl tr_torrent_metainfo {
    /// The legacy (name + partial hash) and current (hash) file names, in that order.
    fn legacy_and_current_filenames(dirname: &[u8], name: &[u8], info_hash_string: &[u8], suffix: &[u8]) -> [Vec<u8>; 2] {
        [tr_torrent_metainfo__BasenameFormat::NameAndPartialHash, tr_torrent_metainfo__BasenameFormat::Hash].map(|format| tr_torrent_metainfo::make_filename(dirname, name, info_hash_string, format, suffix))
    }
}
impl tr_torrent_metainfo {
    pub fn migrate_file(dirname: &[u8], name: &[u8], info_hash_string: &[u8], suffix: &[u8]) -> bool {
        let [old_filename, new_filename] = tr_torrent_metainfo::legacy_and_current_filenames(dirname, name, info_hash_string, suffix);
        if !tr_sys_path_exists__2(&old_filename, None) {
            return false;
        }
        if tr_sys_path_exists__2(&new_filename, None) {
            tr_sys_path_remove__2(&old_filename, None);
            return false;
        }
        let renamed = tr_sys_path_rename__2(&old_filename, &new_filename, None);
        // [upstream-bug: UB-torrent_metainfo-001]
        // [deviation: torrent_metainfo.016] [p6-fix: UB-torrent_metainfo-001] a failed rename returns false (upstream returns true)
        if !renamed {
            // [deviation: torrent_metainfo.011]
            tr_logAddError!(fmt_runtime(__!(b"Migrated torrent file from '{old_path}' to '{path}'"), &[("old_path", &B(&old_filename)), ("path", &B(&new_filename))]), name);
            return renamed;
        }
        return renamed;
    }
}
impl tr_torrent_metainfo {
    pub fn remove_file(dirname: &[u8], name: &[u8], info_hash_string: &[u8], suffix: &[u8]) {
        for filename in tr_torrent_metainfo::legacy_and_current_filenames(dirname, name, info_hash_string, suffix) {
            tr_sys_path_remove__2(&filename, None);
        }
    }
}
#[cfg(test)]
mod basename_format_tests {
    use super::*;

    const HASH: &[u8] = b"0123456789abcdef0123456789abcdef01234567";

    #[test]
    fn make_filename_per_format() {
        let m = |d: &[u8], f| tr_torrent_metainfo::make_filename(d, b"nm", HASH, f, b".torrent");
        assert_eq!(m(b"", tr_torrent_metainfo__BasenameFormat::Hash), b"0123456789abcdef0123456789abcdef01234567.torrent".to_vec());
        assert_eq!(m(b"/d", tr_torrent_metainfo__BasenameFormat::Hash), b"/d/0123456789abcdef0123456789abcdef01234567.torrent".to_vec());
        assert_eq!(m(b"", tr_torrent_metainfo__BasenameFormat::NameAndPartialHash), b"nm.0123456789abcdef.torrent".to_vec());
        assert_eq!(m(b"/d", tr_torrent_metainfo__BasenameFormat::NameAndPartialHash), b"/d/nm.0123456789abcdef.torrent".to_vec());
        assert_eq!(tr_torrent_metainfo__BasenameFormat::Hash as u8, 0);
        assert_eq!(tr_torrent_metainfo__BasenameFormat::NameAndPartialHash as u8, 1);
    }

    #[test]
    fn migrate_and_remove_files() {
        let dir = std::env::temp_dir().join(format!("b65-bf-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let d = dir.to_str().unwrap().as_bytes().to_vec();
        let old = dir.join("nm.0123456789abcdef.torrent");
        let new = dir.join("0123456789abcdef0123456789abcdef01234567.torrent");
        // nothing to migrate
        assert!(!tr_torrent_metainfo::migrate_file(&d, b"nm", HASH, b".torrent"));
        // old only: renamed
        std::fs::write(&old, b"x").unwrap();
        assert!(tr_torrent_metainfo::migrate_file(&d, b"nm", HASH, b".torrent"));
        assert!(!old.exists() && new.exists());
        // both: old removed, false
        std::fs::write(&old, b"y").unwrap();
        assert!(!tr_torrent_metainfo::migrate_file(&d, b"nm", HASH, b".torrent"));
        assert!(!old.exists() && new.exists());
        // remove_file removes both forms
        std::fs::write(&old, b"z").unwrap();
        tr_torrent_metainfo::remove_file(&d, b"nm", HASH, b".torrent");
        assert!(!old.exists() && !new.exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
