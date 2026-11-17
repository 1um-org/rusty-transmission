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
impl tr_torrent_metainfo__BasenameFormat {
    pub const Hash: tr_torrent_metainfo__BasenameFormat = tr_torrent_metainfo__BasenameFormat(0);
}
//|         NameAndPartialHash
impl tr_torrent_metainfo__BasenameFormat {
    pub const NameAndPartialHash: tr_torrent_metainfo__BasenameFormat = tr_torrent_metainfo__BasenameFormat(tr_torrent_metainfo__BasenameFormat::Hash.0 + 1);
}
//|     };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_torrent_metainfo__BasenameFormat(pub u8);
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
#[repr(C)]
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

//@ upstream: libtransmission/torrent-metainfo.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <cerrno> // for EINVAL
use libc;
//| #include <cstddef>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/benc.h"
use crate::benc::*;
use crate::benc::benc;
//| #include "libtransmission/crypto-utils.h"
use crate::crypto_utils::*;
//| #include "libtransmission/error.h"
use crate::error::*;
//| #include "libtransmission/file.h"
use crate::file::*;
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/torrent-files.h"
use crate::torrent_files::*;
//| #include "libtransmission/torrent-metainfo.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
//| #include "libtransmission/tr-strbuf.h"
use crate::tr_strbuf::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| /**
//|  * @brief Ensure that the URLs for multfile torrents end in a slash.
//|  *
//|  * See https://www.bittorrent.org/beps/bep_0019.html#metadata-extension
//|  * for background on how the trailing slash is used for "url-list"
//|  * fields.
//|  *
//|  * This function is to workaround some .torrent generators, such as
//|  * mktorrent and very old versions of utorrent, that don't add the
//|  * trailing slash for multifile torrents if omitted by the end user.
//|  */
//| std::string tr_torrent_metainfo::fix_webseed_url(tr_torrent_metainfo const& tm, std::string_view url)
//| {
impl tr_torrent_metainfo {
    fn fix_webseed_url(tm: &tr_torrent_metainfo, mut url: &[u8]) -> Vec<u8> {
//|     url = tr_strv_strip(url);
        url = tr_strv_strip(url);
//|
//|     if (tm.file_count() > 1U && !std::empty(url) && url.back() != '/')
//|     {
        if tm.file_count() > 1 && !url.is_empty() && *url.last().unwrap() != b'/' {
//|         return std::string{ url } + '/';
            return [url.to_vec(), vec![b'/']].concat();
//|     }
        }
//|
//|     return std::string{ url };
        return url.to_vec();
//| }
    }
}
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
//| auto constexpr MaxBencDepth = 32;
const MaxBencDepth: i32 = 32;
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| struct MetainfoHandler final : public transmission::benc::BasicHandler<MaxBencDepth>
//| {
//|     using BasicHandler = transmission::benc::BasicHandler<MaxBencDepth>;
pub type MetainfoHandler__BasicHandler = benc::BasicHandler<{ MaxBencDepth as usize }>;
//|
//|     tr_torrent_metainfo& tm_;
// [no-equivalent: field; see struct MetainfoHandler below]
//|     uint32_t piece_size_ = {};
// [no-equivalent: field; see struct MetainfoHandler below]
//|     int64_t length_ = 0;
// [no-equivalent: field; see struct MetainfoHandler below]
//|     std::string encoding_ = "UTF-8";
// [no-equivalent: field; see struct MetainfoHandler below]
//|     std::string_view info_dict_begin_;
// [no-equivalent: field; see struct MetainfoHandler below]
//|     tr_tracker_tier_t tier_ = 0;
// [no-equivalent: field; see struct MetainfoHandler below]
//|     tr_pathbuf file_subpath_;
// [no-equivalent: field; see struct MetainfoHandler below]
//|     int64_t file_length_ = 0;
// [no-equivalent: field; see struct MetainfoHandler below]
//|
//|     enum class State : uint8_t
//|     {
//|         UsePath,
impl MetainfoHandler__State {
    pub const UsePath: MetainfoHandler__State = MetainfoHandler__State(0);
}
//|         FileTree,
impl MetainfoHandler__State {
    pub const FileTree: MetainfoHandler__State = MetainfoHandler__State(MetainfoHandler__State::UsePath.0 + 1);
}
//|         Files,
impl MetainfoHandler__State {
    pub const Files: MetainfoHandler__State = MetainfoHandler__State(MetainfoHandler__State::FileTree.0 + 1);
}
//|         FilesIgnored,
impl MetainfoHandler__State {
    pub const FilesIgnored: MetainfoHandler__State = MetainfoHandler__State(MetainfoHandler__State::Files.0 + 1);
}
//|         PieceLayers,
impl MetainfoHandler__State {
    pub const PieceLayers: MetainfoHandler__State = MetainfoHandler__State(MetainfoHandler__State::FilesIgnored.0 + 1);
}
//|     };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct MetainfoHandler__State(pub u8);
//|     State state_ = State::UsePath;
// [no-equivalent: field; see struct MetainfoHandler below]
//|
//|     explicit MetainfoHandler(tr_torrent_metainfo& tm)
//|         : tm_{ tm }
//|     {
impl MetainfoHandler {
    pub fn new(tm: &mut tr_torrent_metainfo) -> Self {
        let mut this = Self {
            base: MetainfoHandler__BasicHandler::new(),
            tm_: tm as *mut tr_torrent_metainfo,
            piece_size_: 0,
            length_: 0,
            encoding_: b"UTF-8".to_vec(),
            // [gap: stored string_view]
            info_dict_begin_: &[] as &[u8] as *const [u8],
            tier_: 0,
            file_subpath_: tr_pathbuf::new(),
            file_length_: 0,
            total_size_: 0,
            state_: MetainfoHandler__State::UsePath,
        };
//|     }
        this
    }
}
//|
//|     bool Key(std::string_view key, Context const& context) override
//|     {
impl MetainfoHandler {
    pub fn Key(&mut self, key: &[u8], context: &benc::Handler__Context) -> bool {
//|         return BasicHandler::Key(key, context);
        return self.base.Key(key, context);
//|     }
    }
}
//|
//|     bool StartDict(Context const& context) override
//|     {
impl MetainfoHandler {
    pub fn StartDict(&mut self, context: &benc::Handler__Context) -> bool {
//|         // TODO Bittorrent v2. For now just parse and throw away.
//|         if (state_ == State::FileTree)
//|         {
        if self.state_ == MetainfoHandler__State::FileTree {
//|             auto const path_element = currentKey();
            let path_element = self.base.currentKey();
//|             if (!path_element)
//|             {
            if path_element.is_none() {
//|                 return false;
                return false;
//|             }
            }
//|
//|             if (!std::empty(file_subpath_))
//|             {
            if !self.file_subpath_.empty() {
//|                 file_subpath_ += '/';
                self.file_subpath_.operator_add_assign(&b'/');
//|             }
            }
//|             tr_torrent_files::sanitize_subpath(tr_strv_convert_utf8(*path_element), file_subpath_);
            tr_torrent_files::sanitize_subpath(&tr_strv_convert_utf8(path_element.unwrap()), &mut self.file_subpath_, true);
//|         }
        }
//|         else if (pathIs(InfoKey))
//|         {
        else if self.base.pathIs((MetainfoHandler::InfoKey,)) {
//|             info_dict_begin_ = context.raw();
            // [deviation: torrent_metainfo.012]
            // SAFETY: token_begin_ and token_end_ point into the same benc stream, as in upstream; the raw slice pointer keeps the stream pointer's provenance, which a `&[u8]` from raw() would cut to the token.
            self.info_dict_begin_ = unsafe { std::ptr::slice_from_raw_parts(context.token_begin_ as *const u8, context.token_end_.offset_from(context.token_begin_) as usize) };
//|             tm_.info_dict_offset_ = context.tokenSpan().first;
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
            unsafe { (*self.tm_).info_dict_offset_ = context.tokenSpan().0 as u64; }
//|         }
        }
//|         else if (pathIs(InfoKey, FileTreeKey))
//|         {
        else if self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::FileTreeKey,)) {
//|             state_ = State::FileTree;
            self.state_ = MetainfoHandler__State::FileTree;
//|             file_subpath_.clear();
            self.file_subpath_.clear();
//|             file_length_ = 0;
            self.file_length_ = 0;
//|         }
        }
//|         else if (pathIs(PieceLayersKey))
//|         {
        else if self.base.pathIs((MetainfoHandler::PieceLayersKey,)) {
//|             state_ = State::PieceLayers;
            self.state_ = MetainfoHandler__State::PieceLayers;
//|         }
        }
//|
//|         return BasicHandler::StartDict(context);
        return self.base.StartDict(context);
//|     }
    }
}
//|
//|     bool EndDict(Context const& context) override
//|     {
impl MetainfoHandler {
    pub fn EndDict(&mut self, context: &benc::Handler__Context) -> bool {
//|         BasicHandler::EndDict(context);
        self.base.EndDict(context);
//|
//|         if (pathIs(InfoKey))
//|         {
        if self.base.pathIs((MetainfoHandler::InfoKey,)) {
//|             return finishInfoDict(context);
            return self.finishInfoDict(context);
//|         }
        }
//|
//|         if (depth() == 0) // top
//|         {
        if self.base.depth() == 0 {
//|             return finish(context);
            return self.finish(context);
//|         }
        }
//|
//|         if (state_ == State::FileTree) // bittorrent v2 format
//|         {
        if self.state_ == MetainfoHandler__State::FileTree {
//|             // v2, ignore for today
//|             tr_logAddInfo("'file tree' is ignored");
            tr_logAddInfo!(b"'file tree' is ignored".to_vec());
//|             state_ = State::UsePath;
            self.state_ = MetainfoHandler__State::UsePath;
//|         }
        }
//|         else if (state_ == State::Files) // bittorrent v1 format
//|         {
        else if self.state_ == MetainfoHandler__State::Files {
//|             if (!addFile(context))
//|             {
            if !self.addFile(context) {
//|                 return false;
                return false;
//|             }
            }
//|
//|             file_subpath_.clear();
            self.file_subpath_.clear();
//|         }
        }
//|         else if (state_ == State::PieceLayers)
//|         {
        else if self.state_ == MetainfoHandler__State::PieceLayers {
//|             state_ = State::UsePath;
            self.state_ = MetainfoHandler__State::UsePath;
//|         }
        }
//|
//|         return depth() > 0;
        return self.base.depth() > 0;
//|     }
    }
}
//|
//|     bool StartArray(Context const& context) override
//|     {
impl MetainfoHandler {
    pub fn StartArray(&mut self, context: &benc::Handler__Context) -> bool {
//|         if (pathIs(InfoKey, FilesKey))
//|         {
        if self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::FilesKey,)) {
//|             state_ = std::empty(tm_.files_) ? State::Files : State::FilesIgnored;
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
            self.state_ = if unsafe { (*self.tm_).files_.empty() } { MetainfoHandler__State::Files } else { MetainfoHandler__State::FilesIgnored };
//|             file_subpath_.clear();
            self.file_subpath_.clear();
//|             file_length_ = 0;
            self.file_length_ = 0;
//|         }
        }
//|         else if (pathStartsWith(InfoKey, FilesKey, ArrayKey, PathUtf8Key))
//|         {
        else if self.base.pathStartsWith((MetainfoHandler::InfoKey, MetainfoHandler::FilesKey, MetainfoHandler__BasicHandler::ArrayKey, MetainfoHandler::PathUtf8Key,)) {
//|             // torrent has a utf8 path, drop the other one due to probable non-utf8 encoding
//|             file_subpath_.clear();
            self.file_subpath_.clear();
//|         }
        }
//|
//|         return BasicHandler::StartArray(context);
        return self.base.StartArray(context);
//|     }
    }
}
//|
//|     bool EndArray(Context const& context) override
//|     {
impl MetainfoHandler {
    pub fn EndArray(&mut self, context: &benc::Handler__Context) -> bool {
//|         BasicHandler::EndArray(context);
        self.base.EndArray(context);
//|
//|         if ((state_ == State::Files || state_ == State::FilesIgnored) && currentKey() == FilesKey) // bittorrent v1 format
//|         {
        if (self.state_ == MetainfoHandler__State::Files || self.state_ == MetainfoHandler__State::FilesIgnored) && self.base.currentKey() == Some(MetainfoHandler::FilesKey) {
//|             state_ = State::UsePath;
            self.state_ = MetainfoHandler__State::UsePath;
//|             return true;
            return true;
//|         }
        }
//|
//|         if (depth() == 2 && key(1) == AnnounceListKey)
//|         {
        if self.base.depth() == 2 && self.base.key(1) == Some(MetainfoHandler::AnnounceListKey) {
//|             ++tier_;
            self.tier_ = self.tier_.wrapping_add(1);
//|         }
        }
//|
//|         return true;
        return true;
//|     }
    }
}
//|
//|     bool Int64(int64_t value, Context const& /*context*/) override
//|     {
impl MetainfoHandler {
    pub fn Int64(&mut self, value: i64, context: &benc::Handler__Context) -> bool {
//|         auto unhandled = false;
        let mut unhandled = false;
//|
//|         if (state_ == State::FilesIgnored)
//|         {
        if self.state_ == MetainfoHandler__State::FilesIgnored {
//|             // no-op
//|         }
        }
//|         else if (state_ == State::FileTree || state_ == State::Files)
//|         {
        else if self.state_ == MetainfoHandler__State::FileTree || self.state_ == MetainfoHandler__State::Files {
//|             if (currentKey() == LengthKey)
//|             {
            if self.base.currentKey() == Some(MetainfoHandler::LengthKey) {
//|                 file_length_ = value;
                // [deviation: torrent_metainfo.014] [p6-fix: A07-B1] reject a negative length instead of casting it to a huge u64
                if value < 0 {
                    return MetainfoHandler::fail_einval(context, bformat!("invalid 'length': {}", value));
                }
                self.file_length_ = value;
//|             }
            }
//|             else if (pathIs(InfoKey, FilesKey, ""sv, MtimeKey))
//|             {
            // [upstream-bug: UB-torrent_metainfo-003]
            else if self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::FilesKey, None::<&[u8]>, MetainfoHandler::MtimeKey,)) {
//|                 // unused by Transmission
//|             }
            }
//|             else
//|             {
            else {
//|                 unhandled = true;
                unhandled = true;
//|             }
            }
//|         }
        }
//|         else if (pathIs(CreationDateKey) || pathIs(InfoKey, CreationDateKey))
//|         {
        else if self.base.pathIs((MetainfoHandler::CreationDateKey,)) || self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::CreationDateKey,)) {
//|             tm_.date_created_ = value;
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
            unsafe { (*self.tm_).date_created_ = value; }
//|         }
        }
//|         else if (pathIs(InfoKey, PrivateKey))
//|         {
        else if self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::PrivateKey,)) {
//|             tm_.is_private_ = value != 0;
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
            unsafe { (*self.tm_).is_private_ = value != 0; }
//|         }
        }
//|         else if (pathIs(PieceLengthKey) || pathIs(InfoKey, PieceLengthKey))
//|         {
        else if self.base.pathIs((MetainfoHandler::PieceLengthKey,)) || self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::PieceLengthKey,)) {
//|             piece_size_ = static_cast<uint32_t>(value);
            // [upstream-bug: UB-torrent_metainfo-002]
            // [deviation: torrent_metainfo.013] [p6-fix: UB-torrent_metainfo-002] reject a value outside 1..=u32::MAX instead of truncating it to u32
            if !(i64::from(tr_block_info::BlockSize)..=i64::from(u32::MAX)).contains(&value) { // [deviation: torrent_metainfo.015] [p6-fix: X-DEBUG-ASSERTS] piece length below one block is rejected here, so block_info never asserts
                return MetainfoHandler::fail_einval(context, bformat!("invalid 'piece length': {}", value));
            }
            self.piece_size_ = value as u32;
//|         }
        }
//|         else if (pathIs(InfoKey, LengthKey))
//|         {
        else if self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::LengthKey,)) {
//|             length_ = value;
            // [deviation: torrent_metainfo.014] [p6-fix: A07-B1] reject a negative length instead of casting it to a huge u64
            if value < 0 {
                return MetainfoHandler::fail_einval(context, bformat!("invalid 'length': {}", value));
            }
            self.length_ = value;
//|         }
        }
//|         else if (pathIs(InfoKey, MetaVersionKey))
//|         {
        else if self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::MetaVersionKey,)) {
//|             // currently unused. TODO support for bittorrent v2
//|             // TODO https://github.com/transmission/transmission/issues/458
//|             tm_.is_v2_ = value == 2;
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
            unsafe { (*self.tm_).is_v2_ = value == 2; }
//|         }
        }
//|         else if (
//|             pathIs(DurationKey) || //
//|             pathIs(EncodedRateKey) || //
//|             pathIs(HeightKey) || //
//|             pathIs(InfoKey, EntropyKey) || //
//|             pathIs(InfoKey, UniqueKey) || //
//|             pathIs(ProfilesKey, HeightKey) || //
//|             pathIs(ProfilesKey, WidthKey) || //
//|             pathIs(WidthKey) || //
//|             pathStartsWith(AzureusPropertiesKey) || //
//|             pathStartsWith(InfoKey, FileDurationKey) || //
//|             pathStartsWith(InfoKey, FileMediaKey) || //
//|             pathStartsWith(InfoKey, ProfilesKey) || //
//|             pathStartsWith(LibtorrentResumeKey) || //
//|             pathStartsWith(NodesKey))
//|         {
        else if self.base.pathIs((MetainfoHandler::DurationKey,))
            || self.base.pathIs((MetainfoHandler::EncodedRateKey,))
            || self.base.pathIs((MetainfoHandler::HeightKey,))
            || self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::EntropyKey,))
            || self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::UniqueKey,))
            || self.base.pathIs((MetainfoHandler::ProfilesKey, MetainfoHandler::HeightKey,))
            || self.base.pathIs((MetainfoHandler::ProfilesKey, MetainfoHandler::WidthKey,))
            || self.base.pathIs((MetainfoHandler::WidthKey,))
            || self.base.pathStartsWith((MetainfoHandler::AzureusPropertiesKey,))
            || self.base.pathStartsWith((MetainfoHandler::InfoKey, MetainfoHandler::FileDurationKey,))
            || self.base.pathStartsWith((MetainfoHandler::InfoKey, MetainfoHandler::FileMediaKey,))
            || self.base.pathStartsWith((MetainfoHandler::InfoKey, MetainfoHandler::ProfilesKey,))
            || self.base.pathStartsWith((MetainfoHandler::LibtorrentResumeKey,))
            || self.base.pathStartsWith((MetainfoHandler::NodesKey,)) {
//|             // unused by Transmission
//|         }
        }
//|         else
//|         {
        else {
//|             unhandled = true;
            unhandled = true;
//|         }
        }
//|
//|         if (unhandled)
//|         {
        if unhandled {
//|             tr_logAddWarn(fmt::format("unexpected: path '{}', int '{}'", path(), value));
            // [deviation: torrent_metainfo.001]
            tr_logAddWarn!(bformat!("unexpected: path '{}', int '{}'", B(&self.base.path()), value));
//|         }
        }
//|
//|         return true;
        return true;
//|     }
    }
}
//|
//|     bool String(std::string_view value, Context const& context) override
//|     {
impl MetainfoHandler {
    pub fn String(&mut self, value: &[u8], context: &benc::Handler__Context) -> bool {
//|         auto const curdepth = depth();
        let curdepth = self.base.depth();
//|         auto const current_key = currentKey();
        let current_key = self.base.currentKey();
//|         auto unhandled = false;
        let mut unhandled = false;
//|
//|         if (state_ == State::FilesIgnored)
//|         {
        if self.state_ == MetainfoHandler__State::FilesIgnored {
//|             // no-op
//|         }
        }
//|         else if (state_ == State::FileTree)
//|         {
        else if self.state_ == MetainfoHandler__State::FileTree {
//|             if (current_key == AttrKey || current_key == PiecesRootKey)
//|             {
            if current_key == Some(MetainfoHandler::AttrKey) || current_key == Some(MetainfoHandler::PiecesRootKey) {
//|                 // currently unused. TODO support for bittorrent v2
//|                 // TODO https://github.com/transmission/transmission/issues/458
//|             }
            }
//|             else
//|             {
            else {
//|                 unhandled = true;
                unhandled = true;
//|             }
            }
//|         }
        }
//|         else if (state_ == State::Files)
//|         {
        else if self.state_ == MetainfoHandler__State::Files {
//|             if (curdepth > 1 && (key(curdepth - 1) == PathKey || key(curdepth - 1) == PathUtf8Key))
//|             {
            if curdepth > 1 && (self.base.key(curdepth.wrapping_sub(1)) == Some(MetainfoHandler::PathKey) || self.base.key(curdepth.wrapping_sub(1)) == Some(MetainfoHandler::PathUtf8Key)) {
//|                 if (!std::empty(file_subpath_))
//|                 {
                if !self.file_subpath_.empty() {
//|                     file_subpath_ += '/';
                    self.file_subpath_.operator_add_assign(&b'/');
//|                 }
                }
//|                 // BEP-3 says strings are UTF-8, so mask non-conformant path strings
//|                 tr_torrent_files::sanitize_subpath(tr_strv_convert_utf8(value), file_subpath_);
                tr_torrent_files::sanitize_subpath(&tr_strv_convert_utf8(value), &mut self.file_subpath_, true);
//|             }
            }
//|             else if (current_key == AttrKey)
//|             {
            else if current_key == Some(MetainfoHandler::AttrKey) {
//|                 // currently unused. TODO support for bittorrent v2
//|                 // TODO https://github.com/transmission/transmission/issues/458
//|             }
            }
//|             else if (
//|                 pathIs(InfoKey, FilesKey, ""sv, Crc32Key) || //
//|                 pathIs(InfoKey, FilesKey, ""sv, Ed2kKey) || //
//|                 pathIs(InfoKey, FilesKey, ""sv, FilehashKey) || //
//|                 pathIs(InfoKey, FilesKey, ""sv, Md5Key) || //
//|                 pathIs(InfoKey, FilesKey, ""sv, Md5sumKey) || //
//|                 pathIs(InfoKey, FilesKey, ""sv, MtimeKey) || // (why a string?)
//|                 pathIs(InfoKey, FilesKey, ""sv, Sha1Key))
//|             {
            // [upstream-bug: UB-torrent_metainfo-003]
            else if self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::FilesKey, None::<&[u8]>, MetainfoHandler::Crc32Key,))
            || self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::FilesKey, None::<&[u8]>, MetainfoHandler::Ed2kKey,))
            || self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::FilesKey, None::<&[u8]>, MetainfoHandler::FilehashKey,))
            || self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::FilesKey, None::<&[u8]>, MetainfoHandler::Md5Key,))
            || self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::FilesKey, None::<&[u8]>, MetainfoHandler::Md5sumKey,))
            || self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::FilesKey, None::<&[u8]>, MetainfoHandler::MtimeKey,))
            || self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::FilesKey, None::<&[u8]>, MetainfoHandler::Sha1Key,)) {
//|                 // unused by Transmission
//|             }
            }
//|             else
//|             {
            else {
//|                 unhandled = true;
                unhandled = true;
//|             }
            }
//|         }
        }
//|         else if (pathIs(CommentKey) || pathIs(CommentUtf8Key))
//|         {
        else if self.base.pathIs((MetainfoHandler::CommentKey,)) || self.base.pathIs((MetainfoHandler::CommentUtf8Key,)) {
//|             tm_.comment_ = tr_strv_convert_utf8(value);
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
            unsafe { (*self.tm_).comment_ = tr_strv_convert_utf8(value); }
//|         }
        }
//|         else if (pathIs(CreatedByKey) || pathIs(CreatedByUtf8Key))
//|         {
        else if self.base.pathIs((MetainfoHandler::CreatedByKey,)) || self.base.pathIs((MetainfoHandler::CreatedByUtf8Key,)) {
//|             tm_.creator_ = tr_strv_convert_utf8(value);
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
            unsafe { (*self.tm_).creator_ = tr_strv_convert_utf8(value); }
//|         }
        }
//|         else if (
//|             pathIs(SourceKey) || pathIs(InfoKey, SourceKey) || //
//|             pathIs(PublisherKey) || pathIs(InfoKey, PublisherKey) || //
//|             pathIs(PublisherUtf8Key) || pathIs(InfoKey, PublisherUtf8Key))
//|         {
        else if self.base.pathIs((MetainfoHandler::SourceKey,))
            || self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::SourceKey,))
            || self.base.pathIs((MetainfoHandler::PublisherKey,))
            || self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::PublisherKey,))
            || self.base.pathIs((MetainfoHandler::PublisherUtf8Key,))
            || self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::PublisherUtf8Key,)) {
//|             // “publisher” is rare, but used by BitComet and appears
//|             // to have the same use as the 'source' key
//|             // http://wiki.bitcomet.com/inside_bitcomet
//|
//|             tm_.source_ = tr_strv_convert_utf8(value);
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
            unsafe { (*self.tm_).source_ = tr_strv_convert_utf8(value); }
//|         }
        }
//|         else if (pathIs(AnnounceKey))
//|         {
        else if self.base.pathIs((MetainfoHandler::AnnounceKey,)) {
//|             tm_.announce_list().add(value, tier_);
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
            unsafe { (*self.tm_).base.announce_list().add__2(value, self.tier_); }
//|         }
        }
//|         else if (pathIs(EncodingKey))
//|         {
        else if self.base.pathIs((MetainfoHandler::EncodingKey,)) {
//|             encoding_ = tr_strv_strip(value);
            self.encoding_ = tr_strv_strip(value).to_vec();
//|         }
        }
//|         else if (pathIs(UrlListKey))
//|         {
        else if self.base.pathIs((MetainfoHandler::UrlListKey,)) {
//|             tm_.add_webseed(value);
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
            unsafe { (*self.tm_).base.add_webseed(value); }
//|         }
        }
//|         else if (pathIs(InfoKey, NameKey) || pathIs(InfoKey, NameUtf8Key))
//|         {
        else if self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::NameKey,)) || self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::NameUtf8Key,)) {
//|             tm_.set_name(value);
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
            unsafe { (*self.tm_).base.set_name(value); }
//|         }
        }
//|         else if (pathIs(InfoKey, PiecesKey))
//|         {
        else if self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::PiecesKey,)) {
//|             if (tm_.has_v1_metadata())
//|             {
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
            if unsafe { (*self.tm_).has_v1_metadata() } {
//|                 context.error.set(EINVAL, "invalid duplicate 'pieces'");
                // SAFETY: context.error points to the error object that outlives the parse, as in upstream.
                unsafe { (*context.error).set__3(libc::EINVAL, c"invalid duplicate 'pieces'".as_ptr()); }
//|                 return false;
                return false;
//|             }
            }
//|
//|             static auto constexpr Sha1Len = std::tuple_size_v<tr_sha1_digest_t>;
            // [gap: stl tuple_size_v]
            const Sha1Len: usize = std::mem::size_of::<tr_sha1_digest_t>();
//|             auto const len = std::size(value);
            let len = value.len();
//|             if (len % Sha1Len != 0U)
//|             {
            if len % Sha1Len != 0 {
//|                 context.error.set(EINVAL, fmt::format("invalid 'pieces' size: {}", len));
                // [deviation: torrent_metainfo.002]
                // SAFETY: context.error points to the error object that outlives the parse, as in upstream.
                unsafe { (*context.error).set(libc::EINVAL, bformat!("invalid 'pieces' size: {}", len)); }
//|                 return false;
                return false;
//|             }
            }
//|
//|             tm_.pieces_.resize(len / Sha1Len);
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
            unsafe { (*self.tm_).pieces_.resize(len / Sha1Len, Default::default()); }
//|             std::copy_n(std::data(value), len, reinterpret_cast<char*>(std::data(tm_.pieces_)));
            // SAFETY: pieces_ was resized to len / Sha1Len elements, so it holds len writable bytes, and value has len readable bytes.
            unsafe { std::ptr::copy_nonoverlapping(value.as_ptr(), (*self.tm_).pieces_.as_mut_ptr() as *mut u8, len); }
//|         }
        }
//|         else if (pathStartsWith(PieceLayersKey))
//|         {
        else if self.base.pathStartsWith((MetainfoHandler::PieceLayersKey,)) {
//|             // currently unused. TODO support for bittorrent v2
//|             // TODO https://github.com/transmission/transmission/issues/458
//|         }
        }
//|         else if (pathStartsWith(AnnounceListKey))
//|         {
        else if self.base.pathStartsWith((MetainfoHandler::AnnounceListKey,)) {
//|             tm_.announce_list().add(value, tier_);
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
            unsafe { (*self.tm_).base.announce_list().add__2(value, self.tier_); }
//|         }
        }
//|         else if (curdepth == 2 && (pathStartsWith(HttpSeedsKey) || pathStartsWith(UrlListKey)))
//|         {
        else if curdepth == 2 && (self.base.pathStartsWith((MetainfoHandler::HttpSeedsKey,)) || self.base.pathStartsWith((MetainfoHandler::UrlListKey,))) {
//|             tm_.add_webseed(value);
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
            unsafe { (*self.tm_).base.add_webseed(value); }
//|         }
        }
//|         else if (pathIs(MagnetInfoKey, DisplayNameKey) && std::empty(tm_.name()))
//|         {
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
        else if self.base.pathIs((MetainfoHandler::MagnetInfoKey, MetainfoHandler::DisplayNameKey,)) && unsafe { (*self.tm_).base.name().is_empty() } {
//|             // compatibility with Transmission <= 3.0
//|             tm_.set_name(value);
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
            unsafe { (*self.tm_).base.set_name(value); }
//|         }
        }
//|         else if (pathIs(MagnetInfoKey, InfoHashKey))
//|         {
        else if self.base.pathIs((MetainfoHandler::MagnetInfoKey, MetainfoHandler::InfoHashKey,)) {
//|             // compatibility with Transmission <= 3.0
//|             if (value.length() == sizeof(tr_sha1_digest_t))
//|             {
            if value.len() == std::mem::size_of::<tr_sha1_digest_t>() {
//|                 std::copy_n(std::data(value), sizeof(tr_sha1_digest_t), reinterpret_cast<char*>(std::data(tm_.info_hash_)));
                // SAFETY: info_hash_ holds size_of::<tr_sha1_digest_t>() writable bytes and value has that many readable bytes; tm_ outlives this handler, as in upstream.
                unsafe { std::ptr::copy_nonoverlapping(value.as_ptr(), (*self.tm_).base.info_hash_.as_mut_ptr() as *mut u8, std::mem::size_of::<tr_sha1_digest_t>()); }
//|                 tm_.info_hash_str_ = tr_sha1_to_string(tm_.info_hash_);
                // SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
                unsafe { (*self.tm_).base.info_hash_str_.operator_move_assign(&mut tr_sha1_to_string(&(*self.tm_).base.info_hash_)); }
//|                 tm_.has_magnet_info_hash_ = true;
                // SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
                unsafe { (*self.tm_).has_magnet_info_hash_ = true; }
//|             }
            }
//|         }
        }
//|         else if (
//|             pathIs(ChecksumKey) || //
//|             pathIs(ErrCallbackKey) || //
//|             pathIs(InfoKey, CrossSeedEntryKey) || //
//|             pathIs(InfoKey, Ed2kKey) || //
//|             pathIs(InfoKey, EntropyKey) || //
//|             pathIs(InfoKey, Md5sumKey) || //
//|             pathIs(InfoKey, PublisherUrlKey) || //
//|             pathIs(InfoKey, PublisherUrlUtf8Key) || //
//|             pathIs(InfoKey, Sha1Key) || //
//|             pathIs(InfoKey, UniqueKey) || //
//|             pathIs(InfoKey, XCrossSeedKey) || //
//|             pathIs(LocaleKey) || //
//|             pathIs(LogCallbackKey) || //
//|             pathIs(PublisherUrlKey) || //
//|             pathIs(PublisherUrlUtf8Key) || //
//|             pathIs(TitleKey) || //
//|             pathIs(UidKey) || //
//|             pathStartsWith(AzureusPrivatePropertiesKey) || //
//|             pathStartsWith(AzureusPropertiesKey) || //
//|             pathStartsWith(InfoKey, CollectionsKey) || //
//|             pathStartsWith(InfoKey, FileDurationKey) || //
//|             pathStartsWith(InfoKey, ProfilesKey) || //
//|             pathStartsWith(LibtorrentResumeKey) || //
//|             pathStartsWith(MagnetInfoKey) || //
//|             pathStartsWith(NodesKey))
//|         {
        else if self.base.pathIs((MetainfoHandler::ChecksumKey,))
            || self.base.pathIs((MetainfoHandler::ErrCallbackKey,))
            || self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::CrossSeedEntryKey,))
            || self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::Ed2kKey,))
            || self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::EntropyKey,))
            || self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::Md5sumKey,))
            || self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::PublisherUrlKey,))
            || self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::PublisherUrlUtf8Key,))
            || self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::Sha1Key,))
            || self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::UniqueKey,))
            || self.base.pathIs((MetainfoHandler::InfoKey, MetainfoHandler::XCrossSeedKey,))
            || self.base.pathIs((MetainfoHandler::LocaleKey,))
            || self.base.pathIs((MetainfoHandler::LogCallbackKey,))
            || self.base.pathIs((MetainfoHandler::PublisherUrlKey,))
            || self.base.pathIs((MetainfoHandler::PublisherUrlUtf8Key,))
            || self.base.pathIs((MetainfoHandler::TitleKey,))
            || self.base.pathIs((MetainfoHandler::UidKey,))
            || self.base.pathStartsWith((MetainfoHandler::AzureusPrivatePropertiesKey,))
            || self.base.pathStartsWith((MetainfoHandler::AzureusPropertiesKey,))
            || self.base.pathStartsWith((MetainfoHandler::InfoKey, MetainfoHandler::CollectionsKey,))
            || self.base.pathStartsWith((MetainfoHandler::InfoKey, MetainfoHandler::FileDurationKey,))
            || self.base.pathStartsWith((MetainfoHandler::InfoKey, MetainfoHandler::ProfilesKey,))
            || self.base.pathStartsWith((MetainfoHandler::LibtorrentResumeKey,))
            || self.base.pathStartsWith((MetainfoHandler::MagnetInfoKey,))
            || self.base.pathStartsWith((MetainfoHandler::NodesKey,)) {
//|             // unused by Transmission
//|         }
        }
//|         else
//|         {
        else {
//|             unhandled = true;
            unhandled = true;
//|         }
        }
//|
//|         if (unhandled)
//|         {
        if unhandled {
//|             tr_logAddWarn(fmt::format("unexpected: path '{}', str '{}'", path(), value));
            // [deviation: torrent_metainfo.003]
            tr_logAddWarn!(bformat!("unexpected: path '{}', str '{}'", B(&self.base.path()), B(value)));
//|         }
        }
//|
//|         return true;
        return true;
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     [[nodiscard]] bool addFile(Context const& context)
//|     {
impl MetainfoHandler {
    // [deviation: torrent_metainfo.014] helper: set EINVAL once (first error wins) and return false
    fn fail_einval(context: &benc::Handler__Context, msg: Vec<u8>) -> bool {
        // SAFETY: context.error points to the error object that outlives the parse, as in upstream.
        let err = unsafe { &mut *context.error };
        if !err.operator_bool() {
            err.set(libc::EINVAL, msg);
        }
        false
    }
    fn addFile(&mut self, context: &benc::Handler__Context) -> bool {
//|         bool ok = true;
        let mut ok = true;
//|
//|         if (std::empty(file_subpath_))
//|         {
        if self.file_subpath_.empty() {
//|             context.error.set(EINVAL, fmt::format("invalid path [{:s}]", file_subpath_));
            // [deviation: torrent_metainfo.004]
            // SAFETY: context.error points to the error object that outlives the parse, as in upstream.
            unsafe { (*context.error).set(libc::EINVAL, bformat!("invalid path [{}]", B(self.file_subpath_.sv()))); }
//|             ok = false;
            ok = false;
//|         }
        }
//|         else
//|         {
        else {
//|             tm_.files_.add(file_subpath_, file_length_);
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
            // [deviation: torrent_metainfo.014] [p6-fix: A07-B1] a total size that overflows u64 is rejected before the file is added
            let Some(new_total) = self.total_size_.checked_add(self.file_length_ as u64) else {
                return MetainfoHandler::fail_einval(context, bformat!("total size overflows: {}", self.file_length_));
            };
            self.total_size_ = new_total;
            // SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
            unsafe { (*self.tm_).files_.add(self.file_subpath_.operator_string_view(), self.file_length_ as u64); }
//|         }
        }
//|
//|         file_length_ = 0;
        self.file_length_ = 0;
//|         // NB: let caller decide how to clear file_tree_.
//|         // if we're in "files" mode we clear it; if in "file tree" we pop it
//|         return ok;
        return ok;
//|     }
    }
}
//|
//|     bool finishInfoDict(Context const& context)
//|     {
impl MetainfoHandler {
    fn finishInfoDict(&mut self, context: &benc::Handler__Context) -> bool {
//|         if (std::empty(info_dict_begin_))
//|         {
        if self.info_dict_begin_.len() == 0 {
//|             context.error.set(EINVAL, "no info_dict found");
            // SAFETY: context.error points to the error object that outlives the parse, as in upstream.
            unsafe { (*context.error).set__3(libc::EINVAL, c"no info_dict found".as_ptr()); }
//|             return false;
            return false;
//|         }
        }
//|
//|         if (!tm_.has_v1_metadata())
//|         {
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
        if !unsafe { (*self.tm_).has_v1_metadata() } {
//|             context.error.set(EINVAL, "missing v1 metadata");
            // SAFETY: context.error points to the error object that outlives the parse, as in upstream.
            unsafe { (*context.error).set__3(libc::EINVAL, c"missing v1 metadata".as_ptr()); }
//|             return false;
            return false;
//|         }
        }
//|
//|         // FIXME: update for hybrid torrents with duplicate info between "file tree" and "files"
//|         // when "file tree" (bittorrent v2) supported
//|         auto sorted_paths = tm_.files_.sorted_by_path();
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
        let sorted_paths = unsafe { (*self.tm_).files_.sorted_by_path() };
//|         if (auto dupe = std::adjacent_find(
//|                 sorted_paths.begin(),
//|                 sorted_paths.end(),
//|                 [](auto const& p1, auto const& p2) { return p1.first == p2.first; });
//|             dupe != sorted_paths.end())
//|         {
        {
            // [gap: stl adjacent_find]
            let dupe: usize = {
                let __pred = |p1: &(Vec<u8>, u64), p2: &(Vec<u8>, u64)| p1.0 == p2.0;
                sorted_paths.windows(2).position(|w| __pred(&w[0], &w[1])).unwrap_or(sorted_paths.len())
            };
            if dupe != sorted_paths.len() {
//|             context.error.set(EINVAL, fmt::format("duplicate path [{:s}]", dupe->first));
                // [deviation: torrent_metainfo.005]
                // SAFETY: context.error points to the error object that outlives the parse, as in upstream.
                unsafe { (*context.error).set(libc::EINVAL, bformat!("duplicate path [{}]", B(&sorted_paths[dupe].0))); }
//|             return false;
                return false;
//|         }
            }
        }
//|
//|         auto root = tr_pathbuf{};
        let mut root = tr_pathbuf::new();
//|         tr_torrent_files::sanitize_subpath(tm_.name_, root);
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
        unsafe { tr_torrent_files::sanitize_subpath(&(*self.tm_).base.name_, &mut root, true); }
//|         if (!std::empty(root))
//|         {
        if !root.empty() {
//|             tm_.files_.insert_subpath_prefix(root);
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
            unsafe { (*self.tm_).files_.insert_subpath_prefix(root.operator_string_view()); }
//|         }
        }
//|
//|         TR_ASSERT(info_dict_begin_[0] == 'd');
// SAFETY: info_dict_begin_ points into the benc input, which outlives the handler, as in upstream.
        TR_ASSERT!(unsafe { (*self.info_dict_begin_)[0] } == b'd');
//|         TR_ASSERT(context.raw().back() == 'e');
        TR_ASSERT!(*context.raw().last().unwrap() == b'e');
//|         char const* const begin = &info_dict_begin_.front();
// [deviation: torrent_metainfo.012]
        let begin: *const u8 = self.info_dict_begin_ as *const u8;
//|         char const* const end = &context.raw().back() + 1;
        // [deviation: torrent_metainfo.012]
        let end: *const u8 = context.token_end_ as *const u8;
//|         auto const info_dict_benc = std::string_view{ begin, size_t(end - begin) };
        // SAFETY: [begin, end) is the info dict inside the benc input, which outlives this call, as in upstream.
        let info_dict_benc: &[u8] = unsafe { slice_from_raw_parts(begin, end.offset_from(begin) as usize) };
//|         auto const hash = tr_sha1::digest(info_dict_benc);
        let hash = tr_sha1::digest((info_dict_benc,));
//|         auto const hash2 = tr_sha256::digest(info_dict_benc);
        let hash2 = tr_sha256::digest((info_dict_benc,));
//|
//|         tm_.info_hash_ = hash;
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
        unsafe { (*self.tm_).base.info_hash_ = hash; }
//|         tm_.info_hash_str_ = tr_sha1_to_string(tm_.info_hash_);
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
        unsafe { (*self.tm_).base.info_hash_str_.operator_move_assign(&mut tr_sha1_to_string(&(*self.tm_).base.info_hash_)); }
//|         tm_.info_hash2_ = hash2;
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
        unsafe { (*self.tm_).base.info_hash2_ = hash2; }
//|         tm_.info_hash2_str_ = tr_sha256_to_string(tm_.info_hash2_);
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
        unsafe { (*self.tm_).base.info_hash2_str_.operator_move_assign(&mut tr_sha256_to_string(&(*self.tm_).base.info_hash2_)); }
//|         tm_.info_dict_size_ = std::size(info_dict_benc);
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
        unsafe { (*self.tm_).info_dict_size_ = info_dict_benc.len() as u64; }
//|         return true;
        return true;
//|     }
    }
}
//|
//|     bool finish(Context const& context)
//|     {
impl MetainfoHandler {
    fn finish(&mut self, context: &benc::Handler__Context) -> bool {
//|         // bittorrent 1.0 spec
//|         // https://www.bittorrent.org/beps/bep_0003.html
//|         //
//|         // "There is also a key 'length' or a key 'files', but not both or neither.
//|         // If 'length' is present then the download represents a single file,
//|         // otherwise it represents a set of files which go in a directory structure.
//|         // In the single file case, 'length' maps to the length of the file in bytes."
//|         if (tm_.file_count() == 0 && length_ != 0 && !std::empty(tm_.name_))
//|         {
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
        if unsafe { (*self.tm_).file_count() == 0 && self.length_ != 0 && !(*self.tm_).base.name_.is_empty() } {
            // [deviation: torrent_metainfo.014] [p6-fix: A07-B1] length_ is already known to be >= 0 (checked in Int64)
//|             tm_.files_.add(tr_torrent_files::sanitize_subpath(tm_.name_), length_);
            // SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
            unsafe { (*self.tm_).files_.add(&tr_torrent_files::sanitize_subpath__2(&(*self.tm_).base.name_, true), self.length_ as u64); }
            self.total_size_ = self.total_size_.saturating_add(self.length_ as u64);
//|         }
        }
//|
//|         if (auto const has_metainfo = tm_.info_dict_size() != 0U; has_metainfo)
//|         {
        {
            // SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
            let has_metainfo = unsafe { (*self.tm_).info_dict_size() } != 0;
            if has_metainfo {
//|             // do some sanity checks to make sure the torrent looks sane
//|             if (tm_.file_count() == 0)
//|             {
                // SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
                if unsafe { (*self.tm_).file_count() } == 0 {
//|                 if (!context.error)
//|                 {
                    // SAFETY: context.error points to the error object that outlives the parse, as in upstream.
                    if !unsafe { (*context.error).operator_bool() } {
//|                     context.error.set(EINVAL, "no files found");
                        // SAFETY: context.error points to the error object that outlives the parse, as in upstream.
                        unsafe { (*context.error).set__3(libc::EINVAL, c"no files found".as_ptr()); }
//|                 }
                    }
//|                 return false;
                    return false;
//|             }
                }
//|
//|             if (piece_size_ == 0U)
//|             {
                if self.piece_size_ == 0 {
//|                 if (!context.error)
//|                 {
                    // SAFETY: context.error points to the error object that outlives the parse, as in upstream.
                    if !unsafe { (*context.error).operator_bool() } {
//|                     context.error.set(EINVAL, fmt::format("invalid 'piece length': {}", piece_size_));
                        // [deviation: torrent_metainfo.006]
                        // SAFETY: context.error points to the error object that outlives the parse, as in upstream.
                        unsafe { (*context.error).set(libc::EINVAL, bformat!("invalid 'piece length': {}", self.piece_size_)); }
//|                 }
                    }
//|                 return false;
                    return false;
//|             }
                }
//|
//|             tm_.block_info_ = tr_block_info{ tm_.files_.total_size(), piece_size_ };
                // [deviation: torrent_metainfo.014] [p6-fix: A07-B3] reject a torrent whose block count does not fit u32
                if self.total_size_.div_ceil(u64::from(tr_block_info::BlockSize)) > u64::from(u32::MAX) {
                    return MetainfoHandler::fail_einval(context, bformat!("torrent too large: {} bytes", self.total_size_));
                }
                // SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
                unsafe { (*self.tm_).block_info_ = tr_block_info::new__2(self.total_size_, self.piece_size_); }
//|             if (tm_.block_info_.piece_count() != std::size(tm_.pieces_))
//|             {
                // SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
                if unsafe { ((*self.tm_).block_info_.piece_count() as usize) != (*self.tm_).pieces_.len() } {
//|                 if (!context.error)
//|                 {
                    // SAFETY: context.error points to the error object that outlives the parse, as in upstream.
                    if !unsafe { (*context.error).operator_bool() } {
//|                     context.error.set(
//|                         EINVAL,
//|                         fmt::format(
//|                             "'pieces' and torrent size mismatch: {}, {}",
//|                             tm_.block_info_.piece_count(),
//|                             std::size(tm_.pieces_)));
                        // [deviation: torrent_metainfo.007]
                        // SAFETY: context.error points to the error object that outlives the parse, as in upstream.
                        unsafe { (*context.error).set(libc::EINVAL, bformat!("'pieces' and torrent size mismatch: {}, {}", (*self.tm_).block_info_.piece_count(), (*self.tm_).pieces_.len())); }
//|                 }
                    }
//|                 return false;
                    return false;
//|             }
                }
//|
//|             return true;
                return true;
//|         }
            }
        }
//|
//|         // no metainfo; might be a Transmission 3.00-style magnet file
//|         auto const ok = tm_.has_magnet_info_hash_;
// SAFETY: tm_ points to the metainfo that outlives this handler, as in upstream.
        let ok = unsafe { (*self.tm_).has_magnet_info_hash_ };
//|         return ok;
        return ok;
//|     }
    }
}
//|
//|     static constexpr std::string_view AcodecKey = "acodec"sv;
impl MetainfoHandler {
    const AcodecKey: &'static [u8] = sv!("acodec");
}
//|     static constexpr std::string_view AnnounceKey = "announce"sv;
impl MetainfoHandler {
    const AnnounceKey: &'static [u8] = sv!("announce");
}
//|     static constexpr std::string_view AnnounceListKey = "announce-list"sv;
impl MetainfoHandler {
    const AnnounceListKey: &'static [u8] = sv!("announce-list");
}
//|     static constexpr std::string_view AttrKey = "attr"sv;
impl MetainfoHandler {
    const AttrKey: &'static [u8] = sv!("attr");
}
//|     static constexpr std::string_view AzureusPrivatePropertiesKey = "azureus_private_properties"sv;
impl MetainfoHandler {
    const AzureusPrivatePropertiesKey: &'static [u8] = sv!("azureus_private_properties");
}
//|     static constexpr std::string_view AzureusPropertiesKey = "azureus_properties"sv;
impl MetainfoHandler {
    const AzureusPropertiesKey: &'static [u8] = sv!("azureus_properties");
}
//|     static constexpr std::string_view ChecksumKey = "checksum"sv;
impl MetainfoHandler {
    const ChecksumKey: &'static [u8] = sv!("checksum");
}
//|     static constexpr std::string_view CollectionsKey = "collections"sv;
impl MetainfoHandler {
    const CollectionsKey: &'static [u8] = sv!("collections");
}
//|     static constexpr std::string_view CommentKey = "comment"sv;
impl MetainfoHandler {
    const CommentKey: &'static [u8] = sv!("comment");
}
//|     static constexpr std::string_view CommentUtf8Key = "comment.utf-8"sv;
impl MetainfoHandler {
    const CommentUtf8Key: &'static [u8] = sv!("comment.utf-8");
}
//|     static constexpr std::string_view Crc32Key = "crc32"sv;
impl MetainfoHandler {
    const Crc32Key: &'static [u8] = sv!("crc32");
}
//|     static constexpr std::string_view CreatedByKey = "created by"sv;
impl MetainfoHandler {
    const CreatedByKey: &'static [u8] = sv!("created by");
}
//|     static constexpr std::string_view CreatedByUtf8Key = "created by.utf-8"sv;
impl MetainfoHandler {
    const CreatedByUtf8Key: &'static [u8] = sv!("created by.utf-8");
}
//|     static constexpr std::string_view CreationDateKey = "creation date"sv;
impl MetainfoHandler {
    const CreationDateKey: &'static [u8] = sv!("creation date");
}
//|     static constexpr std::string_view CrossSeedEntryKey = "cross_seed_entry"sv;
impl MetainfoHandler {
    const CrossSeedEntryKey: &'static [u8] = sv!("cross_seed_entry");
}
//|     static constexpr std::string_view DisplayNameKey = "display-name"sv;
impl MetainfoHandler {
    const DisplayNameKey: &'static [u8] = sv!("display-name");
}
//|     static constexpr std::string_view DurationKey = "duration"sv;
impl MetainfoHandler {
    const DurationKey: &'static [u8] = sv!("duration");
}
//|     static constexpr std::string_view Ed2kKey = "ed2k"sv;
impl MetainfoHandler {
    const Ed2kKey: &'static [u8] = sv!("ed2k");
}
//|     static constexpr std::string_view EncodedRateKey = "encoded rate"sv;
impl MetainfoHandler {
    const EncodedRateKey: &'static [u8] = sv!("encoded rate");
}
//|     static constexpr std::string_view EncodingKey = "encoding"sv;
impl MetainfoHandler {
    const EncodingKey: &'static [u8] = sv!("encoding");
}
//|     static constexpr std::string_view EntropyKey = "entropy"sv;
impl MetainfoHandler {
    const EntropyKey: &'static [u8] = sv!("entropy");
}
//|     static constexpr std::string_view ErrCallbackKey = "err_callback"sv;
impl MetainfoHandler {
    const ErrCallbackKey: &'static [u8] = sv!("err_callback");
}
//|     static constexpr std::string_view FileDurationKey = "file-duration"sv;
impl MetainfoHandler {
    const FileDurationKey: &'static [u8] = sv!("file-duration");
}
//|     static constexpr std::string_view FileMediaKey = "file-media"sv;
impl MetainfoHandler {
    const FileMediaKey: &'static [u8] = sv!("file-media");
}
//|     static constexpr std::string_view FileTreeKey = "file tree"sv;
impl MetainfoHandler {
    const FileTreeKey: &'static [u8] = sv!("file tree");
}
//|     static constexpr std::string_view FilehashKey = "filehash"sv;
impl MetainfoHandler {
    const FilehashKey: &'static [u8] = sv!("filehash");
}
//|     static constexpr std::string_view FilesKey = "files"sv;
impl MetainfoHandler {
    const FilesKey: &'static [u8] = sv!("files");
}
//|     static constexpr std::string_view HeightKey = "height"sv;
impl MetainfoHandler {
    const HeightKey: &'static [u8] = sv!("height");
}
//|     static constexpr std::string_view HttpSeedsKey = "httpseeds"sv;
impl MetainfoHandler {
    const HttpSeedsKey: &'static [u8] = sv!("httpseeds");
}
//|     static constexpr std::string_view InfoKey = "info"sv;
impl MetainfoHandler {
    const InfoKey: &'static [u8] = sv!("info");
}
//|     static constexpr std::string_view InfoHashKey = "info_hash"sv;
impl MetainfoHandler {
    const InfoHashKey: &'static [u8] = sv!("info_hash");
}
//|     static constexpr std::string_view LengthKey = "length"sv;
impl MetainfoHandler {
    const LengthKey: &'static [u8] = sv!("length");
}
//|     static constexpr std::string_view LibtorrentResumeKey = "libtorrent_resume"sv;
impl MetainfoHandler {
    const LibtorrentResumeKey: &'static [u8] = sv!("libtorrent_resume");
}
//|     static constexpr std::string_view LocaleKey = "locale"sv;
impl MetainfoHandler {
    const LocaleKey: &'static [u8] = sv!("locale");
}
//|     static constexpr std::string_view LogCallbackKey = "log_callback"sv;
impl MetainfoHandler {
    const LogCallbackKey: &'static [u8] = sv!("log_callback");
}
//|     static constexpr std::string_view MagnetInfoKey = "magnet-info"sv;
impl MetainfoHandler {
    const MagnetInfoKey: &'static [u8] = sv!("magnet-info");
}
//|     static constexpr std::string_view Md5Key = "md5"sv;
impl MetainfoHandler {
    const Md5Key: &'static [u8] = sv!("md5");
}
//|     static constexpr std::string_view Md5sumKey = "md5sum"sv;
impl MetainfoHandler {
    const Md5sumKey: &'static [u8] = sv!("md5sum");
}
//|     static constexpr std::string_view MetaVersionKey = "meta version"sv;
impl MetainfoHandler {
    const MetaVersionKey: &'static [u8] = sv!("meta version");
}
//|     static constexpr std::string_view MtimeKey = "mtime"sv;
impl MetainfoHandler {
    const MtimeKey: &'static [u8] = sv!("mtime");
}
//|     static constexpr std::string_view NameKey = "name"sv;
impl MetainfoHandler {
    const NameKey: &'static [u8] = sv!("name");
}
//|     static constexpr std::string_view NameUtf8Key = "name.utf-8"sv;
impl MetainfoHandler {
    const NameUtf8Key: &'static [u8] = sv!("name.utf-8");
}
//|     static constexpr std::string_view NodesKey = "nodes"sv;
impl MetainfoHandler {
    const NodesKey: &'static [u8] = sv!("nodes");
}
//|     static constexpr std::string_view PathKey = "path"sv;
impl MetainfoHandler {
    const PathKey: &'static [u8] = sv!("path");
}
//|     static constexpr std::string_view PathUtf8Key = "path.utf-8"sv;
impl MetainfoHandler {
    const PathUtf8Key: &'static [u8] = sv!("path.utf-8");
}
//|     static constexpr std::string_view PieceLayersKey = "piece layers"sv;
impl MetainfoHandler {
    const PieceLayersKey: &'static [u8] = sv!("piece layers");
}
//|     static constexpr std::string_view PieceLengthKey = "piece length"sv;
impl MetainfoHandler {
    const PieceLengthKey: &'static [u8] = sv!("piece length");
}
//|     static constexpr std::string_view PiecesKey = "pieces"sv;
impl MetainfoHandler {
    const PiecesKey: &'static [u8] = sv!("pieces");
}
//|     static constexpr std::string_view PiecesRootKey = "pieces root"sv;
impl MetainfoHandler {
    const PiecesRootKey: &'static [u8] = sv!("pieces root");
}
//|     static constexpr std::string_view PrivateKey = "private"sv;
impl MetainfoHandler {
    const PrivateKey: &'static [u8] = sv!("private");
}
//|     static constexpr std::string_view ProfilesKey = "profiles"sv;
impl MetainfoHandler {
    const ProfilesKey: &'static [u8] = sv!("profiles");
}
//|     static constexpr std::string_view PublisherKey = "publisher"sv;
impl MetainfoHandler {
    const PublisherKey: &'static [u8] = sv!("publisher");
}
//|     static constexpr std::string_view PublisherUtf8Key = "publisher.utf-8"sv;
impl MetainfoHandler {
    const PublisherUtf8Key: &'static [u8] = sv!("publisher.utf-8");
}
//|     static constexpr std::string_view PublisherUrlKey = "publisher-url"sv;
impl MetainfoHandler {
    const PublisherUrlKey: &'static [u8] = sv!("publisher-url");
}
//|     static constexpr std::string_view PublisherUrlUtf8Key = "publisher-url.utf-8"sv;
impl MetainfoHandler {
    const PublisherUrlUtf8Key: &'static [u8] = sv!("publisher-url.utf-8");
}
//|     static constexpr std::string_view Sha1Key = "sha1"sv;
impl MetainfoHandler {
    const Sha1Key: &'static [u8] = sv!("sha1");
}
//|     static constexpr std::string_view SourceKey = "source"sv;
impl MetainfoHandler {
    const SourceKey: &'static [u8] = sv!("source");
}
//|     static constexpr std::string_view TitleKey = "title"sv;
impl MetainfoHandler {
    const TitleKey: &'static [u8] = sv!("title");
}
//|     static constexpr std::string_view UidKey = "uid"sv;
impl MetainfoHandler {
    const UidKey: &'static [u8] = sv!("uid");
}
//|     static constexpr std::string_view UniqueKey = "unique"sv;
impl MetainfoHandler {
    const UniqueKey: &'static [u8] = sv!("unique");
}
//|     static constexpr std::string_view UrlListKey = "url-list"sv;
impl MetainfoHandler {
    const UrlListKey: &'static [u8] = sv!("url-list");
}
//|     static constexpr std::string_view VcodecKey = "vcodec"sv;
impl MetainfoHandler {
    const VcodecKey: &'static [u8] = sv!("vcodec");
}
//|     static constexpr std::string_view WidthKey = "width"sv;
impl MetainfoHandler {
    const WidthKey: &'static [u8] = sv!("width");
}
//|     static constexpr std::string_view XCrossSeedKey = "x_cross_seed"sv;
impl MetainfoHandler {
    const XCrossSeedKey: &'static [u8] = sv!("x_cross_seed");
}
//| };
#[repr(C)]
pub struct MetainfoHandler {
    pub base: MetainfoHandler__BasicHandler,
    pub tm_: *mut tr_torrent_metainfo,
    pub piece_size_: u32,
    pub length_: i64,
    pub encoding_: Vec<u8>,
    // [gap: stored string_view]
    pub info_dict_begin_: *const [u8],
    pub tier_: tr_tracker_tier_t,
    pub file_subpath_: tr_pathbuf,
    pub file_length_: i64,
    // [deviation: torrent_metainfo.014] safe running sum of the sizes passed to files_.add (equals files_.total_size())
    pub total_size_: u64,
    pub state_: MetainfoHandler__State,
}
impl benc::Handler for MetainfoHandler {
    fn Int64(&mut self, a: i64, context: &benc::Handler__Context) -> bool {
        MetainfoHandler::Int64(self, a, context)
    }
    fn String(&mut self, a: &[u8], context: &benc::Handler__Context) -> bool {
        MetainfoHandler::String(self, a, context)
    }
    fn StartDict(&mut self, context: &benc::Handler__Context) -> bool {
        MetainfoHandler::StartDict(self, context)
    }
    fn Key(&mut self, a: &[u8], context: &benc::Handler__Context) -> bool {
        MetainfoHandler::Key(self, a, context)
    }
    fn EndDict(&mut self, context: &benc::Handler__Context) -> bool {
        MetainfoHandler::EndDict(self, context)
    }
    fn StartArray(&mut self, context: &benc::Handler__Context) -> bool {
        MetainfoHandler::StartArray(self, context)
    }
    fn EndArray(&mut self, context: &benc::Handler__Context) -> bool {
        MetainfoHandler::EndArray(self, context)
    }
}
//|
//| bool tr_torrent_metainfo::parse_benc(std::string_view benc, tr_error* error)
//| {
impl tr_torrent_metainfo {
    pub fn parse_benc(&mut self, benc: &[u8], error: Option<&mut tr_error>) -> bool {
//|     // Reset the object to avoid accidentally failing checks
//|     // because of the old data
//|     *this = tr_torrent_metainfo{};
        *self = tr_torrent_metainfo::new();
//|
//|     auto stack = transmission::benc::ParserStack<MaxBencDepth>{};
        let mut stack = benc::ParserStack::<{ MaxBencDepth as usize }>::new();
//|     auto handler = MetainfoHandler{ *this };
        let mut handler = MetainfoHandler::new(self);
//|
//|     auto local_error = tr_error{};
        let mut local_error = tr_error::new();
//|     if (error == nullptr)
//|     {
        // [deviation: torrent_metainfo.008]
        let error: &mut tr_error = if error.is_none() {
//|         error = &local_error;
            &mut local_error
//|     }
        } else {
            error.unwrap()
        };
//|
//|     auto const ok = transmission::benc::parse(benc, stack, handler, nullptr, error);
        let ok = benc::parse(benc, &mut stack, &mut handler, None, Some(&mut *error));
//|
//|     if (*error)
//|     {
        if error.operator_bool() {
//|         tr_logAddError(fmt::format("{} ({})", error->message(), error->code()));
            // [deviation: torrent_metainfo.009]
            tr_logAddError!(bformat!("{} ({})", B(error.message()), error.code()));
//|     }
        }
//|
//|     if (!ok)
//|     {
        if !ok {
//|         return false;
            return false;
//|     }
        }
//|
//|     if (std::empty(name_))
//|     {
        if self.base.name_.is_empty() {
//|         // TODO from first file
//|     }
        }
//|
//|     return true;
        return true;
//| }
    }
}
//|
//| bool tr_torrent_metainfo::parse_torrent_file(std::string_view filename, std::vector<char>* contents, tr_error* error)
//| {
impl tr_torrent_metainfo {
    pub fn parse_torrent_file(&mut self, filename: &[u8], contents: Option<&mut Vec<u8>>, mut error: Option<&mut tr_error>) -> bool {
//|     auto local_contents = std::vector<char>{};
        let mut local_contents: Vec<u8> = Vec::new();
//|
//|     if (contents == nullptr)
//|     {
        // [deviation: torrent_metainfo.010]
        let contents: &mut Vec<u8> = if contents.is_none() {
//|         contents = &local_contents;
            &mut local_contents
//|     }
        } else {
            contents.unwrap()
        };
//|
//|     return tr_file_read(filename, *contents, error) && parse_benc({ std::data(*contents), std::size(*contents) }, error);
        return tr_file_read(filename, &mut *contents, error.as_deref_mut()) && self.parse_benc(&contents[..], error.as_deref_mut());
//| }
    }
}
//|
//| std::string tr_torrent_metainfo::make_filename(
//|     std::string_view dirname,
//|     std::string_view name,
//|     std::string_view info_hash_string,
//|     BasenameFormat format,
//|     std::string_view suffix)
//| {
impl tr_torrent_metainfo {
    fn make_filename(dirname: &[u8], name: &[u8], info_hash_string: &[u8], format: tr_torrent_metainfo__BasenameFormat, suffix: &[u8]) -> Vec<u8> {
//|     // `[${dirname}/]${name}.${info_hash}${suffix}`
//|     // `[${dirname}/]${info_hash}${suffix}`
//|     auto filename = std::empty(dirname) ? tr_pathbuf{} : tr_pathbuf{ dirname, '/' };
        let mut filename = if dirname.is_empty() { tr_pathbuf::new() } else { tr_pathbuf::new__2((dirname, &b'/')) };
//|     if (format == BasenameFormat::Hash)
//|     {
        if format == tr_torrent_metainfo__BasenameFormat::Hash {
//|         filename.append(info_hash_string);
            filename.append__2(&info_hash_string);
//|     }
        }
//|     else
//|     {
        else {
//|         filename.append(name, '.', info_hash_string.substr(0, 16));
            filename.append__4((name, &b'.', &info_hash_string[0..std::cmp::min(16, info_hash_string.len())]));
//|     }
        }
//|     filename.append(suffix);
        filename.append__2(&suffix);
//|     return std::string{ filename.sv() };
        return filename.sv().to_vec();
//| }
    }
}
//|
//| bool tr_torrent_metainfo::migrate_file(
//|     std::string_view dirname,
//|     std::string_view name,
//|     std::string_view info_hash_string,
//|     std::string_view suffix)
//| {
impl tr_torrent_metainfo {
    pub fn migrate_file(dirname: &[u8], name: &[u8], info_hash_string: &[u8], suffix: &[u8]) -> bool {
//|     auto const old_filename = make_filename(dirname, name, info_hash_string, BasenameFormat::NameAndPartialHash, suffix);
        let old_filename = tr_torrent_metainfo::make_filename(dirname, name, info_hash_string, tr_torrent_metainfo__BasenameFormat::NameAndPartialHash, suffix);
//|     if (!tr_sys_path_exists(old_filename))
//|     {
        if !tr_sys_path_exists__2(&old_filename, None) {
//|         return false;
            return false;
//|     }
        }
//|
//|     auto const new_filename = make_filename(dirname, name, info_hash_string, BasenameFormat::Hash, suffix);
        let new_filename = tr_torrent_metainfo::make_filename(dirname, name, info_hash_string, tr_torrent_metainfo__BasenameFormat::Hash, suffix);
//|     if (tr_sys_path_exists(new_filename))
//|     {
        if tr_sys_path_exists__2(&new_filename, None) {
//|         tr_sys_path_remove(old_filename);
            tr_sys_path_remove__2(&old_filename, None);
//|         return false;
            return false;
//|     }
        }
//|
//|     auto const renamed = tr_sys_path_rename(old_filename, new_filename);
        let renamed = tr_sys_path_rename__2(&old_filename, &new_filename, None);
//|     if (!renamed)
//|     {
        // [upstream-bug: UB-torrent_metainfo-001]
        // [deviation: torrent_metainfo.016] [p6-fix: UB-torrent_metainfo-001] a failed rename returns false (upstream returns true)
        if !renamed {
//|         tr_logAddError(
//|             fmt::format(
//|                 fmt::runtime(_("Migrated torrent file from '{old_path}' to '{path}'")),
//|                 fmt::arg("old_path", old_filename),
//|                 fmt::arg("path", new_filename)),
//|             name);
            // [deviation: torrent_metainfo.011]
            tr_logAddError!(fmt_runtime(__!(b"Migrated torrent file from '{old_path}' to '{path}'"), &[("old_path", &B(&old_filename) as &dyn std::fmt::Display), ("path", &B(&new_filename) as &dyn std::fmt::Display)]), name);
//|         return true;
            return renamed;
//|     }
        }
//|
//|     return renamed;
        return renamed;
//| }
    }
}
//|
//| void tr_torrent_metainfo::remove_file(
//|     std::string_view dirname,
//|     std::string_view name,
//|     std::string_view info_hash_string,
//|     std::string_view suffix)
//| {
impl tr_torrent_metainfo {
    pub fn remove_file(dirname: &[u8], name: &[u8], info_hash_string: &[u8], suffix: &[u8]) {
//|     auto filename = make_filename(dirname, name, info_hash_string, BasenameFormat::NameAndPartialHash, suffix);
        let mut filename = tr_torrent_metainfo::make_filename(dirname, name, info_hash_string, tr_torrent_metainfo__BasenameFormat::NameAndPartialHash, suffix);
//|     tr_sys_path_remove(filename, nullptr);
        tr_sys_path_remove__2(&filename, None);
//|
//|     filename = make_filename(dirname, name, info_hash_string, BasenameFormat::Hash, suffix);
        filename = tr_torrent_metainfo::make_filename(dirname, name, info_hash_string, tr_torrent_metainfo__BasenameFormat::Hash, suffix);
//|     tr_sys_path_remove(filename, nullptr);
        tr_sys_path_remove__2(&filename, None);
//| }
    }
}
