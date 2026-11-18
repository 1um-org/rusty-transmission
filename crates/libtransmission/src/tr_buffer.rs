use crate::*;
use std::ffi::c_void;
//@ upstream: libtransmission/tr-buffer.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <algorithm> // for std::copy_n
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//| #include <memory> // std::allocator
// [no-equivalent: #include of C++ standard library]
//| #include <ratio>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <small/vector.hpp>
// [no-equivalent: replaced library small]
//|
//| #include "libtransmission/error.h"
use crate::error::*;
//| #include "libtransmission/net.h" // tr_socket_t
use crate::net::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-macros.h" // TR_CONSTEXPR
use crate::tr_macros::*;
//| #include "libtransmission/utils.h" // for tr_htonll(), tr_ntohll()
use crate::utils::*;
//|
//| namespace libtransmission
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//|
//| template<typename value_type>
//| class BufferReader
//| {
//| public:
// [no-equivalent: access specifier]
//|     virtual ~BufferReader() = default;
// [no-equivalent: destructor is implicit]
//|     virtual void drain(size_t n_bytes) = 0;
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     [[nodiscard]] virtual size_t size() const noexcept = 0;
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     [[nodiscard]] virtual value_type const* data() const noexcept = 0;
// [no-equivalent: body emitted in trait BufferReader at class end]
//|
//|     [[nodiscard]] auto empty() const noexcept
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     {
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         return size() == 0;
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     }
// [no-equivalent: body emitted in trait BufferReader at class end]
//|
//|     [[nodiscard]] auto const* begin() const noexcept
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     {
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         return data();
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     }
// [no-equivalent: body emitted in trait BufferReader at class end]
//|
//|     [[nodiscard]] auto const* end() const noexcept
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     {
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         return begin() + size();
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     }
// [no-equivalent: body emitted in trait BufferReader at class end]
//|
//|     template<typename T>
//|     [[nodiscard]] TR_CONSTEXPR20 bool starts_with(T const& needle) const
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     {
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         auto const n_bytes = std::size(needle);
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         auto const needle_begin = reinterpret_cast<value_type const*>(std::data(needle));
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         auto const needle_end = needle_begin + n_bytes;
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         return n_bytes <= size() && std::equal(needle_begin, needle_end, data());
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     }
// [no-equivalent: body emitted in trait BufferReader at class end]
//|
//|     [[nodiscard]] auto to_string_view() const
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     {
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         return std::string_view{ reinterpret_cast<char const*>(data()), size() };
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     }
// [no-equivalent: body emitted in trait BufferReader at class end]
//|
//|     [[nodiscard]] auto to_string() const
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     {
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         return std::string{ to_string_view() };
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     }
// [no-equivalent: body emitted in trait BufferReader at class end]
//|
//|     void to_buf(void* tgt, size_t n_bytes)
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     {
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         n_bytes = std::min(n_bytes, size());
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         std::copy_n(data(), n_bytes, static_cast<value_type*>(tgt));
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         drain(n_bytes);
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     }
// [no-equivalent: body emitted in trait BufferReader at class end]
//|
//|     [[nodiscard]] auto to_uint8()
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     {
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         auto tmp = uint8_t{};
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         to_buf(&tmp, sizeof(tmp));
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         return tmp;
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     }
// [no-equivalent: body emitted in trait BufferReader at class end]
//|
//|     [[nodiscard]] uint16_t to_uint16()
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     {
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         auto tmp = uint16_t{};
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         to_buf(&tmp, sizeof(tmp));
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         return ntohs(tmp);
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     }
// [no-equivalent: body emitted in trait BufferReader at class end]
//|
//|     [[nodiscard]] uint32_t to_uint32()
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     {
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         auto tmp = uint32_t{};
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         to_buf(&tmp, sizeof(tmp));
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         return ntohl(tmp);
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     }
// [no-equivalent: body emitted in trait BufferReader at class end]
//|
//|     [[nodiscard]] uint64_t to_uint64()
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     {
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         auto tmp = uint64_t{};
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         to_buf(&tmp, sizeof(tmp));
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         return tr_ntohll(tmp);
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     }
// [no-equivalent: body emitted in trait BufferReader at class end]
//|
//|     // Returns the number of bytes written. Check `error` for error.
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     size_t to_socket(tr_socket_t sockfd, size_t n_bytes, tr_error* error = nullptr)
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     {
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         n_bytes = std::min(n_bytes, size());
// [no-equivalent: body emitted in trait BufferReader at class end]
//|
//|         if (n_bytes == 0U)
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         {
// [no-equivalent: body emitted in trait BufferReader at class end]
//|             return {};
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         }
// [no-equivalent: body emitted in trait BufferReader at class end]
//|
//|         if (auto const n_sent = send(sockfd, reinterpret_cast<char const*>(data()), n_bytes, 0); n_sent >= 0U)
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         {
// [no-equivalent: body emitted in trait BufferReader at class end]
//|             drain(n_sent);
// [no-equivalent: body emitted in trait BufferReader at class end]
//|             return n_sent;
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         }
// [no-equivalent: body emitted in trait BufferReader at class end]
//|
//|         if (error != nullptr)
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         {
// [no-equivalent: body emitted in trait BufferReader at class end]
//|             auto const err = sockerrno;
// [no-equivalent: body emitted in trait BufferReader at class end]
//|             error->set(err, tr_net_strerror(err));
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         }
// [no-equivalent: body emitted in trait BufferReader at class end]
//|
//|         return {};
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     }
// [no-equivalent: body emitted in trait BufferReader at class end]
//|
//|     void clear()
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     {
// [no-equivalent: body emitted in trait BufferReader at class end]
//|         drain(size());
// [no-equivalent: body emitted in trait BufferReader at class end]
//|     }
//| };
pub trait BufferReader<value_type: Copy + PartialEq + Default> {
    fn drain(&mut self, n_bytes: usize);
    fn size(&self) -> usize;
    fn data(&self) -> *const value_type;
    // The readable region as a slice (BUG-38, DISKIO-B13): the safe way to read it.
    fn as_slice(&self) -> &[value_type];
    fn empty(&self) -> bool {
        self.size() == 0
    }
    fn begin(&self) -> *const value_type {
        self.data()
    }
    fn end(&self) -> *const value_type {
        self.begin().wrapping_add(self.size())
    }
    fn to_string_view(&self) -> &[u8] {
        // The byte view is only defined for one-byte value types (every instance in the tree is u8).
        assert_eq!(std::mem::size_of::<value_type>(), 1);
        let values = self.as_slice();
        // SAFETY: value_type is one byte wide (asserted above), so values is len bytes with no padding, valid as u8
        unsafe { std::slice::from_raw_parts(values.as_ptr() as *const u8, values.len()) }
    }
    fn to_string(&self) -> Vec<u8> {
        self.to_string_view().to_vec()
    }
    // Raw-pointer copy-out kept for the callers in the wide files (DEFERRED to BUG-15b/BUG-41); use to_slice.
    // BUG-38 (DISKIO-B13): the target pointer is the caller's contract, so this is not a safe fn
    /// # Safety
    /// `tgt` must be valid for writes of `min(n_bytes, size())` values.
    // SAFETY: contract documented above; callers must supply a valid target
    unsafe fn to_buf(&mut self, tgt: *mut c_void, mut n_bytes: usize) {
        n_bytes = std::cmp::min(n_bytes, self.size());
        // SAFETY: the caller guarantees tgt has room for n_bytes values; data() has size() >= n_bytes values
        unsafe {
            shim::copy_n(self.as_slice(), n_bytes, tgt as *mut value_type);
        }
        self.drain(n_bytes);
    }
    fn clear(&mut self) {
        self.drain(self.size());
    }
}
//|
//| template<typename value_type>
//| class BufferWriter
//| {
//| public:
// [no-equivalent: access specifier]
//|     virtual ~BufferWriter() = default;
// [no-equivalent: destructor is implicit]
//|     virtual std::pair<value_type*, size_t> reserve_space(size_t n_bytes) = 0;
//|     virtual void commit_space(size_t n_bytes) = 0;
//|
//|     void add(void const* span_begin, size_t span_len)
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|     {
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|         auto [buf, buflen] = reserve_space(span_len);
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|         std::copy_n(reinterpret_cast<value_type const*>(span_begin), span_len, buf);
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|         commit_space(span_len);
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|     }
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|
//|     template<typename ContiguousContainer>
//|     void add(ContiguousContainer const& container)
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|     {
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|         add(std::data(container), std::size(container));
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|     }
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|
//|     template<typename OneByteType>
//|     void push_back(OneByteType ch)
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|     {
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|         add(&ch, 1);
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|     }
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|
//|     void add_uint8(uint8_t uch)
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|     {
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|         add(&uch, 1);
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|     }
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|
//|     void add_uint16(uint16_t hs)
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|     {
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|         add_uint16_n(htons(hs));
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|     }
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|
//|     void add_uint16_n(uint16_t ns)
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|     {
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|         add(&ns, sizeof(ns));
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|     }
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|
//|     void add_uint32(uint32_t hl)
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|     {
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|         add_uint32_n(htonl(hl));
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|     }
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|
//|     void add_uint32_n(uint32_t nl)
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|     {
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|         add(&nl, sizeof(nl));
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|     }
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|
//|     void add_uint64(uint64_t hll)
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|     {
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|         add_uint64_n(tr_htonll(hll));
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|     }
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|
//|     void add_uint64_n(uint64_t nll)
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|     {
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|         add(&nll, sizeof(nll));
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|     }
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|
//|     void add_port(tr_port port)
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|     {
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|         auto nport = port.network();
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|         add(&nport, sizeof(nport));
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|     }
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|
//|     void add_address(tr_address const& addr)
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|     {
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|         switch (addr.type)
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|         {
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|         case TR_AF_INET:
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|             add(&addr.addr.addr4.s_addr, sizeof(addr.addr.addr4.s_addr));
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
//|         case TR_AF_INET6:
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|             add(&addr.addr.addr6.s6_addr, sizeof(addr.addr.addr6.s6_addr));
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
//|         default:
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|             TR_ASSERT_MSG(false, "invalid type");
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
//|         }
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|     }
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|
//|     size_t add_socket(tr_socket_t sockfd, size_t n_bytes, tr_error* error = nullptr)
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|     {
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|         auto const [buf, buflen] = reserve_space(n_bytes);
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|         n_bytes = std::min(n_bytes, buflen);
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|         TR_ASSERT(n_bytes > 0U);
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|         auto const n_read = recv(sockfd, reinterpret_cast<char*>(buf), n_bytes, 0);
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|         auto const err = sockerrno;
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|
//|         if (n_read > 0)
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|         {
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|             commit_space(n_read);
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|             return static_cast<size_t>(n_read);
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|         }
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|
//|         // When a stream socket peer has performed an orderly shutdown,
//|         // the return value will be 0 (the traditional "end-of-file" return).
//|         if (error != nullptr)
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|         {
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|             if (n_read == 0)
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|             {
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|                 error->set_from_errno(ENOTCONN);
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|             }
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|             else
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|             {
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|                 error->set(err, tr_net_strerror(err));
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|             }
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|         }
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|
//|         return {};
// [no-equivalent: body emitted in trait BufferWriter at class end]
//|     }
//| };
pub trait BufferWriter<value_type: Copy + PartialEq + Default> {
    fn reserve_space(&mut self, n_bytes: usize) -> (*mut value_type, usize);
    // The reserved region as a slice of n_bytes values (BUG-38, DISKIO-B13): the safe way to fill it.
    fn reserve_slice(&mut self, n_bytes: usize) -> &mut [value_type];
    fn commit_space(&mut self, n_bytes: usize);

    // Raw-pointer append kept for the callers in the wide files (DEFERRED to BUG-15b/BUG-41); use add_slice.
    // DEFERRED (BUG-38, DISKIO-B13): still a safe fn taking a raw pointer because announcer_udp.rs:1267 and
    // peer_msgs.rs:2288,2300 call it outside unsafe; make it `unsafe fn` once they move to add_slice.
    fn add(&mut self, span_begin: *const c_void, span_len: usize) {
        // SAFETY: as upstream, span_begin holds span_len values (caller contract; see DEFERRED above)
        let src = unsafe { shim::slice_from_raw_parts(span_begin as *const value_type, span_len) };
        self.reserve_slice(span_len).copy_from_slice(src);
        self.commit_space(span_len);
    }

}
//|
//| template<size_t N, typename value_type = std::byte, typename GrowthFactor = std::ratio<3, 2>>
//| class StackBuffer final
//|     : public BufferReader<value_type>
//|     , public BufferWriter<value_type>
//| {
//| public:
// [no-equivalent: access specifier]
//|     StackBuffer() = default;
// Byte-oriented API over any u8 reader (BUG-38, DISKIO-B13): slices only, no raw pointer is dereferenced.
// It is a blanket extension trait because a `where Self: BufferReader<u8>` method would make the generic trait dyn-incompatible.
pub trait BufferReaderBytes: BufferReader<u8> {
    // [deviation: tr_buffer.002]
    fn starts_with<T: AsRef<[u8]> + ?Sized>(&self, needle: &T) -> bool
    where
        Self: Sized,
    {
        Self::as_slice(self).starts_with(needle.as_ref())
    }
    // Copies min(dst.len(), size()) bytes into dst and drains them; returns the count.
    fn to_slice(&mut self, dst: &mut [u8]) -> usize {
        let n_bytes = std::cmp::min(dst.len(), Self::size(self));
        dst[..n_bytes].copy_from_slice(&Self::as_slice(self)[..n_bytes]);
        Self::drain(self, n_bytes);
        n_bytes
    }
    fn to_uint8(&mut self) -> u8 {
        let mut tmp = [0u8; 1];
        self.to_slice(&mut tmp);
        tmp[0]
    }
    fn to_uint16(&mut self) -> u16 {
        let mut tmp = [0u8; 2];
        self.to_slice(&mut tmp);
        u16::from_be_bytes(tmp)
    }
    fn to_uint32(&mut self) -> u32 {
        let mut tmp = [0u8; 4];
        self.to_slice(&mut tmp);
        u32::from_be_bytes(tmp)
    }
    fn to_uint64(&mut self) -> u64 {
        let mut tmp = [0u8; 8];
        self.to_slice(&mut tmp);
        u64::from_be_bytes(tmp)
    }
    // Returns the number of bytes written. Check `error` for error.
    fn to_socket(&mut self, sockfd: tr_socket_t, mut n_bytes: usize, error: Option<&mut tr_error>) -> usize {
        n_bytes = std::cmp::min(n_bytes, self.size());

        if n_bytes == 0 {
            return 0;
        }

        {
            let bytes = Self::as_slice(self);
            // SAFETY: bytes is a live slice of at least n_bytes bytes (n_bytes <= size())
            let n_sent = unsafe { libc::send(sockfd, bytes.as_ptr() as *const c_void, n_bytes, 0) };
            if n_sent >= 0 {
                self.drain(n_sent as usize);
                return n_sent as usize;
            }
        }

        if let Some(error) = error {
            let err = sockerrno!();
            error.set(err, tr_net_strerror(err));
        }

        return 0;
    }
}
impl<T: BufferReader<u8> + ?Sized> BufferReaderBytes for T {}
pub trait BufferWriterBytes: BufferWriter<u8> {
    fn add_slice(&mut self, src: &[u8]) {
        Self::reserve_slice(self, src.len()).copy_from_slice(src);
        Self::commit_space(self, src.len());
    }

    fn add__2<ContiguousContainer: AsRef<[u8]>>(&mut self, container: &ContiguousContainer)
    where
        Self: Sized,
    {
        let bytes: &[u8] = container.as_ref();
        self.add_slice(bytes);
    }

    fn push_back(&mut self, ch: u8)
    where
        Self: Sized,
    {
        self.add_slice(&[ch]);
    }

    fn add_uint8(&mut self, uch: u8) {
        self.add_slice(&[uch]);
    }

    fn add_uint16(&mut self, hs: u16) {
        self.add_slice(&hs.to_be_bytes());
    }

    fn add_uint16_n(&mut self, ns: u16) {
        self.add_slice(&ns.to_ne_bytes());
    }

    fn add_uint32(&mut self, hl: u32) {
        self.add_slice(&hl.to_be_bytes());
    }

    fn add_uint32_n(&mut self, nl: u32) {
        self.add_slice(&nl.to_ne_bytes());
    }

    fn add_uint64(&mut self, hll: u64) {
        self.add_slice(&hll.to_be_bytes());
    }

    fn add_uint64_n(&mut self, nll: u64) {
        self.add_slice(&nll.to_ne_bytes());
    }

    fn add_port(&mut self, port: tr_port) {
        let nport = port.network();
        self.add_slice(&nport.to_ne_bytes());
    }

    fn add_address(&mut self, addr: &tr_address) {
        match addr.r#type {
            TR_AF_INET => {
                // SAFETY: the union holds addr4 when the type is TR_AF_INET
                let s_addr = unsafe { addr.addr.addr4.s_addr };
                self.add_slice(&s_addr.to_ne_bytes());
                // [no-equivalent: trailing break; the match arm ends the case]
            }
            TR_AF_INET6 => {
                // SAFETY: the union holds addr6 when the type is TR_AF_INET6
                let s6_addr = unsafe { addr.addr.addr6.s6_addr };
                self.add_slice(&s6_addr);
                // [no-equivalent: trailing break; the match arm ends the case]
            }
            _ => {
                TR_ASSERT_MSG!(false, b"invalid type");
                // [no-equivalent: trailing break; the match arm ends the case]
            }
        }
    }

    fn add_socket(&mut self, sockfd: tr_socket_t, mut n_bytes: usize, error: Option<&mut tr_error>) -> usize {
        let buf = Self::reserve_slice(self, n_bytes);
        n_bytes = std::cmp::min(n_bytes, buf.len());
        TR_ASSERT!(n_bytes > 0);
        // SAFETY: buf is a live mutable slice of at least n_bytes bytes, as reserved above
        let n_read = unsafe { libc::recv(sockfd, buf.as_mut_ptr() as *mut c_void, n_bytes, 0) };
        let err = sockerrno!();

        if n_read > 0 {
            self.commit_space(n_read as usize);
            return n_read as usize;
        }

        // When a stream socket peer has performed an orderly shutdown,
        // the return value will be 0 (the traditional "end-of-file" return).
        if let Some(error) = error {
            if n_read == 0 {
                error.set_from_errno(libc::ENOTCONN);
            } else {
                error.set(err, tr_net_strerror(err));
            }
        }

        return 0;
    }
}
impl<T: BufferWriter<u8> + ?Sized> BufferWriterBytes for T {}
impl<const N: usize, value_type: Copy + PartialEq + Default> StackBuffer<N, value_type> {
    pub fn new() -> Self {
        Self {
            buf_: Vec::new(),
            begin_pos_: 0,
            end_pos_: 0,
        }
    }
}
//|     ~StackBuffer() override = default;
// [no-equivalent: destructor is implicit]
//|     StackBuffer(StackBuffer&&) = delete;
// [no-equivalent: deleted special member]
//|     StackBuffer(StackBuffer const&) = delete;
// [no-equivalent: deleted special member]
//|     StackBuffer& operator=(StackBuffer&&) = delete;
// [no-equivalent: deleted special member]
//|     StackBuffer& operator=(StackBuffer const&) = delete;
// [no-equivalent: deleted special member]
//|
//|     template<typename ContiguousContainer>
//|     explicit StackBuffer(ContiguousContainer const& data)
//|     {
impl<const N: usize> StackBuffer<N, u8> {
    pub fn new__2<ContiguousContainer: AsRef<[u8]>>(data: &ContiguousContainer) -> Self {
        let mut this = Self {
            buf_: Vec::new(),
            begin_pos_: 0,
            end_pos_: 0,
        };
//|         BufferWriter<value_type>::add(data);
        this.add__2(data);
//|     }
        this
    }
}
//|
//|     [[nodiscard]] size_t size() const noexcept override
//|     {
impl<const N: usize, value_type: Copy + PartialEq + Default> StackBuffer<N, value_type> {
    pub fn size(&self) -> usize {
//|         return end_pos_ - begin_pos_;
        self.end_pos_.wrapping_sub(self.begin_pos_)
//|     }
    }
}
//|
//|     [[nodiscard]] value_type const* data() const noexcept override
//|     {
impl<const N: usize, value_type: Copy + PartialEq + Default> StackBuffer<N, value_type> {
    pub fn data(&self) -> *const value_type {
//|         return std::data(buf_) + begin_pos_;
        self.as_slice().as_ptr()
//|     }
    }
}
//|
//|     void drain(size_t n_bytes) override
//|     {
impl<const N: usize, value_type: Copy + PartialEq + Default> StackBuffer<N, value_type> {
    pub fn drain(&mut self, n_bytes: usize) {
//|         begin_pos_ += std::min(n_bytes, size());
        self.begin_pos_ = self.begin_pos_.wrapping_add(std::cmp::min(n_bytes, self.size()));
//|
//|         if (begin_pos_ == end_pos_) // empty; reuse the buf
//|         {
        if self.begin_pos_ == self.end_pos_ {
//|             begin_pos_ = end_pos_ = 0U;
            self.begin_pos_ = 0;
            self.end_pos_ = 0;
//|         }
        }
//|     }
    }
}
//|
//|     std::pair<value_type*, size_t> reserve_space(size_t n_bytes) override
//|     {
impl<const N: usize, value_type: Copy + PartialEq + Default> StackBuffer<N, value_type> {
    pub fn reserve_space(&mut self, n_bytes: usize) -> (*mut value_type, usize) {
//|         if (auto const free_at_end = buf_.size() - end_pos_; free_at_end < n_bytes)
//|         {
        {
            let free_at_end = self.buf_.len().wrapping_sub(self.end_pos_);
            if free_at_end < n_bytes {
//|             if (auto const total_free = begin_pos_ + free_at_end; total_free >= n_bytes)
//|             {
                {
                    let total_free = self.begin_pos_.wrapping_add(free_at_end);
                    if total_free >= n_bytes {
//|                 // move data so that all free space is at the end
//|                 auto const size = this->size();
                        let size = self.size();
//|                 std::copy(data(), data() + size, std::data(buf_));
                        // [deviation: tr_buffer.004] [p6-fix: BUG-38] copy_within replaces the raw-pointer copy made while a shared slice over the source was live (DISKIO-B12)
                        self.buf_.copy_within(self.begin_pos_..self.end_pos_, 0);
//|                 begin_pos_ = 0;
                        self.begin_pos_ = 0;
//|                 end_pos_ = size;
                        self.end_pos_ = size;
//|             }
                    }
//|             else // even `total_free` is not enough, so resize
                    else {
//|             {
//|                 buf_.resize(end_pos_ + n_bytes);
                        self.buf_.resize(self.end_pos_.wrapping_add(n_bytes), Default::default());
//|             }
                    }
                }
//|         }
            }
        }
//|
//|         return { buf_.data() + end_pos_, n_bytes };
        // end_pos_ + n_bytes is at most buf_.len() after the steps above (the slice index is checked)
        let ptr = self.buf_[self.end_pos_..self.end_pos_ + n_bytes].as_mut_ptr();
        return (ptr, n_bytes);
//|     }
    }
}
//|
//|     void commit_space(size_t n_bytes) override
//|     {
impl<const N: usize, value_type: Copy + PartialEq + Default> StackBuffer<N, value_type> {
    pub fn commit_space(&mut self, n_bytes: usize) {
//|         end_pos_ += n_bytes;
        self.end_pos_ = self.end_pos_.wrapping_add(n_bytes);
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     small::vector<value_type, N, std::allocator<value_type>, std::true_type, size_t, GrowthFactor> buf_ = {};
// [no-equivalent: field; see struct StackBuffer below]
//|     size_t begin_pos_ = {};
// [no-equivalent: field; see struct StackBuffer below]
//|     size_t end_pos_ = {};
// [no-equivalent: field; see struct StackBuffer below]
//| };
impl<const N: usize, value_type: Copy + PartialEq + Default> StackBuffer<N, value_type> {
    pub fn as_slice(&self) -> &[value_type] {
        &self.buf_[self.begin_pos_..self.end_pos_]
    }
}
impl<const N: usize, value_type: Copy + PartialEq + Default> StackBuffer<N, value_type> {
    pub fn reserve_slice(&mut self, n_bytes: usize) -> &mut [value_type] {
        self.reserve_space(n_bytes);
        let end = self.end_pos_;
        &mut self.buf_[end..end + n_bytes]
    }
}
// [gap: std::ratio growth factor (third template parameter) has no Rust equivalent; small::vector is Vec, see DEV tr_buffer.001]
// [deviation: tr_buffer.001]
#[repr(C)]
#[derive(Debug)]
pub struct StackBuffer<const N: usize, value_type: Copy + PartialEq + Default = u8> {
    buf_: Vec<value_type>,
    begin_pos_: usize,
    end_pos_: usize,
}
impl<const N: usize, value_type: Copy + PartialEq + Default> Default for StackBuffer<N, value_type> {
    fn default() -> Self {
        Self::new()
    }
}
impl<const N: usize, value_type: Copy + PartialEq + Default> BufferReader<value_type> for StackBuffer<N, value_type> {
    fn drain(&mut self, n_bytes: usize) {
        StackBuffer::drain(self, n_bytes)
    }
    fn size(&self) -> usize {
        StackBuffer::size(self)
    }
    fn data(&self) -> *const value_type {
        StackBuffer::data(self)
    }
    fn as_slice(&self) -> &[value_type] {
        StackBuffer::as_slice(self)
    }
}
impl<const N: usize, value_type: Copy + PartialEq + Default> BufferWriter<value_type> for StackBuffer<N, value_type> {
    fn reserve_space(&mut self, n_bytes: usize) -> (*mut value_type, usize) {
        StackBuffer::reserve_space(self, n_bytes)
    }
    fn reserve_slice(&mut self, n_bytes: usize) -> &mut [value_type] {
        StackBuffer::reserve_slice(self, n_bytes)
    }
    fn commit_space(&mut self, n_bytes: usize) {
        StackBuffer::commit_space(self, n_bytes)
    }
}
// [deviation: tr_buffer.003]
impl<const N: usize> AsRef<[u8]> for StackBuffer<N, u8> {
    fn as_ref(&self) -> &[u8] {
        StackBuffer::as_slice(self)
    }
}
//|
//| } // namespace libtransmission
// [no-equivalent: namespace flattened]
