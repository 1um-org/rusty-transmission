// Session-backed modes of driver_peer (msgs, handshake). Included by driver_peer.cc.
namespace
{
constexpr auto ZeroTorrentBase64 = "ZDg6YW5ub3VuY2UzMTpodHRwOi8vd3d3LmV4YW1wbGUuY29tL2Fubm91bmNlMTA6Y3JlYXRlZCBieTI1OlRyYW5zbWlzc2lvbi8yLjYxICgxMzQwNykxMzpjcmVhdGlvbiBkYXRlaTEzNTg3MDQwNzVlODplbmNvZGluZzU6VVRGLTg0OmluZm9kNTpmaWxlc2xkNjpsZW5ndGhpMTA0ODU3NmU0OnBhdGhsNzoxMDQ4NTc2ZWVkNjpsZW5ndGhpNDA5NmU0OnBhdGhsNDo0MDk2ZWVkNjpsZW5ndGhpNTEyZTQ6cGF0aGwzOjUxMmVlZTQ6bmFtZTI0OmZpbGVzLWZpbGxlZC13aXRoLXplcm9lczEyOnBpZWNlIGxlbmd0aGkzMjc2OGU2OnBpZWNlczY2MDpRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLOlf5A+Tz30nMBVuNM2hpV3wg/103OnByaXZhdGVpMGVlZQ=="sv;
constexpr auto V1Hash = "fa5794674a18241bec985ddc3390e3cb171345e4"sv;
constexpr auto MaxWaitSecs = 20;

tr_session* g_session = nullptr;
std::string g_dir;
std::string g_benc;

// run `f` on the session thread and wait for it to finish
template<typename F>
void on_session(F f)
{
    auto m = std::make_shared<std::mutex>();
    auto cv = std::make_shared<std::condition_variable>();
    auto done = std::make_shared<bool>(false);
    g_session->run_in_session_thread(
        [f, m, cv, done]()
        {
            f();
            {
                auto const lock = std::lock_guard{ *m };
                *done = true;
            }
            cv->notify_all();
        });
    auto lock = std::unique_lock{ *m };
    if (!cv->wait_for(lock, std::chrono::seconds{ MaxWaitSecs }, [&done] { return *done; }))
    {
        harness_abort("on_session: session thread did not finish");
    }
}

void session_setup()
{
    tr_lib_init();
    auto tmpl = std::string{ "/tmp/u9b-cpp-XXXXXX" };
    auto* const dir = mkdtemp(std::data(tmpl));
    if (dir == nullptr)
    {
        harness_abort_errno("mkdtemp failed", errno);
    }
    g_dir = dir;
    g_benc = tr_base64_decode(ZeroTorrentBase64);
    auto settings = tr_variant::make_map(16U);
    auto* const m = settings.get_if<tr_variant::Map>();
    m->insert_or_assign(TR_KEY_download_dir, std::string_view{ g_dir + "/dl" });
    m->insert_or_assign(TR_KEY_incomplete_dir, std::string_view{ g_dir + "/inc" });
    m->insert_or_assign(TR_KEY_port_forwarding_enabled, false);
    m->insert_or_assign(TR_KEY_dht_enabled, false);
    m->insert_or_assign(TR_KEY_lpd_enabled, false);
    m->insert_or_assign(TR_KEY_utp_enabled, false);
    m->insert_or_assign(TR_KEY_pex_enabled, true);
    m->insert_or_assign(TR_KEY_message_level, static_cast<int64_t>(TR_LOG_OFF));
    m->insert_or_assign(TR_KEY_peer_port, static_cast<int64_t>(std::getenv("U9B_PEER_PORT") != nullptr ? std::atoi(std::getenv("U9B_PEER_PORT")) : 51413));
    m->insert_or_assign(TR_KEY_peer_port_random_on_start, false);
    m->insert_or_assign(TR_KEY_rpc_enabled, false);
    tr_sys_dir_create(g_dir + "/blocklists", TR_SYS_DIR_CREATE_PARENTS, 0700);
    g_session = tr_sessionInit(g_dir, true, settings);
}

void session_teardown()
{
    if (g_session != nullptr)
    {
        tr_sessionClose(g_session, 5);
        g_session = nullptr;
    }
}

struct Verified
{
    std::mutex m;
    std::condition_variable cv;
    bool done = false;
};

tr_torrent* new_torrent(bool magnet)
{
    auto* const ctor = tr_ctorNew(g_session);
    auto verified = std::make_shared<Verified>();
    if (magnet)
    {
        ctor->set_metainfo_from_magnet_link(V1Hash);
    }
    else
    {
        auto error = tr_error{};
        tr_ctorSetMetainfo(ctor, std::data(g_benc), std::size(g_benc), &error);
        ctor->set_verify_done_callback(
            [verified](tr_torrent*)
            {
                {
                    auto const lock = std::lock_guard{ verified->m };
                    verified->done = true;
                }
                verified->cv.notify_all();
            });
    }
    tr_ctorSetPaused(ctor, TR_FORCE, true);
    auto* const tor = tr_torrentNew(ctor, nullptr);
    tr_ctorFree(ctor);
    if (tor != nullptr && !magnet)
    {
        auto lock = std::unique_lock{ verified->m };
        if (!verified->cv.wait_for(lock, std::chrono::seconds{ MaxWaitSecs }, [&verified] { return verified->done; }))
        {
            harness_abort("new_torrent: verify did not finish");
        }
    }
    return tor;
}

void remove_torrent(tr_torrent* tor)
{
    auto hash = tr_sha1_digest_t{};
    on_session(
        [&]
        {
            hash = tor->info_hash();
            tr_torrentRemove(tor, false, nullptr, nullptr);
        });
    for (int i = 0; i < 2000; ++i)
    {
        auto gone = false;
        on_session([&] { gone = g_session->torrents().get(hash) == nullptr; });
        if (gone)
        {
            return;
        }
        std::this_thread::sleep_for(std::chrono::milliseconds{ 2 });
    }
    harness_abort("remove_torrent: torrent still present");
}

struct SocketPair
{
    std::array<evutil_socket_t, 2> fds = { -1, -1 };
};

SocketPair make_socketpair()
{
    auto sp = SocketPair{};
    if (evutil_socketpair(AF_UNIX, SOCK_STREAM, 0, std::data(sp.fds)) != 0)
    {
        harness_abort_errno("socketpair failed", errno);
    }
    if (evutil_make_socket_nonblocking(sp.fds[0]) < 0 || evutil_make_socket_nonblocking(sp.fds[1]) < 0)
    {
        harness_abort_errno("fcntl O_NONBLOCK failed", errno);
    }
    return sp;
}

void send_all(evutil_socket_t sock, std::string_view data)
{
    auto const* walk = std::data(data);
    auto len = std::size(data);
    auto spins = 0;
    while (len > 0 && spins < 20000)
    {
        auto const n = send(sock, walk, len, 0);
        if (n > 0)
        {
            len -= static_cast<size_t>(n);
            walk += n;
            spins = 0;
        }
        else
        {
            ++spins;
            std::this_thread::sleep_for(std::chrono::milliseconds{ 1 });
        }
    }
}

// read everything currently available from `sock`
std::string recv_all(evutil_socket_t sock)
{
    auto out = std::string{};
    auto buf = std::array<char, 4096>{};
    for (;;)
    {
        auto const n = recv(sock, std::data(buf), std::size(buf), 0);
        if (n <= 0)
        {
            break;
        }
        out.append(std::data(buf), static_cast<size_t>(n));
    }
    return out;
}

// wait until the session thread has consumed what we sent (`in_session` is its end of the pair), then keep
// collecting what the peer under test wrote to `ours` until it stays quiet for several rounds
template<typename F>
void settle(evutil_socket_t in_session, evutil_socket_t ours, std::string& out, F flush, size_t min_out = 0)
{
    auto const deadline = std::chrono::steady_clock::now() + std::chrono::seconds{ 5 };
    auto last = -1;
    auto same = 0;
    for (int i = 0; i < 4000 && same < 20; ++i)
    {
        auto n = 0;
        ioctl(in_session, FIONREAD, &n);
        on_session(flush);
        out += recv_all(ours);
        if (n == 0)
        {
            break;
        }
        same = n == last ? same + 1 : 0;
        last = n;
        std::this_thread::sleep_for(std::chrono::milliseconds{ 2 });
    }
    // small writes wait for the next bandwidth pulse (500 ms) in a real session; flush them as the pulse would
    auto quiet = 0;
    for (int rounds = 0; quiet < 5 && rounds < 2000; ++rounds)
    {
        on_session(flush);
        std::this_thread::sleep_for(std::chrono::milliseconds{ 2 });
        auto const got = recv_all(ours);
        out += got;
        // an unoptimised build needs a long time for the Diffie-Hellman step: wait for the reply we know must come
        quiet = std::empty(got) && (std::size(out) >= min_out || std::chrono::steady_clock::now() > deadline) ? quiet + 1 : 0;
    }
    if (quiet < 5)
    {
        harness_abort("settle: peer output never went quiet");
    }
}

// ---

struct EventLog
{
    std::mutex m;
    std::vector<std::string> lines;
};

void peer_callback(tr_peerMsgs* /*peer*/, tr_peer_event const& ev, void* data)
{
    auto* const log = static_cast<EventLog*>(data);
    std::string s;
    put(s, "EVENT type=%d piece=%u offset=%u length=%u err=%d port=%u", static_cast<int>(ev.type), ev.pieceIndex, ev.offset, ev.length, ev.err, static_cast<unsigned>(ev.port.host()));
    if (ev.bitfield != nullptr)
    {
        auto const raw = ev.bitfield->raw();
        put(s, " bf=%zu/%zu:%s", ev.bitfield->count(), ev.bitfield->size(), hexcap(raw).c_str());
    }
    auto const lock = std::lock_guard{ log->m };
    log->lines.push_back(s);
}

std::string tri(std::optional<bool> const& v)
{
    return v ? (*v ? "1"s : "0"s) : "-"s;
}

void dump_pool(std::string& rec, tr_torrent* tor)
{
    for (auto const af : { TR_AF_INET, TR_AF_INET6 })
    {
        auto const pex = tr_peerMgrGetPeers(tor, af, TR_PEERS_INTERESTING, 1000);
        put(rec, "POOL%d\n", af == TR_AF_INET ? 4 : 6);
        dump_pex_vec(rec, pex);
    }
}

// msgs: [flags:1][wire bytes...]
// flags bit0: magnet torrent (no metainfo), bit1: fext, bit2: ltep, bit3: dht, bit4: pulse() at the end
void do_msgs(std::string const& d, std::string& rec)
{
    if (std::empty(d))
    {
        rec = "STATUS SHORT\n";
        return;
    }
    auto const flags = static_cast<uint8_t>(d[0]);
    auto const wire = std::string_view{ d }.substr(1);
    auto const magnet = (flags & 1U) != 0U;
    auto* const tor = new_torrent(magnet);
    if (tor == nullptr)
    {
        rec = "STATUS NOTORRENT\n";
        return;
    }

    auto const sp = make_socketpair();
    auto const addr = tr_socket_address{ *tr_address::from_string("127.0.0.1"sv), tr_port::from_host(8080) };
    auto log = EventLog{};
    auto io = std::shared_ptr<tr_peerIo>{};
    auto info = std::shared_ptr<tr_peer_info>{};
    auto msgs = std::shared_ptr<tr_peerMsgs>{};
    auto peer_id = tr_peer_id_t{};
    std::memcpy(std::data(peer_id), "-XX0001-u9bu9bu9bu9b", 20);

    on_session(
        [&]
        {
            io = tr_peerIo::new_incoming(g_session, &g_session->top_bandwidth_, tr_peer_socket(g_session, addr, sp.fds[0]));
            io->set_supports_fext((flags & 2U) != 0U);
            io->set_supports_ltep((flags & 4U) != 0U);
            io->set_supports_dht((flags & 8U) != 0U);
            info = std::make_shared<tr_peer_info>(addr.address(), uint8_t{ 0 }, TR_PEER_FROM_INCOMING, []() { return tr_port{}; });
            msgs = tr_peerMsgs::create(*tor, info, io, peer_id, peer_callback, &log);
            // the bandwidth pulse (every 500 ms) would enable the io; do it now
            io->set_enabled(TR_UP, true);
            io->set_enabled(TR_DOWN, true);
        });

    auto out = std::string{};
    send_all(sp.fds[1], wire);
    settle(sp.fds[0], sp.fds[1], out, [&] { if (io) { io->flush_outgoing_protocol_msgs(); } });
    if ((flags & 16U) != 0U)
    {
        on_session([&] { msgs->pulse(); });
        settle(sp.fds[0], sp.fds[1], out, [&] { if (io) { io->flush_outgoing_protocol_msgs(); } });
    }

    rec += "STATUS OK\n";
    on_session(
        [&]
        {
            put(rec, "OUT %zu %s\n", std::size(out), hexs(out).c_str());
            for (auto const& l : log.lines)
            {
                rec += l + "\n";
            }
            put(rec,
                "MSGS choked=%d interested=%d peer_choked=%d peer_interested=%d disc=%d up=%d down=%d ua=%s\n",
                static_cast<int>(msgs->client_is_choked()),
                static_cast<int>(msgs->client_is_interested()),
                static_cast<int>(msgs->peer_is_choked()),
                static_cast<int>(msgs->peer_is_interested()),
                static_cast<int>(msgs->is_disconnecting()),
                static_cast<int>(msgs->is_active(TR_UP)),
                static_cast<int>(msgs->is_active(TR_DOWN)),
                esc(msgs->user_agent().sv()).c_str());
            dump_bf(rec, "HAVE", msgs->has());
            put(rec,
                "INFO seed=%d upload_only=%d utp=%s enc=%s holepunch=%s connectable=%s port=%u pexflags=%u prio=%u\n",
                static_cast<int>(info->is_seed()),
                static_cast<int>(info->is_upload_only()),
                tri(info->supports_utp()).c_str(),
                tri(info->prefers_encryption()).c_str(),
                tri(info->supports_holepunch()).c_str(),
                tri(info->is_connectable()).c_str(),
                static_cast<unsigned>(info->listen_port().host()),
                static_cast<unsigned>(info->pex_flags()),
                static_cast<unsigned>(info->get_canonical_priority()));
            put(rec, "TOR has_metainfo=%d pieces=%zu known_connectable=%zu\n", static_cast<int>(tor->has_metainfo()), static_cast<size_t>(tor->piece_count()), tr_peer_info::known_connectable_count());
            dump_pool(rec, tor);
        });

    on_session(
        [&]
        {
            msgs.reset();
            info.reset();
            io.reset();
        });
    tr_net_close_socket(sp.fds[1]);
    remove_torrent(tor);
}

// ---

class MediatorMock final : public tr_handshake::Mediator
{
public:
    [[nodiscard]] std::optional<TorrentInfo> torrent(tr_sha1_digest_t const& info_hash) const override
    {
        if (auto const iter = torrents.find(info_hash); iter != std::end(torrents))
        {
            return iter->second;
        }
        return {};
    }

    [[nodiscard]] std::optional<TorrentInfo> torrent_from_obfuscated(tr_sha1_digest_t const& obfuscated) const override
    {
        for (auto const& [info_hash, info] : torrents)
        {
            if (obfuscated == tr_sha1::digest("req2"sv, info.info_hash))
            {
                return info;
            }
        }
        return {};
    }

    [[nodiscard]] libtransmission::TimerMaker& timer_maker() override
    {
        return g_session->timerMaker();
    }

    [[nodiscard]] bool allows_dht() const override
    {
        return false;
    }

    [[nodiscard]] size_t pad(void* setme, size_t /*maxlen*/) const override
    {
        std::fill_n(static_cast<char*>(setme), 10, ' ');
        return 10;
    }

    [[nodiscard]] tr_message_stream_encryption::DH::private_key_bigend_t private_key() const override
    {
        return private_key_;
    }

    void set_utp_failed(tr_sha1_digest_t const& /*info_hash*/, tr_socket_address const& /*socket_address*/) override
    {
    }

    std::map<tr_sha1_digest_t, TorrentInfo> torrents;
    tr_message_stream_encryption::DH::private_key_bigend_t private_key_ = {};
};

// handshake: [flags:1][wire bytes...]
// flags bits0-1: encryption mode (0 clear preferred, 1 encryption preferred, 2 encryption required, 3 clear preferred),
// bit2: first torrent not running, bit3: second torrent is done, bit4: no torrents known,
// bit7: staged delivery, as handshake-test.cc does for encrypted handshakes (first 96 bytes (Ya or Yb), wait for our
// reply, then the rest; for an outgoing connection wait for our Ya before the first chunk),
// bit5: outgoing connection (a loopback TCP pair; the expected info hash is the Ubuntu one, or the "abcde" one with bit6)
void do_handshake(std::string const& d, std::string& rec)
{
    if (std::empty(d))
    {
        rec = "STATUS SHORT\n";
        return;
    }
    auto const flags = static_cast<uint8_t>(d[0]);
    auto const wire = std::string_view{ d }.substr(1);
    static constexpr tr_encryption_mode Modes[] = { TR_CLEAR_PREFERRED, TR_ENCRYPTION_PREFERRED, TR_ENCRYPTION_REQUIRED, TR_CLEAR_PREFERRED };

    auto mediator = MediatorMock{};
    auto our_id = tr_peer_id_t{};
    std::memcpy(std::data(our_id), "-TR4140-u9bu9bu9bu9b", 20);
    if ((flags & 16U) == 0U)
    {
        mediator.torrents.emplace(
            tr_sha1::digest("abcde"sv),
            tr_handshake::Mediator::TorrentInfo{ tr_sha1::digest("abcde"sv), our_id, tr_torrent_id_t{ 100 }, true, (flags & 4U) == 0U });
        auto const ubuntu = *tr_sha1_from_string("2c6b6858d61da9543d4231a71db4b1c9264b0685"sv);
        mediator.torrents.emplace(ubuntu, tr_handshake::Mediator::TorrentInfo{ ubuntu, our_id, tr_torrent_id_t{ 101 }, (flags & 8U) != 0U, true });
    }
    auto const key = tr_base64_decode("0EYKCwBWQ4Dg9kX3c5xxjVtBDKw="sv);
    std::memcpy(std::data(mediator.private_key_), std::data(key), std::size(mediator.private_key_));

    auto const outgoing = (flags & 32U) != 0U;
    auto sp = outgoing ? SocketPair{} : make_socketpair();
    auto addr = tr_socket_address{ *tr_address::from_string("127.0.0.1"sv), tr_port::from_host(8080) };
    auto const want_hash = (flags & 64U) != 0U ? tr_sha1::digest("abcde"sv) : *tr_sha1_from_string("2c6b6858d61da9543d4231a71db4b1c9264b0685"sv);
    auto lfd = -1;
    if (outgoing)
    {
        lfd = socket(AF_INET, SOCK_STREAM, 0);
        auto sa = sockaddr_in{};
        sa.sin_family = AF_INET;
        sa.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
        if (lfd < 0 || bind(lfd, reinterpret_cast<sockaddr*>(&sa), sizeof(sa)) != 0 || listen(lfd, 1) != 0)
        {
            harness_abort_errno("listener socket setup failed", errno);
        }
        auto len = socklen_t{ sizeof(sa) };
        if (getsockname(lfd, reinterpret_cast<sockaddr*>(&sa), &len) != 0)
        {
            harness_abort_errno("getsockname failed", errno);
        }
        addr = tr_socket_address{ *tr_address::from_string("127.0.0.1"sv), tr_port::from_network(sa.sin_port) };
    }
    auto io = std::shared_ptr<tr_peerIo>{};
    auto result = std::optional<tr_handshake::Result>{};
    auto result_m = std::make_shared<std::mutex>();
    auto handshake = std::unique_ptr<tr_handshake>{};
    on_session(
        [&]
        {
            io = outgoing ? tr_peerIo::new_outgoing(g_session, &g_session->top_bandwidth_, addr, want_hash, false, false) :
                            tr_peerIo::new_incoming(g_session, &g_session->top_bandwidth_, tr_peer_socket(g_session, addr, sp.fds[0]));
            handshake = std::make_unique<tr_handshake>(
                &mediator,
                io,
                Modes[flags & 3U],
                [&result, result_m](auto const& res)
                {
                    auto const lock = std::lock_guard{ *result_m };
                    result = res;
                    return true;
                });
            io->set_enabled(TR_UP, true);
            io->set_enabled(TR_DOWN, true);
        });
    if (outgoing)
    {
        auto pfd = pollfd{ lfd, POLLIN, 0 };
        if (poll(&pfd, 1, 3000) <= 0)
        {
            rec = "STATUS NOACCEPT\n";
            on_session([&] { handshake.reset(); io.reset(); });
            close(lfd);
            return;
        }
        sp.fds[1] = accept(lfd, nullptr, nullptr);
        if (sp.fds[1] < 0 || evutil_make_socket_nonblocking(sp.fds[1]) < 0)
        {
            harness_abort_errno("accept failed", errno);
        }
        close(lfd);
    }

    auto out = std::string{};
    auto const flush = [&] { if (io) { io->flush_outgoing_protocol_msgs(); } };
    if ((flags & 128U) == 0U)
    {
        send_all(sp.fds[1], wire);
        settle(sp.fds[0], sp.fds[1], out, flush);
    }
    else
    {
        // known replies in an encrypted exchange: our Ya (96 bytes) when we connect out; our Yb (96 bytes) when
        // a peer connects in; our HASH('req1') etc. after the peer's Yb when we connect out
        auto const enc = (flags & 3U) == 1U || (flags & 3U) == 2U;
        if (outgoing)
        {
            settle(sp.fds[0], sp.fds[1], out, flush, enc ? 96 : 0); // our Ya
        }
        send_all(sp.fds[1], wire.substr(0, 96));
        settle(sp.fds[0], sp.fds[1], out, flush, std::size(wire) >= 96 && enc ? (outgoing ? 96 + 30 : 96) : 0);
        send_all(sp.fds[1], wire.substr(std::min<size_t>(96, std::size(wire))));
        settle(sp.fds[0], sp.fds[1], out, flush);
    }

    rec += "STATUS OK\n";
    on_session(
        [&]
        {
            auto const lock = std::lock_guard{ *result_m };
            put(rec, "OUT %zu %s\n", std::size(out), hexs(out).c_str());
            if (!result)
            {
                rec += "RESULT pending\n";
            }
            else
            {
                put(rec,
                    "RESULT connected=%d read_anything=%d peer_id=%s same_io=%d\n",
                    static_cast<int>(result->is_connected),
                    static_cast<int>(result->read_anything_from_peer),
                    result->peer_id ? hex(std::begin(*result->peer_id), std::end(*result->peer_id)).c_str() : "-",
                    static_cast<int>(result->io == io));
            }
            if (!io)
            {
                harness_abort("peer io is null after the handshake");
            }
            auto const& th = io->torrent_hash();
            put(rec,
                "IO hash=%s fext=%d ltep=%d dht=%d enc=%d utp=%d incoming=%d\n",
                hex(std::begin(th), std::end(th)).c_str(),
                static_cast<int>(io->supports_fext()),
                static_cast<int>(io->supports_ltep()),
                static_cast<int>(io->supports_dht()),
                static_cast<int>(io->is_encrypted()),
                static_cast<int>(io->is_utp()),
                static_cast<int>(io->is_incoming()));
        });
    on_session(
        [&]
        {
            handshake.reset();
            result.reset();
            io.reset();
        });
    tr_net_close_socket(sp.fds[1]);
}
} // namespace
