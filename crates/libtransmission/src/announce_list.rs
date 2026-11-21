use crate::*;
use std::ffi::c_char;
//@ upstream: libtransmission/announce-list.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <cstddef> // size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <optional>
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
//| #include "libtransmission/interned-string.h"
use crate::interned_string::*;
//| #include "libtransmission/tr-macros.h" // TR_CONSTEXPR20
use crate::tr_macros::*;
//| #include "libtransmission/variant.h"
use crate::variant::*;
//| #include "libtransmission/web-utils.h"
use crate::web_utils::*;
//|
//| struct tr_error;
// [no-equivalent: forward declaration]
//| struct tr_url_parsed_t;
// [no-equivalent: forward declaration]
//|
//| class tr_announce_list
//| {
//| public:
// [no-equivalent: access specifier]
//|     struct tracker_info
//|     {
//|         tr_interned_string announce;
// [no-equivalent: field; see struct tr_announce_list__tracker_info below]
//|         tr_interned_string scrape;
// [no-equivalent: field; see struct tr_announce_list__tracker_info below]
//|         tr_url_parsed_t announce_parsed;
// [no-equivalent: field; see struct tr_announce_list__tracker_info below]
//|         tr_tracker_tier_t tier = 0;
// [no-equivalent: field; see struct tr_announce_list__tracker_info below]
//|         tr_tracker_id_t id = 0;
// [no-equivalent: field; see struct tr_announce_list__tracker_info below]
//|
//|         [[nodiscard]] constexpr int compare(tracker_info const& that) const noexcept // <=>
//|         {
impl tr_announce_list__tracker_info {
    pub fn compare(&self, that: &tr_announce_list__tracker_info) -> i32 {
//|             if (this->tier != that.tier)
//|             {
        if self.tier != that.tier {
//|                 return this->tier < that.tier ? -1 : 1;
            return if self.tier < that.tier { -1 } else { 1 };
//|             }
        }
//|
//|             if (int const i{ this->announce.compare(that.announce) }; i != 0)
//|             {
        { let i: i32 = self.announce.compare(&that.announce); if i != 0 {
//|                 return i;
            return i;
//|             }
        } }
//|
//|             return 0;
        return 0;
//|         }
    }
}
//|
//|         [[nodiscard]] constexpr bool operator<(tracker_info const& that) const noexcept
//|         {
impl tr_announce_list__tracker_info {
    pub fn operator_lt(&self, that: &tr_announce_list__tracker_info) -> bool {
//|             return compare(that) < 0;
        return self.compare(that) < 0;
//|         }
    }
}
//|
//|         [[nodiscard]] constexpr bool operator==(tracker_info const& that) const noexcept
//|         {
impl tr_announce_list__tracker_info {
    pub fn operator_eq(&self, that: &tr_announce_list__tracker_info) -> bool {
//|             return compare(that) == 0;
        return self.compare(that) == 0;
//|         }
    }
}
//|     };
#[derive(Clone, Copy, Debug, Default)]
pub struct tr_announce_list__tracker_info {
    pub announce: tr_interned_string,
    pub scrape: tr_interned_string,
    pub announce_parsed: tr_url_parsed_t,
    pub tier: tr_tracker_tier_t,
    pub id: tr_tracker_id_t,
}
impl tr_announce_list__tracker_info {
    pub fn new() -> Self {
        Self::default()
    }
}
impl PartialEq for tr_announce_list__tracker_info {
    fn eq(&self, other: &Self) -> bool { self.operator_eq(other) }
}
impl Eq for tr_announce_list__tracker_info {}
impl PartialOrd for tr_announce_list__tracker_info {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> { Some(self.cmp(other)) }
}
impl Ord for tr_announce_list__tracker_info {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering { self.compare(other).cmp(&0) }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     using trackers_t = std::vector<tracker_info>;
pub type tr_announce_list__trackers_t = Vec<tr_announce_list__tracker_info>;
//|
//| public:
// [no-equivalent: access specifier]
//|     [[nodiscard]] TR_CONSTEXPR20 auto begin() const noexcept
//|     {
impl tr_announce_list {
    pub fn begin(&self) -> usize {
//|         return std::begin(trackers_);
        return 0;
//|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto end() const noexcept
//|     {
impl tr_announce_list {
    pub fn end(&self) -> usize {
//|         return std::end(trackers_);
        return self.trackers_.len();
//|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 bool empty() const noexcept
//|     {
impl tr_announce_list {
    pub fn empty(&self) -> bool {
//|         return std::empty(trackers_);
        return self.trackers_.is_empty();
//|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 size_t size() const noexcept
//|     {
impl tr_announce_list {
    pub fn size(&self) -> usize {
//|         return std::size(trackers_);
        return self.trackers_.len();
//|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 tracker_info const& at(size_t i) const
//|     {
impl tr_announce_list {
    pub fn at(&self, i: usize) -> &tr_announce_list__tracker_info {
//|         return trackers_.at(i);
        return &self.trackers_[i];
//|     }
    }
}
//|
//|     [[nodiscard]] tr_tracker_tier_t nextTier() const;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] TR_CONSTEXPR20 bool operator==(tr_announce_list const& that) const
//|     {
impl tr_announce_list {
    pub fn operator_eq(&self, that: &tr_announce_list) -> bool {
//|         return trackers_ == that.trackers_;
        return self.trackers_ == that.trackers_;
//|     }
    }
}
//|
//|     [[nodiscard]] bool operator!=(tr_announce_list const& that) const
//|     {
impl tr_announce_list {
    pub fn operator_ne(&self, that: &tr_announce_list) -> bool {
//|         return trackers_ != that.trackers_;
        return self.trackers_ != that.trackers_;
//|     }
    }
}
//|
//|     void add_to_map(tr_variant::Map& setme) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     bool add(std::string_view announce_url)
//|     {
impl tr_announce_list {
    pub fn add(&mut self, announce_url: &[u8]) -> bool {
//|         return add(announce_url, this->nextTier());
        return self.add__2(announce_url, self.nextTier());
//|     }
    }
}
//|
//|     bool add(std::string_view announce_url, tr_tracker_tier_t tier);
// [no-equivalent: declaration; definition in source section]
//|     void add(tr_announce_list const& src);
// [no-equivalent: declaration; definition in source section]
//|     bool remove(std::string_view announce_url);
// [no-equivalent: declaration; definition in source section]
//|     bool remove(tr_tracker_id_t id);
// [no-equivalent: declaration; definition in source section]
//|     bool replace(tr_tracker_id_t id, std::string_view announce_url_sv);
// [no-equivalent: declaration; definition in source section]
//|     size_t set(char const* const* announce_urls, tr_tracker_tier_t const* tiers, size_t n);
// [no-equivalent: declaration; definition in source section]
//|
//|     TR_CONSTEXPR20 void clear()
//|     {
impl tr_announce_list {
    pub fn clear(&mut self) {
//|         trackers_.clear();
        self.trackers_.clear();
//|     }
    }
}
//|
//|     /**
//|      * Populate the announce list from a text string.
//|      * - One announce URL per line
//|      * - Blank line denotes a new tier
//|      */
//|     bool parse(std::string_view text);
// [no-equivalent: declaration; definition in source section]
//|     [[nodiscard]] std::string to_string() const;
// [no-equivalent: declaration; definition in source section]
//|
//|     bool save(std::string_view torrent_file, tr_error* error = nullptr) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] static std::optional<std::string> announce_to_scrape(std::string_view announce);
// [no-equivalent: declaration; definition in source section]
//|
//| private:
// [no-equivalent: access specifier]
//|     [[nodiscard]] tr_variant to_tiers_variant() const;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] tr_tracker_tier_t get_tier(tr_tracker_tier_t tier, tr_url_parsed_t const& announce) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] bool can_add(tr_url_parsed_t const& announce) const noexcept;
// [no-equivalent: declaration; definition in source section]
//|     static tr_tracker_id_t next_unique_id();
// [no-equivalent: declaration; definition in source section]
//|     trackers_t::iterator find(std::string_view announce);
// [no-equivalent: declaration; definition in source section]
//|     trackers_t::iterator find(tr_tracker_id_t id);
// [no-equivalent: declaration; definition in source section]
//|
//|     trackers_t trackers_;
// [no-equivalent: field; see struct tr_announce_list below]
//| };
#[derive(Clone, Debug, Default)]
pub struct tr_announce_list {
    trackers_: tr_announce_list__trackers_t,
}
impl tr_announce_list {
    pub fn new() -> Self {
        Self::default()
    }
}
impl tr_announce_list {
    /// The URL validation prelude of `add` and `replace`: the URL parses as a tracker URL and is not already in the list.
    fn is_addable(&self, announce_url: &[u8]) -> bool {
        tr_urlParseTracker(announce_url).is_some_and(|announce| self.can_add(&announce))
    }
    pub fn iter(&self) -> std::slice::Iter<'_, tr_announce_list__tracker_info> {
        self.trackers_.iter()
    }
}

//@ upstream: libtransmission/announce-list.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <small/map.hpp>
// [no-equivalent: replaced library small]
use crate::shim::*;
//|
//| #include "libtransmission/transmission.h"
// [no-equivalent: already imported]
//|
//| #include "libtransmission/announce-list.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/error.h"
use crate::error::*;
//| #include "libtransmission/quark.h"
use crate::quark::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//| #include "libtransmission/variant.h"
// [no-equivalent: already imported]
//| #include "libtransmission/web-utils.h"
// [no-equivalent: already imported]
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| size_t tr_announce_list::set(char const* const* announce_urls, tr_tracker_tier_t const* tiers, size_t n)
//| {
impl tr_announce_list {
    // BUG-24 (ANNOUNCER-B8, suggested DEV announce_list.NNN): C++ takes (urls*, tiers*, n) and trusts n; here the slices carry the length, so n is the shorter of the two
    // [deviation: announce_list.002]
    pub fn set(&mut self, announce_urls: &[&std::ffi::CStr], tiers: &[tr_tracker_tier_t]) -> usize {
//|     trackers_.clear();
        self.trackers_.clear();
//|
//|     for (size_t i = 0; i < n; ++i)
//|     {
        for (url, tier) in announce_urls.iter().zip(tiers.iter()) {
//|         add(announce_urls[i], tiers[i]);
            self.add__2(url.to_bytes(), *tier);
//|     }
        }
//|
//|     return size();
        return self.size();
//| }
    }
}
//|
//| bool tr_announce_list::remove(std::string_view announce_url)
//| {
impl tr_announce_list {
    pub fn remove(&mut self, announce_url: &[u8]) -> bool {
//|     auto const it = find(announce_url);
        let it = self.find(announce_url);
//|     if (it == std::end(trackers_))
//|     {
        let Some(it) = it else {
//|         return false;
            return false;
//|     }
        };
//|
//|     trackers_.erase(it);
        self.trackers_.remove(it);
//|     return true;
        return true;
//| }
    }
}
//|
//| bool tr_announce_list::remove(tr_tracker_id_t id)
//| {
impl tr_announce_list {
    pub fn remove__2(&mut self, id: tr_tracker_id_t) -> bool {
//|     auto it = find(id);
        let it = self.find__2(id);
//|     if (it == std::end(trackers_))
//|     {
        let Some(it) = it else {
//|         return false;
            return false;
//|     }
        };
//|
//|     trackers_.erase(it);
        self.trackers_.remove(it);
//|     return true;
        return true;
//| }
    }
}
//|
//| bool tr_announce_list::replace(tr_tracker_id_t id, std::string_view announce_url_sv)
//| {
impl tr_announce_list {
    pub fn replace(&mut self, id: tr_tracker_id_t, announce_url_sv: &[u8]) -> bool {
//|     if (auto const announce = tr_urlParseTracker(announce_url_sv); !announce || !can_add(*announce))
//|     {
        if !self.is_addable(announce_url_sv) {
//|         return false;
            return false;
//|     }
        }
//|
//|     auto it = find(id);
        let it = self.find__2(id);
//|     if (it == std::end(trackers_))
//|     {
        let Some(it) = it else {
//|         return false;
            return false;
//|     }
        };
//|
//|     auto const tier = it->tier;
        let tier = self.trackers_[it].tier;
//|     trackers_.erase(it);
        self.trackers_.remove(it);
//|     return add(announce_url_sv, tier);
        return self.add__2(announce_url_sv, tier);
//| }
    }
}
//|
//| bool tr_announce_list::add(std::string_view announce_url, tr_tracker_tier_t tier)
//| {
impl tr_announce_list {
    pub fn add__2(&mut self, announce_url: &[u8], tier: tr_tracker_tier_t) -> bool {
//|     // Make sure the announce URL is usable before we intern it.
//|     if (auto const announce = tr_urlParseTracker(announce_url); !announce || !can_add(*announce))
//|     {
        if !self.is_addable(announce_url) {
//|         return false;
            return false;
//|     }
        }
//|
//|     // Parse again with the interned string so that `parsed` fields all
//|     // point to the interned addresses. This second call should never
//|     // fail, but check anyway to make the linter happy.
//|     auto const announce_interned = tr_interned_string{ announce_url };
        let announce_interned = tr_interned_string::new__3(announce_url);
//|     auto const parsed = tr_urlParseTracker(announce_interned.sv());
        let parsed = tr_urlParseTracker(announce_interned.sv());
//|     if (!parsed)
//|     {
        if !parsed.is_some() {
//|         return false;
            return false;
//|     }
        }
//|
//|     auto tracker = tracker_info{};
        let mut tracker = tr_announce_list__tracker_info::new();
//|     tracker.announce = announce_interned;
        tracker.announce = announce_interned;
//|     tracker.announce_parsed = *parsed;
        tracker.announce_parsed = parsed.as_ref().unwrap().clone();
//|     tracker.tier = get_tier(tier, *parsed);
        tracker.tier = self.get_tier(tier, parsed.as_ref().unwrap());
//|     tracker.id = next_unique_id();
        tracker.id = tr_announce_list::next_unique_id();
//|
//|     if (auto const scrape_str = announce_to_scrape(tracker.announce.sv()); scrape_str)
//|     {
        if let Some(scrape_str) = tr_announce_list::announce_to_scrape(tracker.announce.sv()) {
//|         tracker.scrape = *scrape_str;
            tracker.scrape.operator_assign__2(&scrape_str);
//|     }
        }
//|
//|     auto const it = std::lower_bound(std::begin(trackers_), std::end(trackers_), tracker);
        let it = self.trackers_.partition_point(|e| *e < tracker);
//|     trackers_.insert(it, tracker);
        self.trackers_.insert(it, tracker);
//|
//|     return true;
        return true;
//| }
    }
}
//|
//| void tr_announce_list::add(tr_announce_list const& src)
//| {
impl tr_announce_list {
    pub fn add__3(&mut self, src: &tr_announce_list) {
//|     if (std::empty(src))
//|     {
        if src.empty() {
//|         return;
            return;
//|     }
        }
//|
//|     auto src_tier = src.at(0).tier;
        let mut src_tier = src.at(0).tier;
//|     auto& tgt = *this;
        let tgt = &mut *self;
//|     auto tgt_tier = tgt.nextTier();
        let mut tgt_tier = tgt.nextTier();
//|
//|     for (auto const& tracker : src)
//|     {
        for tracker in src.iter() {
//|         if (src_tier != tracker.tier)
//|         {
            if src_tier != tracker.tier {
//|             src_tier = tracker.tier;
                src_tier = tracker.tier;
//|             ++tgt_tier;
                tgt_tier = tgt_tier.wrapping_add(1);
//|         }
            }
//|
//|         tgt.add(tracker.announce.sv(), tgt_tier);
            tgt.add__2(tracker.announce.sv(), tgt_tier);
//|     }
        }
//| }
    }
}
//|
//| std::optional<std::string> tr_announce_list::announce_to_scrape(std::string_view announce)
//| {
impl tr_announce_list {
    pub fn announce_to_scrape(announce: &[u8]) -> Option<Vec<u8>> {
//|     // To derive the scrape URL use the following steps:
//|     // Begin with the announce URL. Find the last '/' in it.
//|     // If the text immediately following that '/' isn't 'announce'
//|     // it will be taken as a sign that that tracker doesn't support
//|     // the scrape convention. If it does, substitute 'scrape' for
//|     // 'announce' to find the scrape page.
//|     auto constexpr Oldval = "/announce"sv;
        const Oldval: &[u8] = sv!("/announce");
//|     auto constexpr Newval = "/scrape"sv;
        const Newval: &[u8] = sv!("/scrape");
//|     if (auto pos = announce.rfind(Oldval.front()); pos != std::string_view::npos && announce.find(Oldval, pos) == pos)
//|     {
        if let Some(pos) = announce.iter().rposition(|c| *c == Oldval[0]).filter(|&pos| announce[pos..].starts_with(Oldval)) {
//|         return std::string{ announce }.replace(pos, std::size(Oldval), Newval);
            return Some([&announce[..pos], Newval, &announce[pos + Oldval.len()..]].concat());
//|     }
        }
//|
//|     // some torrents with UDP announce URLs don't have /announce
//|     if (tr_strv_starts_with(announce, "udp:"sv))
//|     {
        if tr_strv_starts_with__2(announce, sv!("udp:")) {
//|         return std::string{ announce };
            return Some(announce.to_vec());
//|     }
        }
//|
//|     return {};
        return None;
//| }
    }
}
//|
//| tr_tracker_tier_t tr_announce_list::nextTier() const
//| {
impl tr_announce_list {
    pub fn nextTier(&self) -> tr_tracker_tier_t {
//|     return std::empty(trackers_) ? 0 : trackers_.back().tier + 1;
        return self.trackers_.last().map_or(0, |t| t.tier.wrapping_add(1));
//| }
    }
}
//|
//| tr_tracker_id_t tr_announce_list::next_unique_id()
//| {
impl tr_announce_list {
    fn next_unique_id() -> tr_tracker_id_t {
//|     static tr_tracker_id_t id = 0;
        // [upstream-bug: UB-announce_list-001]
        static id: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
//|     return id++;
        return id.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
//| }
    }
}
//|
//| tr_announce_list::trackers_t::iterator tr_announce_list::find(tr_tracker_id_t id)
//| {
impl tr_announce_list {
    fn find__2(&self, id: tr_tracker_id_t) -> Option<usize> {
//|     auto const test = [&id](auto const& tracker)
//|     {
        let test = |tracker: &tr_announce_list__tracker_info| {
//|         return tracker.id == id;
            return tracker.id == id;
//|     };
        };
//|     return std::find_if(std::begin(trackers_), std::end(trackers_), test);
        return self.trackers_.iter().position(test);
//| }
    }
}
//|
//| tr_announce_list::trackers_t::iterator tr_announce_list::find(std::string_view announce)
//| {
impl tr_announce_list {
    fn find(&self, announce: &[u8]) -> Option<usize> {
//|     auto const test = [&announce](auto const& tracker)
//|     {
        let test = |tracker: &tr_announce_list__tracker_info| {
//|         return announce == tracker.announce.sv();
            return announce == tracker.announce.sv();
//|     };
        };
//|     return std::find_if(std::begin(trackers_), std::end(trackers_), test);
        return self.trackers_.iter().position(test);
//| }
    }
}
//|
//| // if two announce URLs differ only by scheme, put them in the same tier.
//| // (note: this can leave gaps in the `tier` values, but since the calling
//| // function doesn't care, there's no point in removing the gaps...)
//| tr_tracker_tier_t tr_announce_list::get_tier(tr_tracker_tier_t tier, tr_url_parsed_t const& announce) const
//| {
impl tr_announce_list {
    fn get_tier(&self, tier: tr_tracker_tier_t, announce: &tr_url_parsed_t) -> tr_tracker_tier_t {
//|     auto const is_sibling = [&announce](auto const& tracker)
//|     {
        let is_sibling = |tracker: &tr_announce_list__tracker_info| {
//|         auto const tracker_announce = tracker.announce.sv();
            let tracker_announce = tracker.announce.sv();
//|
//|         // fast test to avoid tr_urlParse()ing most trackers
//|         if (!tr_strv_contains(tracker_announce, announce.host))
//|         {
            if !tr_strv_contains(tracker_announce, url_view(announce.host)) {
//|             return false;
                return false;
//|         }
            }
//|
//|         auto const candidate = tr_urlParse(tracker_announce);
            // [upstream-bug: UB-announce_list-002]
            let candidate = &tracker.announce_parsed;
//|         return candidate->host == announce.host && candidate->path == announce.path;
            return url_view(candidate.host) == url_view(announce.host) && url_view(candidate.path) == url_view(announce.path);
//|     };
        };
//|
//|     auto const it = std::find_if(std::begin(trackers_), std::end(trackers_), is_sibling);
        let it = self.trackers_.iter().find(|t| is_sibling(t));
//|     return it != std::end(trackers_) ? it->tier : tier;
        return it.map_or(tier, |t| t.tier);
//| }
    }
}
//|
//| bool tr_announce_list::can_add(tr_url_parsed_t const& announce) const noexcept
//| {
impl tr_announce_list {
    fn can_add(&self, announce: &tr_url_parsed_t) -> bool {
//|     // looking at components instead of the full original URL lets
//|     // us weed out implicit-vs-explicit port duplicates e.g.
//|     // "http://tracker/announce" + "http://tracker:80/announce"
//|     auto const is_same = [&announce](auto const& tracker)
//|     {
        let is_same = |tracker: &tr_announce_list__tracker_info| {
//|         auto const tracker_announce = tracker.announce.sv();
            let tracker_announce = tracker.announce.sv();
//|
//|         // fast test to avoid tr_urlParse()ing most trackers
//|         if (!tr_strv_contains(tracker_announce, announce.host))
//|         {
            if !tr_strv_contains(tracker_announce, url_view(announce.host)) {
//|             return false;
                return false;
//|         }
            }
//|
//|         auto const tracker_parsed = tr_urlParse(tracker_announce);
            // [upstream-bug: UB-announce_list-003]
            let tracker_parsed = &tracker.announce_parsed;
//|         return tracker_parsed->scheme == announce.scheme && tracker_parsed->host == announce.host &&
//|             tracker_parsed->port == announce.port && tracker_parsed->path == announce.path &&
//|             tracker_parsed->query == announce.query;
            return url_view(tracker_parsed.scheme) == url_view(announce.scheme) && url_view(tracker_parsed.host) == url_view(announce.host) &&
                tracker_parsed.port == announce.port && url_view(tracker_parsed.path) == url_view(announce.path) &&
                url_view(tracker_parsed.query) == url_view(announce.query);
//|     };
        };
//|     return std::none_of(std::begin(trackers_), std::end(trackers_), is_same);
        return !self.trackers_.iter().any(is_same);
//| }
    }
}
//|
//| tr_variant tr_announce_list::to_tiers_variant() const
//| {
impl tr_announce_list {
    fn to_tiers_variant(&self) -> tr_variant {
//|     TR_ASSERT(size() > 1U);
        TR_ASSERT!(self.size() > 1);
//|
//|     auto tiers_map = small::map<tr_tracker_tier_t, tr_variant::Vector>{};
        // [deviation: announce_list.001]
        let mut tiers_map: std::collections::BTreeMap<tr_tracker_tier_t, tr_variant__Vector> = std::collections::BTreeMap::new();
//|     for (auto const& tracker : *this)
//|     {
        for tracker in self.iter() {
//|         tiers_map[tracker.tier].emplace_back(tracker.announce.sv());
            tiers_map.entry(tracker.tier).or_default().push(tr_variant::new__2(tracker.announce.sv()));
//|     }
        }
//|
//|     auto tiers_vec = tr_variant::Vector{};
        let mut tiers_vec: tr_variant__Vector = Vec::new();
//|     tiers_vec.reserve(std::size(tiers_map));
        tiers_vec.reserve(tiers_map.len());
//|     for (auto& [tier_num, trackers_vec] : tiers_map)
//|     {
        for (tier_num, trackers_vec) in tiers_map.iter_mut() {
//|         tiers_vec.emplace_back(std::move(trackers_vec));
            tiers_vec.push(tr_variant::new__2(std::mem::take(trackers_vec)));
//|     }
        }
//|
//|     return tr_variant{ std::move(tiers_vec) };
        return tr_variant::new__2(tiers_vec);
//| }
    }
}
//|
//| void tr_announce_list::add_to_map(tr_variant::Map& setme) const
//| {
impl tr_announce_list {
    pub fn add_to_map(&self, setme: &mut tr_variant__Map) {
//|     setme.erase(TR_KEY_announce);
        setme.erase(TR_KEY_announce);
//|     setme.erase(TR_KEY_announce_list);
        setme.erase(TR_KEY_announce_list);
//|     setme.reserve(std::size(setme) + 2U);
        setme.reserve(setme.size().wrapping_add(2));
//|
//|     if (!empty())
//|     {
        if !self.empty() {
//|         setme.try_emplace(TR_KEY_announce, at(0).announce.sv());
            setme.try_emplace(TR_KEY_announce, self.at(0).announce.sv());
//|     }
        }
//|
//|     if (size() > 1U)
//|     {
        if self.size() > 1 {
//|         setme.try_emplace(TR_KEY_announce_list, tr_announce_list::to_tiers_variant());
            setme.try_emplace(TR_KEY_announce_list, self.to_tiers_variant());
//|     }
        }
//| }
    }
}
//|
//| bool tr_announce_list::save(std::string_view torrent_file, tr_error* error) const
//| {
impl tr_announce_list {
    pub fn save(&self, torrent_file: &[u8], mut error: Option<&mut tr_error>) -> bool {
//|     // load the torrent file
//|     auto serde = tr_variant_serde::benc();
        let mut serde = tr_variant_serde::benc();
//|     auto ometainfo = serde.parse_file(torrent_file);
        let mut ometainfo = serde.parse_file(torrent_file);
//|     if (!ometainfo)
//|     {
        if !ometainfo.is_some() {
//|         if (error != nullptr)
//|         {
            if let Some(error) = error.as_deref_mut() {
//|             *error = std::move(serde.error_);
                *error = std::mem::take(&mut serde.error_);
//|             serde.error_ = {};
                serde.error_ = tr_error::new();
//|         }
            }
//|
//|         return false;
            return false;
//|     }
        }
//|     auto& metainfo = *ometainfo;
        let metainfo = ometainfo.as_mut().unwrap();
//|
//|     // replace the trackers
//|     if (auto* const metainfo_map = metainfo.get_if<tr_variant::Map>(); metainfo_map != nullptr)
//|     {
        { let metainfo_map = metainfo.get_if::<tr_variant__Map>(); if metainfo_map.is_some() {
//|         add_to_map(*metainfo_map);
            self.add_to_map(metainfo_map.unwrap());
//|     }
        } }
//|
//|     // confirm that it's good by parsing it back again
//|     auto const contents = serde.to_string(metainfo);
        let contents = serde.to_string(metainfo);
//|     if (!serde.parse(contents).has_value())
//|     {
        if !serde.parse__2(&contents).is_some() {
//|         return false;
            return false;
//|     }
        }
//|
//|     // save it
//|     return tr_file_save(torrent_file, contents, error);
        return tr_file_save__2(torrent_file, &contents, error);
//| }
    }
}
//|
//| bool tr_announce_list::parse(std::string_view text)
//| {
impl tr_announce_list {
    pub fn parse(&mut self, mut text: &[u8]) -> bool {
//|     auto scratch = tr_announce_list{};
        let mut scratch = tr_announce_list::new();
//|
//|     auto current_tier = tr_tracker_tier_t{ 0 };
        let mut current_tier: tr_tracker_tier_t = 0;
//|     auto current_tier_size = size_t{ 0 };
        let mut current_tier_size: usize = 0;
//|     auto line = std::string_view{};
        let mut line: &[u8] = &[];
//|     while (tr_strv_sep(&text, &line, '\n'))
//|     {
        while tr_strv_sep__4(&mut text, &mut line, b'\n') {
//|         if (tr_strv_ends_with(line, '\r'))
//|         {
            if let Some(stripped) = line.strip_suffix(b"\r") {
//|             line = line.substr(0, std::size(line) - 1);
                line = stripped;
//|         }
            }
//|
//|         line = tr_strv_strip(line);
            line = tr_strv_strip(line);
//|
//|         if (std::empty(line))
//|         {
            if line.is_empty() {
//|             if (current_tier_size > 0)
//|             {
                if current_tier_size > 0 {
//|                 ++current_tier;
                    current_tier = current_tier.wrapping_add(1);
//|                 current_tier_size = 0;
                    current_tier_size = 0;
//|             }
                }
//|         }
//|         else if (scratch.add(line, current_tier))
//|         {
        } else if scratch.add__2(line, current_tier) {
//|             ++current_tier_size;
            current_tier_size = current_tier_size.wrapping_add(1);
//|         }
//|         else
//|         {
        } else {
//|             return false;
                return false;
//|         }
            }
//|     }
        }
//|
//|     *this = scratch;
        *self = scratch;
//|     return true;
        return true;
//| }
    }
}
//|
//| std::string tr_announce_list::to_string() const
//| {
impl tr_announce_list {
    pub fn to_string(&self) -> Vec<u8> {
//|     auto text = std::string{};
        let mut text: Vec<u8> = Vec::new();
//|     auto current_tier = std::optional<tr_tracker_tier_t>{};
        let mut current_tier: Option<tr_tracker_tier_t> = None;
//|
//|     for (auto const& tracker : *this)
//|     {
        for tracker in self.iter() {
//|         if (current_tier && *current_tier != tracker.tier)
//|         {
            if current_tier.is_some_and(|t| t != tracker.tier) {
//|             text += '\n';
                text.push(b'\n');
//|         }
            }
//|
//|         text += tracker.announce.sv();
            text.extend_from_slice(tracker.announce.sv());
//|         text += '\n';
            text.push(b'\n');
//|
//|         current_tier = tracker.tier;
            current_tier = Some(tracker.tier);
//|     }
        }
//|
//|     return text;
        return text;
//| }
    }
}

#[cfg(test)]
mod bug24_tests {
    use super::*;

    // BUG-24 (ANNOUNCER-B8): `set` takes slices, so it can never read past the end of its inputs.
    #[test]
    fn bug24_set_takes_slices_and_stops_at_the_shorter_one() {
        let urls: [&std::ffi::CStr; 3] = [c"https://a.example/announce", c"https://b.example/announce", c"https://c.example/announce"];
        let mut list = tr_announce_list::new();
        assert_eq!(3, list.set(&urls, &[1, 2, 3]));
        assert_eq!(2, list.set(&urls, &[1, 2]));
        assert_eq!(0, list.set(&urls, &[]));
    }
}

/// UNS-10: the one place that reads a stored view of a `tr_url_parsed_t` field (the fields are raw slice pointers into the caller's URL buffer); concentrated, not removed.
pub(crate) fn url_view<'a>(p: *const [u8]) -> &'a [u8] {
    // SAFETY: every field of a tr_url_parsed_t is the empty slice or a view into the URL buffer that the caller of tr_urlParse keeps alive while it uses the parsed object, as upstream's string_views require
    unsafe { &*p }
}

/// B65 RS-07 golden tests: pin the behaviour of the URL validation prelude, the sibling/same-URL checks, the scrape URL derivation and the `parse` line handling, so that the simplifications of this module keep it.
#[cfg(test)]
mod rs07_golden {
    use super::*;

    fn urls(list: &tr_announce_list) -> Vec<(u32, String)> {
        list.iter().map(|t| (t.tier as u32, String::from_utf8(t.announce.sv().to_vec()).unwrap())).collect()
    }

    #[test]
    fn announce_to_scrape_table() {
        let cases: &[(&[u8], Option<&[u8]>)] = &[
            (b"http://a.example/announce", Some(b"http://a.example/scrape")),
            (b"http://a.example/announce.php", Some(b"http://a.example/scrape.php")),
            (b"http://a.example/announce?k=v", Some(b"http://a.example/scrape?k=v")),
            (b"http://a.example/x/announce", Some(b"http://a.example/x/scrape")),
            (b"http://a.example/announce/x", None),
            (b"http://a.example/announcer", Some(b"http://a.example/scraper")),
            (b"http://a.example/foo", None),
            (b"http://a.example", None),
            (b"udp://a.example:80/announce", Some(b"udp://a.example:80/scrape")),
            (b"udp://a.example:80", Some(b"udp://a.example:80")),
            (b"", None),
        ];
        for (input, want) in cases {
            assert_eq!(tr_announce_list::announce_to_scrape(input).as_deref(), *want, "{}", String::from_utf8_lossy(input));
        }
    }

    #[test]
    fn add_validates_and_dedups() {
        let mut list = tr_announce_list::new();
        assert!(!list.add(b"not a url"));
        assert!(!list.add(b"ftp://a.example/announce"));
        assert!(!list.add(b""));
        assert!(list.add(b"http://a.example/announce"));
        assert!(!list.add(b"http://a.example/announce"));
        assert!(list.add(b"https://a.example/announce"));
        assert!(list.add(b"http://a.example:81/announce"));
        assert!(list.add(b"http://a.example/announce?x=1"));
        assert_eq!(list.size(), 4);
        let mut got = urls(&list);
        got.sort();
        assert_eq!(
            got,
            vec![
                (0, "http://a.example/announce".to_string()),
                (0, "http://a.example/announce?x=1".to_string()),
                (0, "http://a.example:81/announce".to_string()),
                (0, "https://a.example/announce".to_string()),
            ]
        );
    }

    #[test]
    fn siblings_share_a_tier_others_get_the_given_one() {
        let mut list = tr_announce_list::new();
        assert!(list.add__2(b"http://a.example/announce", 3));
        // same host and path, other scheme: sibling, so the requested tier is ignored
        assert!(list.add__2(b"https://a.example/announce", 7));
        // other path: not a sibling
        assert!(list.add__2(b"http://a.example/other", 5));
        // other host: not a sibling
        assert!(list.add__2(b"http://b.example/announce", 9));
        let mut tiers: Vec<(String, u32)> = list.iter().map(|t| (String::from_utf8(t.announce.sv().to_vec()).unwrap(), t.tier as u32)).collect();
        tiers.sort();
        assert_eq!(
            tiers,
            vec![
                ("http://a.example/announce".to_string(), 3),
                ("http://a.example/other".to_string(), 5),
                ("http://b.example/announce".to_string(), 9),
                ("https://a.example/announce".to_string(), 3),
            ]
        );
        // scrape URLs are derived for each
        for t in list.iter() {
            if t.announce.sv().ends_with(b"/announce") {
                assert!(t.scrape.sv().ends_with(b"/scrape"));
            } else {
                assert!(t.scrape.sv().is_empty());
            }
        }
    }

    #[test]
    fn replace_and_remove() {
        let mut list = tr_announce_list::new();
        assert!(list.add__2(b"http://a.example/announce", 2));
        assert!(list.add__2(b"http://b.example/announce", 4));
        let id_a = list.iter().find(|t| t.announce.sv() == b"http://a.example/announce").unwrap().id;
        let id_b = list.iter().find(|t| t.announce.sv() == b"http://b.example/announce").unwrap().id;
        // invalid or duplicate replacement leaves the list untouched
        assert!(!list.replace(id_a, b"junk"));
        assert!(!list.replace(id_a, b"ftp://c.example/announce"));
        assert!(!list.replace(id_a, b"http://b.example/announce"));
        assert!(!list.replace(u32::MAX, b"http://c.example/announce"));
        assert_eq!(list.size(), 2);
        // a valid replacement keeps the tier
        assert!(list.replace(id_a, b"http://c.example/announce"));
        let c = list.iter().find(|t| t.announce.sv() == b"http://c.example/announce").unwrap();
        assert_eq!(c.tier as u32, 2);
        assert_eq!(list.size(), 2);
        assert!(!list.remove(b"http://nope.example/announce"));
        assert!(list.remove(b"http://c.example/announce"));
        assert!(!list.remove__2(id_a));
        assert!(list.remove__2(id_b));
        assert!(list.empty());
    }

    #[test]
    fn parse_lines_tiers_and_failure() {
        let mut list = tr_announce_list::new();
        assert!(list.parse(b"http://a.example/announce\r\nhttp://b.example/announce\n\n  http://c.example/announce  \r\n\r\n\nhttp://d.example/announce\r"));
        assert_eq!(
            urls(&list),
            vec![
                (0, "http://a.example/announce".to_string()),
                (0, "http://b.example/announce".to_string()),
                (1, "http://c.example/announce".to_string()),
                (2, "http://d.example/announce".to_string()),
            ]
        );
        let before = urls(&list);
        // a bad line fails the whole parse and leaves the list untouched
        assert!(!list.parse(b"http://z.example/announce\nbogus\n"));
        assert_eq!(urls(&list), before);
        // parse replaces the list on success
        assert!(list.parse(b"http://z.example/announce\n"));
        assert_eq!(urls(&list), vec![(0, "http://z.example/announce".to_string())]);
        assert!(list.parse(b""));
        assert!(list.empty());
        assert_eq!(list.to_string(), Vec::<u8>::new());
    }

    #[test]
    fn to_string_separates_tiers() {
        let mut list = tr_announce_list::new();
        assert!(list.add__2(b"http://a.example/announce", 0));
        assert!(list.add__2(b"http://b.example/announce", 1));
        assert!(list.add__2(b"http://c.example/announce", 1));
        assert_eq!(list.to_string(), b"http://a.example/announce\n\nhttp://b.example/announce\nhttp://c.example/announce\n".to_vec());
    }
}

/// UNS-03 S0 golden: every stored view of `announce_parsed` lies inside the interned announce URL and equals a fresh parse
/// of the same URL; tiering and can_add answers. Pinned on base 18dc8d67 before tr_url_parsed_t<'a>; never edited afterwards.
#[cfg(test)]
mod uns03_golden {
    use super::*;

    #[test]
    fn stored_views_point_into_the_interned_url() {
        let mut list = tr_announce_list::new();
        assert!(list.add(b"https://[2001:db8::1]:8443/a/announce?x=1#f"));
        assert!(list.add(b"udp://tracker.example.co.uk:6969/announce"));
        assert!(list.add__2(b"http://tracker.example.co.uk/announce?passkey=1", 0));
        assert!(!list.add(b"udp://tracker.example.co.uk:6969/announce"), "duplicate is rejected");
        assert!(!list.add(b"ftp://h/x"), "non-tracker scheme is rejected");
        let mut rows = Vec::new();
        for t in list.iter() {
            let base = t.announce.sv();
            let lo = base.as_ptr() as usize;
            let hi = lo + base.len();
            let p = &t.announce_parsed;
            let fresh = tr_urlParseTracker(base).expect("stored announce parses");
            let fields = [
                (url_view(p.scheme), url_view(fresh.scheme)),
                (url_view(p.authority), url_view(fresh.authority)),
                (url_view(p.host), url_view(fresh.host)),
                (url_view(p.host_wo_brackets), url_view(fresh.host_wo_brackets)),
                (url_view(p.sitename), url_view(fresh.sitename)),
                (url_view(p.path), url_view(fresh.path)),
                (url_view(p.query), url_view(fresh.query)),
                (url_view(p.fragment), url_view(fresh.fragment)),
                (url_view(p.full), url_view(fresh.full)),
            ];
            for (i, (stored, again)) in fields.iter().enumerate() {
                assert_eq!(stored, again, "field {i}");
                if !stored.is_empty() {
                    let s = stored.as_ptr() as usize;
                    assert!(lo <= s && s + stored.len() <= hi, "field {i} lies inside the interned announce URL");
                }
            }
            assert_eq!(p.port, fresh.port);
            rows.push(format!(
                "{}|{}|{}|{}|{}|{}|{}|{}|{}",
                t.tier,
                String::from_utf8_lossy(url_view(p.scheme)),
                String::from_utf8_lossy(url_view(p.authority)),
                String::from_utf8_lossy(url_view(p.host)),
                String::from_utf8_lossy(url_view(p.host_wo_brackets)),
                String::from_utf8_lossy(url_view(p.sitename)),
                String::from_utf8_lossy(url_view(p.path)),
                String::from_utf8_lossy(url_view(p.query)),
                p.port
            ));
        }
        assert_eq!(
            rows,
            [
                "0|https|[2001:db8::1]:8443|[2001:db8::1]|2001:db8::1|[2001:db8::1]|/a/announce|x=1|8443",
                "1|udp|tracker.example.co.uk:6969|tracker.example.co.uk|tracker.example.co.uk|example|/announce||6969",
                "1|http|tracker.example.co.uk|tracker.example.co.uk|tracker.example.co.uk|example|/announce|passkey=1|80",
            ]
        );
        let d = tr_announce_list__tracker_info::default();
        assert_eq!((url_view(d.announce_parsed.host), d.announce_parsed.port), (&b""[..], 0));
    }
}
