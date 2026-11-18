//@ upstream: tests/libtransmission/torrent-magnet-test.cc
//| // This file Copyright (C) 2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
use crate::*;
//| #include <future>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/error.h>
use crate::error::*;
//| #include <libtransmission/torrent-magnet.h>
use crate::torrent_magnet::*;
use crate::tr_strbuf::*;
use crate::variant::*;
//| #include <libtransmission/torrent-metainfo.h>
use crate::torrent_metainfo::*;
//|
//| #include "gtest/gtest.h"
// [no-equivalent: replaced library googletest]
//| #include "test-fixtures.h"
use super::test_fixtures::*;
use crate::torrent::*;
use crate::session::*;
use crate::crypto_utils::*;
use crate::shim::gtest::*;
use crate::shim::{milliseconds, seconds};
//|
//| namespace libtransmission::test
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//|
//| using TorrentMagnetTest = SessionTest;
pub type TorrentMagnetTest = SessionTest;

// [deviation: torrent_magnet_test.020] BUG-10: the magnet tests read the torrent's state on the session thread (the thread that mutates it) instead of from the test thread; `f` runs on the session thread and its result is returned (blocks until it has run).
fn read_on_session<T: Send + 'static>(session: *mut tr_session, tor: *mut tr_torrent, f: impl FnOnce(&mut tr_torrent) -> T + 'static) -> T {
    let (tx, rx) = std::sync::mpsc::channel::<T>();
    let addr = tor as usize;
    // SAFETY: f runs once, on the session thread, while the caller blocks on rx below; whatever it captures is kept alive and idle by the caller meanwhile
    let f = unsafe { shim::AssertSend::new(f) };
    // SAFETY: session is the live session of the fixture; the call blocks on rx until the closure has run, and tor is the live torrent the session owns, touched only on its thread here.
    unsafe {
        tr_session::run_in_session_thread(session, move || {
            let _ = tx.send((f.into_inner())(&mut *(addr as *mut tr_torrent)));
        }, ())
    };
    rx.recv_timeout(std::time::Duration::from_secs(20)).expect("session thread did not run the closure")
}
//|
//| TEST_F(TorrentMagnetTest, getMetadataPiece)
//| {
TEST_F!(TorrentMagnetTest, getMetadataPiece, |this| {
//|     auto* tor = zeroTorrentInit(ZeroTorrentState::Complete);
    let tor: *mut tr_torrent = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
//|     EXPECT_NE(nullptr, tor);
    EXPECT_NE!(std::ptr::null_mut::<tr_torrent>(), tor);
//|
//|     auto benc = std::string{
//|         "d8:announce31:http://www.example.com/announce10:created by25:Transmission/2.61 (13407)13:creation datei1358704075e8:encoding5:UTF-84:info"
//|     };
    let mut benc: Vec<u8> = b"d8:announce31:http://www.example.com/announce10:created by25:Transmission/2.61 (13407)13:creation datei1358704075e8:encoding5:UTF-84:info".to_vec();
//|     auto piece = 0;
    let mut piece: i64 = 0;
//|     auto info_dict_size = size_t{ 0U };
    let mut info_dict_size: usize = 0;
//|     for (;;)
//|     {
    loop {
//|         auto data = tor->get_metadata_piece(piece++);
        // SAFETY: tor is the live torrent returned by zeroTorrentInit() above; it is owned by the session
        let data = unsafe { (*tor).get_metadata_piece(piece) };
        piece += 1;
//|         if (!data)
//|         {
        if !data.is_some() {
//|             break;
            break;
//|         }
        }
//|
//|         benc.append(reinterpret_cast<char const*>(std::data(*data)), std::size(*data));
        benc.extend_from_slice(data.as_ref().unwrap());
//|         info_dict_size += std::size(*data);
        info_dict_size += data.as_ref().unwrap().len();
//|     }
    }
//|     benc.append("e");
    benc.extend_from_slice(b"e");
//|     EXPECT_EQ(tor->info_dict_size(), info_dict_size);
    // SAFETY: tor is the live torrent returned by zeroTorrentInit() above; it is owned by the session
    let size = unsafe { (*tor).info_dict_size() };
    EXPECT_EQ!(size, info_dict_size as u64);
//|
//|     auto torrent_metainfo = tr_torrent_metainfo{};
    let mut torrent_metainfo = tr_torrent_metainfo::new();
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     EXPECT_TRUE(torrent_metainfo.parse_benc(benc, &error));
    EXPECT_TRUE!(torrent_metainfo.parse_benc(&benc, Some(&mut error)));
//|     EXPECT_FALSE(error) << error.message();
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     EXPECT_EQ(tor->piece_hash(0), torrent_metainfo.piece_hash(0));
    // SAFETY: tor is the live torrent returned by zeroTorrentInit() above; the reference is read only inside this assertion
    let tor_hash = unsafe { (*tor).piece_hash(0) };
    EXPECT_EQ!(tor_hash, torrent_metainfo.piece_hash(0));
//| }
});
//|
//| TEST_F(TorrentMagnetTest, setMetadataPiece)
//| {
TEST_F!(TorrentMagnetTest, setMetadataPiece, |this| {
//|     static auto constexpr InfoDictBase64 =
//|         "ZDU6ZmlsZXNsZDY6bGVuZ3RoaTEwNDg1NzZlNDpwYXRobDc6MTA0ODU3NmVlZDY6bGVuZ3RoaTQw"
//|         "OTZlNDpwYXRobDQ6NDA5NmVlZDY6bGVuZ3RoaTUxMmU0OnBhdGhsMzo1MTJlZWU0Om5hbWUyNDpm"
//|         "aWxlcy1maWxsZWQtd2l0aC16ZXJvZXMxMjpwaWVjZSBsZW5ndGhpMzI3NjhlNjpwaWVjZXM2NjA6"
//|         "UYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP"
//|         "1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj"
//|         "/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv17"
//|         "26aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGEx"
//|         "Uv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJ"
//|         "tGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GI"
//|         "QxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZC"
//|         "S1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8K"
//|         "T9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9um"
//|         "o/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9"
//|         "e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRh"
//|         "MVL9e9umo/8KT9ZCSzpX+QPk899JzAVbjTNoaVd8IP9dNzpwcml2YXRlaTBlZQ==";
    const InfoDictBase64: &[u8] = concat!(
        "ZDU6ZmlsZXNsZDY6bGVuZ3RoaTEwNDg1NzZlNDpwYXRobDc6MTA0ODU3NmVlZDY6bGVuZ3RoaTQw",
        "OTZlNDpwYXRobDQ6NDA5NmVlZDY6bGVuZ3RoaTUxMmU0OnBhdGhsMzo1MTJlZWU0Om5hbWUyNDpm",
        "aWxlcy1maWxsZWQtd2l0aC16ZXJvZXMxMjpwaWVjZSBsZW5ndGhpMzI3NjhlNjpwaWVjZXM2NjA6",
        "UYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP",
        "1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj",
        "/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv17",
        "26aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGEx",
        "Uv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJ",
        "tGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GI",
        "QxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZC",
        "S1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8K",
        "T9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9um",
        "o/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9",
        "e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRh",
        "MVL9e9umo/8KT9ZCSzpX+QPk899JzAVbjTNoaVd8IP9dNzpwcml2YXRlaTBlZQ==",
    ).as_bytes();
//|
//|     auto* const tor = zeroTorrentMagnetInit();
    let tor: *mut tr_torrent = this.zeroTorrentMagnetInit();
//|     EXPECT_NE(nullptr, tor);
    EXPECT_NE!(std::ptr::null_mut::<tr_torrent>(), tor);
//|     EXPECT_FALSE(tor->has_metainfo());
    // SAFETY: tor is the live torrent returned by zeroTorrentMagnetInit() above; read on the session thread
    let has_metainfo = read_on_session(this.session_, tor, |tor| tor.has_metainfo());
    EXPECT_FALSE!(has_metainfo);
//|
//|     auto const metainfo_benc = tr_base64_decode(InfoDictBase64);
    let metainfo_benc = tr_base64_decode(InfoDictBase64);
//|     auto const metainfo_size = std::size(metainfo_benc);
    let metainfo_size = metainfo_benc.len();
//|     EXPECT_LE(metainfo_size, MetadataPieceSize);
    EXPECT_LE!(metainfo_size, MetadataPieceSize as usize);
//|     session_->run_in_session_thread(
//|         [&]()
//|         {
    let metadata_closure = move || {
//|             tor->maybe_start_metadata_transfer(metainfo_size);
        // SAFETY: tor is live; run_in_session_thread() runs this closure on the session thread and returns only after it has finished
        unsafe { (*tor).maybe_start_metadata_transfer(metainfo_size as i64) };
//|             tor->set_metadata_piece(0, std::data(metainfo_benc), metainfo_size);
        // [BUG-55c] a wrong-length slice is rejected (no copy, no panic), then the real piece completes the metainfo
        // SAFETY: tor is live; run_in_session_thread() runs this closure on the session thread and returns only after it has finished
        unsafe {
            (*tor).set_metadata_piece_slice(0, &metainfo_benc[..metainfo_size - 1]);
            (*tor).set_metadata_piece_slice(0, &metainfo_benc);
        }
//|         });
    };
    // SAFETY: this.session_ is the live session; the call blocks until metadata_closure has run, so tor is valid throughout
    // SAFETY: metadata_closure runs once on the session thread while this thread waits for it
    let metadata_closure = unsafe { shim::AssertSend::new(metadata_closure) };
    // SAFETY: this.session_ is the live session and the call's closure runs once on the session thread, as above
    unsafe { tr_session::run_in_session_thread(this.session_, move || (metadata_closure.into_inner())(), ()) };
//|
//|     EXPECT_TRUE(waitFor([tor] { return tor->has_metainfo(); }, 5s));
    // SAFETY: tor is the live torrent returned by zeroTorrentMagnetInit() above; the closure runs only inside waitFor() below, and reads on the session thread
    let session = this.session_;
    let mut tor_has_metainfo = move || read_on_session(session, tor, |tor| tor.has_metainfo());
    EXPECT_TRUE!(waitFor(&mut tor_has_metainfo, milliseconds::from(seconds(5))));
//|     EXPECT_EQ(tor->info_dict_size(), metainfo_size);
    // SAFETY: tor is the live torrent returned by zeroTorrentMagnetInit() above; read on the session thread
    let size = read_on_session(session, tor, |tor| tor.info_dict_size());
    EXPECT_EQ!(size, metainfo_size as u64);
//|     EXPECT_EQ(tor->get_metadata_percent(), 1.0);
    // SAFETY: tor is the live torrent returned by zeroTorrentMagnetInit() above; read on the session thread
    let percent = read_on_session(session, tor, |tor| tor.get_metadata_percent());
    EXPECT_EQ!(percent, 1.0);
//| }
});
//|
// [p6-fix: UB-torrent_magnet-001] Phase 6 regression test (not translated from upstream): the webseeds of the metainfo
// are saved as url-list in the synthetic .torrent built from magnet metadata. Before the fix the list was built and dropped.
TEST_F!(TorrentMagnetTest, p6WebseedsAreSavedAsUrlList, |_this| {
    let src_filename = tr_pathbuf::new__2((sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), sv!("/webseed-getright-list.torrent")));
    let mut tm = tr_torrent_metainfo::new();
    EXPECT_TRUE!(tm.parse_torrent_file(src_filename.sv(), None, None));
    EXPECT_EQ!(2usize, tm.base.webseed_count());

    let top = crate::torrent_magnet::set_metadata_piece_helpers::build_metainfo_except_info_dict(&tm);
    let mut serde = tr_variant_serde::benc();
    let benc = serde.to_string(&top);

    let (first, second) = ("http://www.webseed-one.com/", "http://webseed-two.com/");
    let expected = format!("8:url-listl{}:{}{}:{}e", first.len(), first, second.len(), second);
    EXPECT_TRUE!(benc.windows(expected.len()).any(|w| w == expected.as_bytes()));
});

// [p6-fix: UB-torrent_magnet-001] Phase 6 regression test (not translated from upstream): a metainfo without webseeds
// (magnet without ws=) gets no url-list key in the synthetic .torrent.
TEST_F!(TorrentMagnetTest, p6NoWebseedsNoUrlList, |_this| {
    let src_filename = tr_pathbuf::new__2((sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), sv!("/ubuntu-18.04.6-desktop-amd64.iso.torrent")));
    let mut tm = tr_torrent_metainfo::new();
    EXPECT_TRUE!(tm.parse_torrent_file(src_filename.sv(), None, None));
    EXPECT_EQ!(0usize, tm.base.webseed_count());

    let top = crate::torrent_magnet::set_metadata_piece_helpers::build_metainfo_except_info_dict(&tm);
    let mut serde = tr_variant_serde::benc();
    let benc = serde.to_string(&top);
    EXPECT_FALSE!(benc.windows(b"url-list".len()).any(|w| w == b"url-list"));
});

//| } // namespace libtransmission::test
// [no-equivalent: namespace flattened]

// Rust-only regression test for BUG-27 (audit A07-B2): an untrusted peer's LTEP metadata_size was accepted at any
// positive value, so maybe_start_metadata_transfer resized metadata_ to that many bytes (up to 2^63). Not translated.
#[test]
fn is_valid_metadata_size_rejects_sizes_above_the_cap() {
    use crate::torrent_magnet::{tr_metadata_download, MaxMetadataSize};
    assert!(!tr_metadata_download::is_valid_metadata_size(1i64 << 40));
    assert!(!tr_metadata_download::is_valid_metadata_size(MaxMetadataSize + 1));
    assert!(!tr_metadata_download::is_valid_metadata_size(i64::MAX));
    assert!(tr_metadata_download::is_valid_metadata_size(MaxMetadataSize));
    assert!(tr_metadata_download::is_valid_metadata_size(1));
    assert!(!tr_metadata_download::is_valid_metadata_size(0));
    assert!(!tr_metadata_download::is_valid_metadata_size(-1));
}
