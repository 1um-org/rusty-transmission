use crate::*;
use crate::transmission::*;
use crate::torrent_metainfo::*;
use crate::tr_strbuf::*;
use crate::utils::*;
//@ upstream: tests/libtransmission/torrent-queue-test.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <fstream>
// [no-equivalent: #include of C++ standard library]
//| #include <map>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/torrent-queue.h>
use crate::torrent_queue::*;
//| #include <libtransmission/torrent.h>
use crate::torrent::*;
//|
//| #include "gtest/gtest.h"
// [no-equivalent: #include of gtest; see crate::shim::gtest]
//| #include "test-fixtures.h"
use super::test_fixtures::*;
use crate::shim::gtest::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| struct TorrentQueueTest : public libtransmission::test::SandboxedTest
//| {
//|     class MockMediator final : public tr_torrent_queue::Mediator
//|     {
//|     public:
//|         explicit MockMediator(TorrentQueueTest const& test)
//|             : test_{ test }
//|         {
//|         }
//|
// [no-equivalent: constructor; the fixture sets test_ in mediator_init()]
//|         [[nodiscard]] std::string config_dir() const override
//|         {
impl tr_torrent_queue__Mediator for TorrentQueueTest__MockMediator {
    fn config_dir(&self) -> Vec<u8> {
//|             return test_.sandboxDir();
            // SAFETY: test_ points at the fixture, which outlives the mediator
            return unsafe { (*self.test_).base.sandboxDir() };
//|         }
    }
//|
//|         [[nodiscard]] std::string store_filename(tr_torrent_id_t id) const override
//|         {
    fn store_filename(&self, id: tr_torrent_id_t) -> Vec<u8> {
//|             if (auto it = test_.torrents_.find(id); it != std::end(test_.torrents_))
//|             {
            // SAFETY: test_ points at the fixture, which outlives the mediator
            let t = unsafe { &*self.test_ };
            if let Some(&tor) = t.torrents_.get(&id) {
//|                 return it->second.store_filename();
                // SAFETY: tor points at a torrent owned by the test, alive for the whole test
                return unsafe { (*tor).store_filename() };
//|             }
            }
//|             return {};
            return Vec::new();
//|         }
    } }
//|
//|     private:
//|         TorrentQueueTest const& test_;
//|     };
// [no-equivalent: field; see struct TorrentQueueTest__MockMediator below]
struct TorrentQueueTest__MockMediator {
    test_: *const TorrentQueueTest,
}
//|
//|     std::map<tr_torrent_id_t, tr_torrent const&> torrents_;
// [no-equivalent: field; see struct TorrentQueueTest below]
//|
//|     MockMediator mediator_{ *this };
// [no-equivalent: field; see struct TorrentQueueTest below]
//|
//|     static auto constexpr TorFilenames = std::array{
//|         "Android-x86 8.1 r6 iso.torrent"sv,
//|         "debian-11.2.0-amd64-DVD-1.iso.torrent"sv,
//|         "ubuntu-18.04.6-desktop-amd64.iso.torrent"sv,
//|         "ubuntu-20.04.4-desktop-amd64.iso.torrent"sv,
//|     };
impl TorrentQueueTest {
    const TorFilenames: [&'static [u8]; 4] = [
        sv!("Android-x86 8.1 r6 iso.torrent"),
        sv!("debian-11.2.0-amd64-DVD-1.iso.torrent"),
        sv!("ubuntu-18.04.6-desktop-amd64.iso.torrent"),
        sv!("ubuntu-20.04.4-desktop-amd64.iso.torrent"),
    ];
//| };
}
#[repr(C)]
pub struct TorrentQueueTest {
    pub base: SandboxedTest,
    pub torrents_: std::collections::BTreeMap<tr_torrent_id_t, *const tr_torrent>,
    pub mediator_: TorrentQueueTest__MockMediator,
}
impl TorrentQueueTest {
    // [deviation: torrent_queue_test.001] C++ initialises mediator_ with *this in the member initialiser; the Rust fixture is moved after __new(), so the pointer is set by each test body before the queue is built.
    fn mediator_init(&mut self) {
        self.mediator_.test_ = self as *const TorrentQueueTest;
    }
}
impl Fixture for TorrentQueueTest {
    fn __new() -> Self {
        TorrentQueueTest {
            base: SandboxedTest::__new(),
            torrents_: std::collections::BTreeMap::new(),
            mediator_: TorrentQueueTest__MockMediator { test_: std::ptr::null() },
        }
    }
    fn SetUpTestSuite() { SandboxedTest::SetUpTestSuite() }
    fn SetUp(&mut self) { self.base.SetUp() }
    fn TearDown(&mut self) { self.base.TearDown() }
}
//|
//| TEST_F(TorrentQueueTest, addRemoveToFromQueue)
//| {
TEST_F!(TorrentQueueTest, addRemoveToFromQueue, |this| {
//|     auto queue = tr_torrent_queue{ mediator_ };
    this.mediator_init();
    let mut queue = tr_torrent_queue::new();
//|
//|     auto owned = std::vector<std::unique_ptr<tr_torrent>>{};
    let mut owned: Vec<Box<tr_torrent>> = Vec::new();
//|     for (auto const& name : TorFilenames)
//|     {
    for name in TorrentQueueTest::TorFilenames {
//|         auto const path = tr_pathbuf{ LIBTRANSMISSION_TEST_ASSETS_DIR, '/', name };
        let path = tr_pathbuf::from_parts(&[LIBTRANSMISSION_TEST_ASSETS_DIR.as_bytes(), b"/", name]);
//|         auto tm = tr_torrent_metainfo{};
        let mut tm = tr_torrent_metainfo::new();
//|         EXPECT_TRUE(tm.parse_torrent_file(path));
        EXPECT_TRUE!(tm.parse_torrent_file(path.sv(), None, None));
//|
//|         auto& tor = owned.emplace_back(std::make_unique<tr_torrent>(std::move(tm)));
        owned.push(tr_torrent::new(tm));
//|         tor->init_id(std::size(owned));
        let id = owned.len() as tr_torrent_id_t;
        let tor = owned.last_mut().unwrap().as_mut();
        tor.init_id(id);
//|         torrents_.try_emplace(tor->id(), *tor);
        this.torrents_.entry(tor.id()).or_insert(tor as *const tr_torrent);
//|         queue.add(tor->id());
        queue.add(tor.id());
//|     }
    }
//|
//|     for (size_t i = 0; i < std::size(owned); ++i)
//|     {
    for i in 0..owned.len() {
//|         EXPECT_EQ(i, queue.get_pos(owned[i]->id()));
        EXPECT_EQ!(i, queue.get_pos(owned[i].id()));
//|     }
    }
//|
//|     queue.remove(owned[1]->id());
    queue.remove(owned[1].id());
//|     queue.remove(owned[2]->id());
    queue.remove(owned[2].id());
//|     owned.erase(std::begin(owned) + 1, std::begin(owned) + 3);
    owned.drain(1..3);
//|     for (size_t i = 0; i < std::size(owned); ++i)
//|     {
    for i in 0..owned.len() {
//|         EXPECT_EQ(i, queue.get_pos(owned[i]->id()));
        EXPECT_EQ!(i, queue.get_pos(owned[i].id()));
//|     }
    }
//| }
});
//|
//| TEST_F(TorrentQueueTest, setQueuePos)
//| {
TEST_F!(TorrentQueueTest, setQueuePos, |this| {
//|     static auto constexpr QueuePos = std::array{ 1U, 3U, 0U, 2U };
    const QueuePos: [usize; 4] = [1, 3, 0, 2];
//|     static auto const ExpectedChangedIds = std::array<std::vector<tr_torrent_id_t>, std::size(QueuePos)>{ {
//|         // Queue order: 1, 2, 3, 4
//|         { 1, 2 },
//|         // Queue order: 2, 1, 3, 4
//|         { 1, 2, 3, 4 },
//|         // Queue order: 1, 3, 4, 2
//|         { 1, 3 },
//|         // Queue order: 3, 1, 4, 2
//|         {},
//|         // Queue order: 3, 1, 4, 2
//|     } };
    // [deviation: torrent_queue_test.002] C++ static const Vec table is a local let in Rust (a Vec cannot be a static initialiser); same values, same order.
    let ExpectedChangedIds: [Vec<tr_torrent_id_t>; 4] = [vec![1, 2], vec![1, 2, 3, 4], vec![1, 3], vec![]];
//|
//|     auto queue = tr_torrent_queue{ mediator_ };
    this.mediator_init();
    let mut queue = tr_torrent_queue::new();
//|
//|     auto owned = std::vector<std::unique_ptr<tr_torrent>>{};
    let mut owned: Vec<Box<tr_torrent>> = Vec::new();
//|     for (auto const& name : TorFilenames)
//|     {
    for name in TorrentQueueTest::TorFilenames {
//|         auto const path = tr_pathbuf{ LIBTRANSMISSION_TEST_ASSETS_DIR, '/', name };
        let path = tr_pathbuf::from_parts(&[LIBTRANSMISSION_TEST_ASSETS_DIR.as_bytes(), b"/", name]);
//|         auto tm = tr_torrent_metainfo{};
        let mut tm = tr_torrent_metainfo::new();
//|         EXPECT_TRUE(tm.parse_torrent_file(path));
        EXPECT_TRUE!(tm.parse_torrent_file(path.sv(), None, None));
//|
//|         auto& tor = owned.emplace_back(std::make_unique<tr_torrent>(std::move(tm)));
        owned.push(tr_torrent::new(tm));
//|         tor->init_id(std::size(owned));
        let id = owned.len() as tr_torrent_id_t;
        let tor = owned.last_mut().unwrap().as_mut();
        tor.init_id(id);
//|         torrents_.try_emplace(tor->id(), *tor);
        this.torrents_.entry(tor.id()).or_insert(tor as *const tr_torrent);
//|         queue.add(tor->id());
        queue.add(tor.id());
//|     }
    }
//|
//|     for (size_t i = 0; i < std::size(owned); ++i)
//|     {
    for i in 0..owned.len() {
//|         EXPECT_EQ(i, queue.get_pos(owned[i]->id()));
        EXPECT_EQ!(i, queue.get_pos(owned[i].id()));
//|     }
    }
//|
//|     for (size_t i = 0; i < std::size(owned); ++i)
//|     {
    for i in 0..owned.len() {
//|         auto const id = owned[i]->id();
        let id = owned[i].id();
//|         auto const pos = QueuePos[i];
        let pos = QueuePos[i];
//|         auto changed_ids = queue.set_pos(id, pos);
        let mut changed_ids = queue.set_pos(id, pos);
//|         std::sort(std::begin(changed_ids), std::end(changed_ids));
        changed_ids.sort();
//|         EXPECT_EQ(queue.get_pos(id), pos);
        EXPECT_EQ!(queue.get_pos(id), pos);
//|         EXPECT_EQ(changed_ids, ExpectedChangedIds[i]);
        EXPECT_EQ!(changed_ids, ExpectedChangedIds[i]);
//|         EXPECT_EQ(std::adjacent_find(std::begin(changed_ids), std::end(changed_ids)), std::end(changed_ids)); // check if unique
        EXPECT_EQ!(None, changed_ids.windows(2).position(|w| w[0] == w[1])); // check if unique
//|     }
    }
//|
//|     for (size_t i = 0; i < std::size(owned); ++i)
//|     {
    for i in 0..owned.len() {
//|         EXPECT_EQ(queue.get_pos(owned[i]->id()), QueuePos[i]);
        EXPECT_EQ!(queue.get_pos(owned[i].id()), QueuePos[i]);
//|     }
    }
//| }
});
//|
//| TEST_F(TorrentQueueTest, toFromFile)
//| {
TEST_F!(TorrentQueueTest, toFromFile, |this| {
//|     static auto constexpr ExpectedContents =
//|         "[\n"
//|         "    \"70341e8e1fe8778af23f6318ca75a22f8b1f1c05.torrent\",\n"
//|         "    \"c9a337562cb0360fd6f5ab40fd2b1b81d5325dbd.torrent\",\n"
//|         "    \"bc26c6bc83d0ca1a7bf9875df1ffc3fed81ff555.torrent\",\n"
//|         "    \"f09c8d0884590088f4004e010a928f8b6178c2fd.torrent\"\n"
//|         "]"sv;
    const ExpectedContents: &[u8] = sv!("[\n    \"70341e8e1fe8778af23f6318ca75a22f8b1f1c05.torrent\",\n    \"c9a337562cb0360fd6f5ab40fd2b1b81d5325dbd.torrent\",\n    \"bc26c6bc83d0ca1a7bf9875df1ffc3fed81ff555.torrent\",\n    \"f09c8d0884590088f4004e010a928f8b6178c2fd.torrent\"\n]");
//|
//|     auto queue = tr_torrent_queue{ mediator_ };
    this.mediator_init();
    let mut queue = tr_torrent_queue::new();
//|
//|     auto owned = std::vector<std::unique_ptr<tr_torrent>>{};
    let mut owned: Vec<Box<tr_torrent>> = Vec::new();
//|     for (auto const& name : TorFilenames)
//|     {
    for name in TorrentQueueTest::TorFilenames {
//|         auto const path = tr_pathbuf{ LIBTRANSMISSION_TEST_ASSETS_DIR, '/', name };
        let path = tr_pathbuf::from_parts(&[LIBTRANSMISSION_TEST_ASSETS_DIR.as_bytes(), b"/", name]);
//|         auto tm = tr_torrent_metainfo{};
        let mut tm = tr_torrent_metainfo::new();
//|         EXPECT_TRUE(tm.parse_torrent_file(path));
        EXPECT_TRUE!(tm.parse_torrent_file(path.sv(), None, None));
//|
//|         auto& tor = owned.emplace_back(std::make_unique<tr_torrent>(std::move(tm)));
        owned.push(tr_torrent::new(tm));
//|         tor->init_id(std::size(owned));
        let id = owned.len() as tr_torrent_id_t;
        let tor = owned.last_mut().unwrap().as_mut();
        tor.init_id(id);
//|         torrents_.try_emplace(tor->id(), *tor);
        this.torrents_.entry(tor.id()).or_insert(tor as *const tr_torrent);
//|         queue.add(tor->id());
        queue.add(tor.id());
//|     }
    }
//|
//|     queue.to_file();
    // [deviation: torrent_queue.002] the mediator is passed per call.
    queue.to_file(&this.mediator_);
//|
//|     auto f = std::ifstream{ sandboxDir() + "/queue.json" };
    let mut queue_json = this.base.sandboxDir();
    queue_json.extend_from_slice(b"/queue.json");
    let mut contents: Vec<u8> = Vec::new();
    // [deviation: torrent_queue_test.003] std::ifstream read in full replaced by tr_file_read (same bytes; test-only).
    // the EXPECT_EQ below fails if the read did not produce the expected contents
    let _ = tr_file_read(&queue_json, &mut contents, None);
//|     auto const contents = std::string{ std::istreambuf_iterator{ f }, std::istreambuf_iterator<decltype(f)::char_type>{} };
//|     EXPECT_EQ(contents, ExpectedContents);
    EXPECT_EQ!(contents, ExpectedContents);
//|     f.close();
// [no-equivalent: ifstream close; the file is read in full above]
//|
//|     auto const filenames = queue.from_file();
    let filenames = queue.from_file(&this.mediator_);
//|     ASSERT_EQ(std::size(filenames), std::size(owned));
    ASSERT_EQ!(filenames.len(), owned.len());
//|     for (size_t i = 0; i < std::size(filenames); ++i)
//|     {
    for i in 0..filenames.len() {
//|         EXPECT_EQ(filenames[i], owned[i]->store_filename());
        EXPECT_EQ!(filenames[i], owned[i].store_filename());
//|     }
    }
//| }
});
