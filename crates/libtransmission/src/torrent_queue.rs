use crate::*;
//@ upstream: libtransmission/torrent-queue.h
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
//| #include <cstddef>
// [no-equivalent: #include of C/C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| class tr_torrent_queue
//| {
//| public:
// [no-equivalent: access specifier]
//|     struct Mediator
//|     {
//|         virtual ~Mediator() = default;
// [no-equivalent: destructor is implicit]
//|
//|         [[nodiscard]] virtual std::string config_dir() const = 0;
// [no-equivalent: pure virtual; implemented in QueueMediator]
//|         [[nodiscard]] virtual std::string store_filename(tr_torrent_id_t id) const = 0;
// [no-equivalent: pure virtual; implemented in QueueMediator]
//|     };
pub trait tr_torrent_queue__Mediator {
    fn config_dir(&self) -> Vec<u8>;
    fn store_filename(&self, id: tr_torrent_id_t) -> Vec<u8>;
}
//|
//|     explicit tr_torrent_queue(Mediator const& mediator)
//|         : mediator_{ mediator }
//|     {
impl tr_torrent_queue {
    pub fn new(mediator: &dyn tr_torrent_queue__Mediator) -> Self {
        let mut this = Self {
            queue_: Vec::new(),
            pos_cache_: Vec::new(),
            is_dirty_: false,
            // [deviation: torrent_queue.001]
            // SAFETY: the mediator outlives the queue, as the upstream reference member requires; only the borrow lifetime is erased
            mediator_: unsafe { std::mem::transmute::<*const (dyn tr_torrent_queue__Mediator), *mut (dyn tr_torrent_queue__Mediator + 'static)>(mediator as *const dyn tr_torrent_queue__Mediator) },
        };
//|     }
        this
    }
}
//|     ~tr_torrent_queue() = default;
// [no-equivalent: destructor is implicit]
//|     tr_torrent_queue(tr_torrent_queue const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_torrent_queue(tr_torrent_queue&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_torrent_queue& operator=(tr_torrent_queue const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_torrent_queue& operator=(tr_torrent_queue&&) = delete;
// [no-equivalent: deleted special member]
//|
//|     size_t add(tr_torrent_id_t id);
// [no-equivalent: declaration; definition in source section]
//|     void remove(tr_torrent_id_t id);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] size_t get_pos(tr_torrent_id_t id);
// [no-equivalent: declaration; definition in source section]
//|     [[nodiscard]] std::vector<tr_torrent_id_t> set_pos(tr_torrent_id_t id, size_t new_pos);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] auto size() const noexcept
//|     {
impl tr_torrent_queue {
    pub fn size(&self) -> usize {
//|         return queue_.size();
        return self.queue_.len();
//|     }
    }
}
//|
//|     bool to_file(); // NOLINT(modernize-use-nodiscard)
// [no-equivalent: declaration; definition in source section]
//|     [[nodiscard]] std::vector<std::string> from_file();
// [no-equivalent: declaration; definition in source section]
//|
//|     static auto constexpr MinQueuePosition = size_t{};
impl tr_torrent_queue {
    pub const MinQueuePosition: usize = 0;
}
//|     static auto constexpr MaxQueuePosition = ~size_t{};
impl tr_torrent_queue {
    pub const MaxQueuePosition: usize = !0usize;
}
//|
//| private:
// [no-equivalent: access specifier]
//|     [[nodiscard]] constexpr auto is_dirty() const noexcept
//|     {
impl tr_torrent_queue {
    fn is_dirty(&self) -> bool {
//|         return is_dirty_;
        return self.is_dirty_;
//|     }
    }
}
//|
//|     constexpr void set_dirty(bool is_dirty = true) noexcept
//|     {
impl tr_torrent_queue {
    fn set_dirty(&mut self, is_dirty: bool) {
//|         is_dirty_ = is_dirty;
        self.is_dirty_ = is_dirty;
//|     }
    }
}
//|
//|     std::vector<tr_torrent_id_t> queue_;
// [no-equivalent: field; see struct tr_torrent_queue below]
//|     std::vector<size_t> pos_cache_;
// [no-equivalent: field; see struct tr_torrent_queue below]
//|
//|     bool is_dirty_ = false;
// [no-equivalent: field; see struct tr_torrent_queue below]
//|
//|     Mediator const& mediator_;
// [no-equivalent: field; see struct tr_torrent_queue below]
//| };
#[repr(C)]
pub struct tr_torrent_queue {
    queue_: Vec<tr_torrent_id_t>,
    pos_cache_: Vec<usize>,
    is_dirty_: bool,
    mediator_: *mut (dyn tr_torrent_queue__Mediator + 'static),
}

//@ upstream: libtransmission/torrent-queue.cc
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
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/torrent-queue.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/tr-strbuf.h"
use crate::tr_strbuf::*;
//| #include "libtransmission/variant.h"
use crate::variant::*;
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| [[nodiscard]] auto get_file_path(std::string_view config_dir) noexcept
//| {
fn get_file_path(config_dir: &[u8]) -> tr_pathbuf {
//|     return tr_pathbuf{ config_dir, '/', "queue.json"sv };
    return tr_pathbuf::new__2((config_dir, b'/', sv!("queue.json")));
//| }
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| size_t tr_torrent_queue::add(tr_torrent_id_t const id)
//| {
impl tr_torrent_queue {
    pub fn add(&mut self, id: tr_torrent_id_t) -> usize {
//|     queue_.push_back(id);
        self.queue_.push(id);
//|     set_dirty();
        self.set_dirty(true);
//|     return std::size(queue_) - 1U;
        return self.queue_.len().wrapping_sub(1);
//| }
    }
}
//|
//| void tr_torrent_queue::remove(tr_torrent_id_t const id)
//| {
impl tr_torrent_queue {
    pub fn remove(&mut self, id: tr_torrent_id_t) {
//|     auto const uid = static_cast<size_t>(id);
        let uid = id as usize;
//|     auto const pos = uid < std::size(pos_cache_) ? pos_cache_[uid] : 0U;
        let pos: usize = if uid < self.pos_cache_.len() { self.pos_cache_[uid] } else { 0 };
//|     if (pos < std::size(queue_) && queue_[pos] == id)
//|     {
        if pos < self.queue_.len() && self.queue_[pos] == id {
//|         queue_.erase(std::begin(queue_) + pos);
            self.queue_.remove(pos);
//|     }
        }
//|     else
//|     {
        else {
//|         auto const remove_it = std::remove(std::begin(queue_), std::end(queue_), id);
            // [gap: std::remove followed by erase; mapped to retain as remove_if followed by erase]
            let remove_it: usize = { self.queue_.retain(|e| *e != id); self.queue_.len() };
//|         queue_.erase(remove_it, std::end(queue_));
            self.queue_.drain(remove_it..);
//|     }
        }
//|     set_dirty();
        self.set_dirty(true);
//| }
    }
}
//|
//| size_t tr_torrent_queue::get_pos(tr_torrent_id_t const id)
//| {
impl tr_torrent_queue {
    pub fn get_pos(&mut self, id: tr_torrent_id_t) -> usize {
//|     auto const uid = static_cast<size_t>(id);
        let uid = id as usize;
//|     if (auto n_cache = std::size(pos_cache_);
//|         uid >= n_cache || pos_cache_[uid] >= std::size(queue_) || id != queue_[pos_cache_[uid]])
//|     {
        { let mut n_cache = self.pos_cache_.len(); if uid >= n_cache || self.pos_cache_[uid] >= self.queue_.len() || id != self.queue_[self.pos_cache_[uid]] {
//|         auto const begin = std::begin(queue_);
            let begin: usize = 0;
//|         auto const end = std::end(queue_);
            let end = self.queue_.len();
//|         auto it = std::find(begin, end, id);
            let mut it = self.queue_.iter().position(|e| *e == id).unwrap_or(end);
//|         if (it == end)
//|         {
            if it == end {
//|             return MaxQueuePosition;
                return Self::MaxQueuePosition;
//|         }
            }
//|
//|         pos_cache_.resize(std::max(uid + 1U, n_cache));
            self.pos_cache_.resize(std::cmp::max(uid.wrapping_add(1), n_cache), 0);
//|         pos_cache_[uid] = it - begin;
            self.pos_cache_[uid] = it.wrapping_sub(begin);
//|     }
        } }
//|
//|     return pos_cache_[uid];
        return self.pos_cache_[uid];
//| }
    }
}
//|
//| // returns the list of torrent IDs whose queue position changed
//| std::vector<tr_torrent_id_t> tr_torrent_queue::set_pos(tr_torrent_id_t const id, size_t new_pos)
//| {
impl tr_torrent_queue {
    pub fn set_pos(&mut self, id: tr_torrent_id_t, mut new_pos: usize) -> Vec<tr_torrent_id_t> {
//|     auto const old_pos = get_pos(id);
        let old_pos = self.get_pos(id);
//|     auto const n_queue = std::size(queue_);
        let n_queue = self.queue_.len();
//|     if (old_pos >= n_queue || queue_[old_pos] != id)
//|     {
        if old_pos >= n_queue || self.queue_[old_pos] != id {
//|         return {};
            return Vec::new();
//|     }
        }
//|
//|     new_pos = std::min(new_pos, n_queue - 1U);
        new_pos = std::cmp::min(new_pos, n_queue.wrapping_sub(1));
//|
//|     if (old_pos == new_pos)
//|     {
        if old_pos == new_pos {
//|         return {};
            return Vec::new();
//|     }
        }
//|
//|     auto ret = std::vector<tr_torrent_id_t>{};
        let mut ret: Vec<tr_torrent_id_t> = Vec::new();
//|
//|     auto const begin = std::begin(queue_);
        let begin: usize = 0;
//|     auto const old_it = std::next(begin, old_pos);
        let old_it = begin.wrapping_add(old_pos);
//|     auto const old_next_it = std::next(old_it);
        let old_next_it = old_it.wrapping_add(1);
//|     auto const new_it = std::next(begin, new_pos);
        let new_it = begin.wrapping_add(new_pos);
//|     if (old_pos > new_pos)
//|     {
        if old_pos > new_pos {
//|         ret.assign(new_it, old_next_it);
            ret = self.queue_[new_it..old_next_it].to_vec();
//|         std::rotate(new_it, old_it, old_next_it);
            // [gap: stl std::rotate]
            self.queue_[new_it..old_next_it].rotate_left(old_it.wrapping_sub(new_it));
//|     }
        }
//|     else
//|     {
        else {
//|         auto const new_next_it = std::next(new_it);
            let new_next_it = new_it.wrapping_add(1);
//|         ret.assign(old_it, new_next_it);
            ret = self.queue_[old_it..new_next_it].to_vec();
//|         std::rotate(old_it, old_next_it, new_next_it);
            // [gap: stl std::rotate]
            self.queue_[old_it..new_next_it].rotate_left(old_next_it.wrapping_sub(old_it));
//|     }
        }
//|
//|     set_dirty();
        self.set_dirty(true);
//|     return ret;
        return ret;
//| }
    }
}
//|
//| bool tr_torrent_queue::to_file()
//| {
impl tr_torrent_queue {
    pub fn to_file(&mut self) -> bool {
//|     if (!is_dirty())
//|     {
        if !self.is_dirty() {
//|         return false;
            return false;
//|     }
        }
//|     set_dirty(false);
        self.set_dirty(false);
//|
//|     auto vec = tr_variant::Vector{};
        let mut vec: tr_variant__Vector = Vec::new();
//|     vec.reserve(std::size(queue_));
        vec.reserve(self.queue_.len());
//|     for (auto const id : queue_)
//|     {
        for id in self.queue_.iter().copied() {
//|         vec.emplace_back(mediator_.store_filename(id));
            // SAFETY: mediator_ outlives this queue, as the upstream reference member requires
            vec.push(tr_variant::new__2(unsafe { (*self.mediator_).store_filename(id) }));
//|     }
        }
//|
//|     return tr_variant_serde::json().to_file(std::move(vec), get_file_path(mediator_.config_dir()));
        // SAFETY: mediator_ outlives this queue, as the upstream reference member requires
        return tr_variant_serde::json().to_file(&tr_variant::new__2(vec), get_file_path(&unsafe { (*self.mediator_).config_dir() }).sv());
//| }
    }
}
//|
//| std::vector<std::string> tr_torrent_queue::from_file()
//| {
impl tr_torrent_queue {
    pub fn from_file(&mut self) -> Vec<Vec<u8>> {
//|     auto top = tr_variant_serde::json().parse_file(get_file_path(mediator_.config_dir()));
        // SAFETY: mediator_ outlives this queue, as the upstream reference member requires
        let mut top = tr_variant_serde::json().parse_file(get_file_path(&unsafe { (*self.mediator_).config_dir() }).sv());
//|     if (!top)
//|     {
        if top.is_none() {
//|         return {};
            return Vec::new();
//|     }
        }
//|
//|     auto const* const vec = top->get_if<tr_variant::Vector>();
        let vec = top.as_mut().unwrap().get_if::<tr_variant__Vector>();
//|     if (vec == nullptr)
//|     {
        if vec.is_none() {
//|         return {};
            return Vec::new();
//|     }
        }
//|
//|     auto ret = std::vector<std::string>{};
        let mut ret: Vec<Vec<u8>> = Vec::new();
//|     ret.reserve(std::size(*vec));
        ret.reserve(vec.as_ref().unwrap().len());
//|     for (auto const& var : *vec)
//|     {
        for var in vec.as_ref().unwrap().iter() {
//|         if (auto file = var.value_if<std::string_view>(); file)
//|         {
            { let mut file = var.value_if__2::<&[u8]>(); if file.is_some() {
//|             ret.emplace_back(*file);
                ret.push(file.unwrap().to_vec());
//|         }
            } }
//|     }
        }
//|
//|     return ret;
        return ret;
//| }
    }
}
