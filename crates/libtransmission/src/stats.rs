use crate::*;
//@ upstream: libtransmission/stats.h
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
//| #include <cstdint>
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime>
// [no-equivalent: #include of C/C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/transmission.h" // for tr_session_stats
use crate::transmission::*;
//|
//| // per-session data structure for bandwidth use statistics
//| class tr_stats
//| {
//| public:
// [no-equivalent: access specifier]
//|     // `persist` is false when the config dir belongs to another session.
//|     // We go on counting in memory, but save() does nothing.
//|     // stats.json is the owner's to write.
//|     tr_stats(std::string_view const config_dir, time_t const now, bool const persist)
//|         : config_dir_{ config_dir }
//|         , start_time_{ now }
//|         , persist_{ persist }
//|         , is_dirty_{ true }
//|     {
impl tr_stats {
    pub fn new(config_dir: &[u8], now: i64, persist: bool) -> Self {
        let mut this = Self {
            config_dir_: config_dir.to_vec(),
            start_time_: now,
            single_: Self::Zero,
            old_: Self::Zero,
            persist_: persist,
            is_dirty_: true,
        };
//|         single_.sessionCount = 1;
        this.single_.sessionCount = 1;
//|         old_ = load_old_stats(config_dir_);
        this.old_ = Self::load_old_stats(&this.config_dir_);
//|     }
        this
    }
}
//|
//|     ~tr_stats()
//|     {
impl Drop for tr_stats {
    fn drop(&mut self) {
//|         save();
        self.save();
//|     }
    }
}
//|
//|     tr_stats(tr_stats const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_stats(tr_stats&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_stats& operator=(tr_stats const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_stats& operator=(tr_stats&&) = delete;
// [no-equivalent: deleted special member]
//|
//|     void clear();
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] tr_session_stats current() const;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] auto cumulative() const
//|     {
impl tr_stats {
    pub fn cumulative(&self) -> tr_session_stats {
//|         return add(current(), old_);
        return Self::add(&self.current(), &self.old_);
//|     }
    }
}
//|
//|     constexpr void add_uploaded(uint32_t n_bytes) noexcept
//|     {
impl tr_stats {
    pub fn add_uploaded(&mut self, n_bytes: u32) {
//|         single_.uploadedBytes += n_bytes;
        self.single_.uploadedBytes = self.single_.uploadedBytes.wrapping_add(n_bytes as u64);
//|         is_dirty_ = true;
        self.is_dirty_ = true;
//|     }
    }
}
//|
//|     constexpr void add_downloaded(uint32_t n_bytes) noexcept
//|     {
impl tr_stats {
    pub fn add_downloaded(&mut self, n_bytes: u32) {
//|         single_.downloadedBytes += n_bytes;
        self.single_.downloadedBytes = self.single_.downloadedBytes.wrapping_add(n_bytes as u64);
//|         is_dirty_ = true;
        self.is_dirty_ = true;
//|     }
    }
}
//|
//|     constexpr void add_file_created() noexcept
//|     {
impl tr_stats {
    pub fn add_file_created(&mut self) {
//|         ++single_.filesAdded;
        self.single_.filesAdded = self.single_.filesAdded.wrapping_add(1);
//|         is_dirty_ = true;
        self.is_dirty_ = true;
//|     }
    }
}
//|
//|     void save() const;
// [no-equivalent: declaration; definition in source section]
//|     void save_if_dirty();
// [no-equivalent: declaration; definition in source section]
//|
//| private:
// [no-equivalent: access specifier]
//|     static tr_session_stats add(tr_session_stats const& a, tr_session_stats const& b);
// [no-equivalent: declaration; definition in source section]
//|
//|     static tr_session_stats load_old_stats(std::string_view config_dir);
// [no-equivalent: declaration; definition in source section]
//|
//|     std::string const config_dir_;
// [no-equivalent: field; see struct tr_stats below]
//|     time_t start_time_;
// [no-equivalent: field; see struct tr_stats below]
//|
//|     static constexpr auto Zero = tr_session_stats{ TR_RATIO_NA, 0U, 0U, 0U, 0U, 0U };
impl tr_stats {
    const Zero: tr_session_stats = tr_session_stats { ratio: TR_RATIO_NA as f32, uploadedBytes: 0, downloadedBytes: 0, filesAdded: 0, sessionCount: 0, secondsActive: 0 };
}
//|     tr_session_stats single_ = Zero;
// [no-equivalent: field; see struct tr_stats below]
//|     tr_session_stats old_ = Zero;
// [no-equivalent: field; see struct tr_stats below]
//|     bool persist_ = true;
// [no-equivalent: field; see struct tr_stats below]
//|     bool is_dirty_ = false;
// [no-equivalent: field; see struct tr_stats below]
//| };
// [gap: drop order]
#[repr(C)]
pub struct tr_stats {
    is_dirty_: bool,
    persist_: bool,
    old_: tr_session_stats,
    single_: tr_session_stats,
    start_time_: i64,
    config_dir_: Vec<u8>,
}

//@ upstream: libtransmission/stats.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <initializer_list>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/api-compat.h"
use crate::api_compat::*;
//| #include "libtransmission/file.h"
use crate::file::*;
//| #include "libtransmission/quark.h"
use crate::quark::*;
//| #include "libtransmission/serializer.h"
use crate::serializer::*;
//| #include "libtransmission/stats.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/tr-strbuf.h"
use crate::tr_strbuf::*;
//| #include "libtransmission/utils.h" // for tr_getRatio(), tr_time()
use crate::utils::*;
//| #include "libtransmission/variant.h"
use crate::variant::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//| using namespace libtransmission;
// [no-equivalent: using-directive]
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| template<auto MemberPtr>
//| using Field = serializer::Field<MemberPtr>;
type Field<MemberPtr> = serializer::Field<MemberPtr>;
// [gap: pointer-to-member template argument &tr_session_stats::downloadedBytes; a marker type stands for it (serializer.rs Field__MemberPtr)]
struct tr_session_stats__downloadedBytes;
impl Field__MemberPtr for tr_session_stats__downloadedBytes {
    type Owner = tr_session_stats;
    type T = u64;
    fn member(owner: &tr_session_stats) -> &u64 { &owner.downloadedBytes }
    fn member_mut(owner: &mut tr_session_stats) -> &mut u64 { &mut owner.downloadedBytes }
}
// [gap: pointer-to-member template argument &tr_session_stats::filesAdded; a marker type stands for it (serializer.rs Field__MemberPtr)]
struct tr_session_stats__filesAdded;
impl Field__MemberPtr for tr_session_stats__filesAdded {
    type Owner = tr_session_stats;
    type T = u64;
    fn member(owner: &tr_session_stats) -> &u64 { &owner.filesAdded }
    fn member_mut(owner: &mut tr_session_stats) -> &mut u64 { &mut owner.filesAdded }
}
// [gap: pointer-to-member template argument &tr_session_stats::secondsActive; a marker type stands for it (serializer.rs Field__MemberPtr)]
struct tr_session_stats__secondsActive;
impl Field__MemberPtr for tr_session_stats__secondsActive {
    type Owner = tr_session_stats;
    type T = u64;
    fn member(owner: &tr_session_stats) -> &u64 { &owner.secondsActive }
    fn member_mut(owner: &mut tr_session_stats) -> &mut u64 { &mut owner.secondsActive }
}
// [gap: pointer-to-member template argument &tr_session_stats::sessionCount; a marker type stands for it (serializer.rs Field__MemberPtr)]
struct tr_session_stats__sessionCount;
impl Field__MemberPtr for tr_session_stats__sessionCount {
    type Owner = tr_session_stats;
    type T = u64;
    fn member(owner: &tr_session_stats) -> &u64 { &owner.sessionCount }
    fn member_mut(owner: &mut tr_session_stats) -> &mut u64 { &mut owner.sessionCount }
}
// [gap: pointer-to-member template argument &tr_session_stats::uploadedBytes; a marker type stands for it (serializer.rs Field__MemberPtr)]
struct tr_session_stats__uploadedBytes;
impl Field__MemberPtr for tr_session_stats__uploadedBytes {
    type Owner = tr_session_stats;
    type T = u64;
    fn member(owner: &tr_session_stats) -> &u64 { &owner.uploadedBytes }
    fn member_mut(owner: &mut tr_session_stats) -> &mut u64 { &mut owner.uploadedBytes }
}
//|
//| constexpr auto Fields = std::tuple{
//|     Field<&tr_session_stats::downloadedBytes>{ TR_KEY_downloaded_bytes },
//|     Field<&tr_session_stats::filesAdded>{ TR_KEY_files_added },
//|     Field<&tr_session_stats::secondsActive>{ TR_KEY_seconds_active },
//|     Field<&tr_session_stats::sessionCount>{ TR_KEY_session_count },
//|     Field<&tr_session_stats::uploadedBytes>{ TR_KEY_uploaded_bytes },
//| };
const Fields: (Field<tr_session_stats__downloadedBytes>, Field<tr_session_stats__filesAdded>, Field<tr_session_stats__secondsActive>, Field<tr_session_stats__sessionCount>, Field<tr_session_stats__uploadedBytes>) = (
    Field { key: TR_KEY_downloaded_bytes, _phantom: std::marker::PhantomData },
    Field { key: TR_KEY_files_added, _phantom: std::marker::PhantomData },
    Field { key: TR_KEY_seconds_active, _phantom: std::marker::PhantomData },
    Field { key: TR_KEY_session_count, _phantom: std::marker::PhantomData },
    Field { key: TR_KEY_uploaded_bytes, _phantom: std::marker::PhantomData },
);
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| tr_session_stats tr_stats::load_old_stats(std::string_view const config_dir)
//| {
impl tr_stats {
    fn load_old_stats(config_dir: &[u8]) -> tr_session_stats {
//|     auto var = std::optional<tr_variant>{};
        let mut var: Option<tr_variant> = None;
//|
//|     if (auto file = tr_pathbuf{ config_dir, "/stats.json"sv }; tr_sys_path_exists(file))
//|     {
        { let mut file = tr_pathbuf::from_parts(&[config_dir, sv!("/stats.json")]); if tr_sys_path_exists__2(&file, None) {
//|         var = tr_variant_serde::json().parse_file(file);
            let mut serde = tr_variant_serde::json();
            var = serde.parse_file(file.sv());
            // [deviation: stats.002] an unparsable stats file is logged as a warning before the zero fallback (upstream is silent).
            if var.is_none() { tr_logAddWarn!(bformat!("Couldn't load '{}': {} ({})", shim::B(file.sv()), shim::B(serde.error_.message()), serde.error_.code())); }
//|     }
        } else {
//|     else if (auto oldfile = tr_pathbuf{ config_dir, "/stats.benc"sv }; tr_sys_path_exists(oldfile))
//|     {
            let mut oldfile = tr_pathbuf::from_parts(&[config_dir, sv!("/stats.benc")]); if tr_sys_path_exists__2(&oldfile, None) {
//|         var = tr_variant_serde::benc().parse_file(oldfile);
                let mut serde = tr_variant_serde::benc();
                var = serde.parse_file(oldfile.sv());
                if var.is_none() { tr_logAddWarn!(bformat!("Couldn't load '{}': {} ({})", shim::B(oldfile.sv()), shim::B(serde.error_.message()), serde.error_.code())); }
//|     }
            } } }
//|
//|     if (!var)
//|     {
        if var.is_none() {
//|         return {};
            return tr_session_stats { ratio: 0.0, uploadedBytes: 0, downloadedBytes: 0, filesAdded: 0, sessionCount: 0, secondsActive: 0 };
//|     }
        }
//|
//|     api_compat::convert_incoming_data(*var);
        convert_incoming_data(var.as_mut().unwrap());
//|     auto ret = tr_session_stats{};
        let mut ret = tr_session_stats { ratio: 0.0, uploadedBytes: 0, downloadedBytes: 0, filesAdded: 0, sessionCount: 0, secondsActive: 0 };
//|     serializer::load(ret, Fields, *var);
        load(&mut ret, &Fields, var.as_ref().unwrap());
//|     return ret;
        return ret;
//| }
    }
}
//|
//| void tr_stats::save() const
//| {
impl tr_stats {
    pub fn save(&self) {
//|     if (!persist_)
//|     {
        if !self.persist_ {
//|         return;
            return;
//|     }
        }
//|
//|     auto var = tr_variant{ serializer::save(cumulative(), Fields) };
        let mut var = tr_variant::new__2(save(&self.cumulative(), &Fields));
//|     api_compat::convert_outgoing_data(var);
        convert_outgoing_data(&mut var);
//|     tr_variant_serde::json().to_file(var, tr_pathbuf{ config_dir_, "/stats.json"sv });
        tr_variant_serde::json().to_file(&var, tr_pathbuf::from_parts(&[&self.config_dir_, sv!("/stats.json")]).sv());
//| }
    }
}
//|
//| void tr_stats::save_if_dirty()
//| {
impl tr_stats {
    pub fn save_if_dirty(&mut self) {
//|     if (!is_dirty_)
//|     {
        if !self.is_dirty_ {
//|         return;
            return;
//|     }
        }
//|
//|     save();
        self.save();
//|
//|     is_dirty_ = false;
        self.is_dirty_ = false;
//| }
    }
}
//|
//| void tr_stats::clear()
//| {
impl tr_stats {
    pub fn clear(&mut self) {
//|     single_ = old_ = Zero;
        self.old_ = Self::Zero;
        self.single_ = self.old_;
//|     start_time_ = tr_time();
        self.start_time_ = tr_time();
//|     is_dirty_ = true;
        self.is_dirty_ = true;
//| }
    }
}
//|
//| [[nodiscard]] tr_session_stats tr_stats::current() const
//| {
impl tr_stats {
    pub fn current(&self) -> tr_session_stats {
//|     auto ret = single_;
        let mut ret = self.single_;
//|     ret.secondsActive = time(nullptr) - start_time_;
        // [deviation: stats.001] a clock that stepped backwards gives 0 (upstream wraps to about 1.8e19 and persists it).
        ret.secondsActive = (shim::time_now() - self.start_time_).max(0) as u64;
//|     ret.ratio = tr_getRatio(ret.uploadedBytes, ret.downloadedBytes);
        ret.ratio = tr_getRatio(ret.uploadedBytes, ret.downloadedBytes) as f32;
//|     return ret;
        return ret;
//| }
    }
}
//|
//| tr_session_stats tr_stats::add(tr_session_stats const& a, tr_session_stats const& b)
//| {
impl tr_stats {
    fn add(a: &tr_session_stats, b: &tr_session_stats) -> tr_session_stats {
//|     auto ret = tr_session_stats{};
        let mut ret = tr_session_stats { ratio: 0.0, uploadedBytes: 0, downloadedBytes: 0, filesAdded: 0, sessionCount: 0, secondsActive: 0 };
//|     ret.uploadedBytes = a.uploadedBytes + b.uploadedBytes;
        ret.uploadedBytes = a.uploadedBytes.wrapping_add(b.uploadedBytes);
//|     ret.downloadedBytes = a.downloadedBytes + b.downloadedBytes;
        ret.downloadedBytes = a.downloadedBytes.wrapping_add(b.downloadedBytes);
//|     ret.filesAdded = a.filesAdded + b.filesAdded;
        ret.filesAdded = a.filesAdded.wrapping_add(b.filesAdded);
//|     ret.sessionCount = a.sessionCount + b.sessionCount;
        ret.sessionCount = a.sessionCount.wrapping_add(b.sessionCount);
//|     ret.secondsActive = a.secondsActive + b.secondsActive;
        ret.secondsActive = a.secondsActive.wrapping_add(b.secondsActive);
//|     ret.ratio = tr_getRatio(ret.uploadedBytes, ret.downloadedBytes);
        ret.ratio = tr_getRatio(ret.uploadedBytes, ret.downloadedBytes) as f32;
//|     return ret;
        return ret;
//| }
    }
}

#[cfg(test)]
mod bug14_tests {
    use super::*;
    use crate::log::*;

    fn tmp_dir(label: &str) -> String {
        let d = std::env::temp_dir().join(format!("bug14-stats-{}-{}", label, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d.to_str().unwrap().to_string()
    }

    // SESSION-B14
    #[test]
    fn backwards_clock_gives_zero_seconds_active() {
        let dir = tmp_dir("b14");
        let stats = tr_stats::new(dir.as_bytes(), shim::time_now() + 3600, false);
        assert_eq!(stats.current().secondsActive, 0);
    }

    // SESSION-B21
    #[test]
    fn corrupt_stats_file_warns_and_gives_zeros() {
        let _turn = crate::session::bug14_tests::LOG_TURN.lock().unwrap_or_else(|e| e.into_inner());
        crate::utils::tr_lib_init();
        let dir = tmp_dir("b21");
        let path = format!("{}/stats.json", dir);
        std::fs::write(&path, b"{\"downloaded-bytes\": 5,,}").unwrap();
        crate::session::bug14_tests::log_begin();
        let stats = tr_stats::new(dir.as_bytes(), shim::time_now(), false);
        let logs = crate::session::bug14_tests::log_take();
        let warned = logs.iter().any(|(l, m)| *l == TR_LOG_WARN.0 as i32 && m.contains(&path));
        assert_eq!(stats.current().downloadedBytes, 0);
        assert!(warned, "no warning naming the corrupt stats file");
    }
}
