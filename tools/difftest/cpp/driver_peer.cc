// C++ half of the peer-wire differential test (U9b). Prints one canonical record per input;
// the Rust half (tools/difftest/src/bin/difftest-peer.rs) prints the same format. Keep the two in step.
// Usage: driver_peer <compact|bitfield|clientid|mse|announce|scrape|msgs|handshake> <file>...
#include <unistd.h>
#include <arpa/inet.h>
#include <netinet/in.h>
#include <poll.h>
#include <sys/ioctl.h>
#include <sys/socket.h>

#include <algorithm>
#include <array>
#include <atomic>
#include <chrono>
#include <condition_variable>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <fstream>
#include <iterator>
#include <map>
#include <memory>
#include <mutex>
#include <optional>
#include <string>
#include <string_view>
#include <thread>
#include <utility>
#include <vector>

#define LIBTRANSMISSION_ANNOUNCER_MODULE

#include <event2/util.h>

#include "libtransmission/transmission.h"

#include "libtransmission/announcer-common.h"
#include "libtransmission/bitfield.h"
#include "libtransmission/clients.h"
#include "libtransmission/crypto-utils.h"
#include "libtransmission/error.h"
#include "libtransmission/handshake.h"
#include "libtransmission/net.h"
#include "libtransmission/peer-io.h"
#include "libtransmission/peer-mgr.h"
#include "libtransmission/peer-mse.h"
#include "libtransmission/peer-msgs.h"
#include "libtransmission/peer-socket.h"
#include "libtransmission/session.h"
#include "libtransmission/timer.h"
#include "libtransmission/torrent-ctor.h"
#include "libtransmission/torrent-metainfo.h"
#include "libtransmission/torrent.h"
#include "libtransmission/utils.h"
#include "libtransmission/variant.h"

using namespace std::literals;

namespace
{
template<typename It>
std::string hex(It begin, It end)
{
    std::string s;
    char buf[4];
    for (; begin != end; ++begin)
    {
        std::snprintf(buf, sizeof(buf), "%02x", static_cast<unsigned>(static_cast<unsigned char>(*begin)));
        s += buf;
    }
    return s;
}

std::string hexs(std::string_view v)
{
    return hex(std::begin(v), std::end(v));
}

// hex of `v`, or length and FNV-1a if it is longer than 2048 bytes (a peer can make a bitfield 512 MiB long)
std::string hexcap(std::vector<uint8_t> const& v)
{
    if (std::size(v) <= 2048U)
    {
        return hex(std::begin(v), std::end(v));
    }
    auto h = uint64_t{ 14695981039346656037ULL };
    for (auto const c : v)
    {
        h = (h ^ c) * 1099511628211ULL;
    }
    char buf[64];
    std::snprintf(buf, sizeof(buf), "big:%zu:%016llx", std::size(v), static_cast<unsigned long long>(h));
    return buf;
}

std::string esc(std::string_view b)
{
    std::string s;
    char buf[8];
    for (unsigned char c : b)
    {
        if (c == '\\')
        {
            s += "\\\\";
        }
        else if (c >= 0x20 && c < 0x7f)
        {
            s += static_cast<char>(c);
        }
        else
        {
            std::snprintf(buf, sizeof(buf), "\\x%02x", c);
            s += buf;
        }
    }
    return s;
}

template<typename... A>
void put(std::string& rec, char const* fmt, A... a)
{
    auto const n = std::snprintf(nullptr, 0, fmt, a...);
    if (n > 0)
    {
        auto buf = std::string(static_cast<size_t>(n) + 1, '\0');
        std::snprintf(std::data(buf), std::size(buf), fmt, a...);
        buf.resize(static_cast<size_t>(n));
        rec += buf;
    }
}

std::string opt(std::optional<int64_t> const& v)
{
    return v ? std::to_string(*v) : "-"s;
}

// ---

std::string addr_str(tr_address const& a)
{
    return a.is_valid() ? a.display_name() : "invalid"s;
}

void dump_socket_address(std::string& rec, tr_socket_address const& sa, uint8_t flags, tr_socket_address const* prev)
{
    auto const& a = sa.address();
    auto mapped = std::string{ "-" };
    if (a.is_ipv6())
    {
        if (auto const m = a.from_ipv4_mapped(); m)
        {
            mapped = addr_str(*m);
        }
    }
    auto vfp = std::string{};
    for (int from = 0; from < TR_PEER_FROM_N_TYPES; ++from)
    {
        vfp += sa.is_valid_for_peers(static_cast<tr_peer_from>(from)) ? '1' : '0';
    }
    std::array<char, 40> buf = {};
    auto* const out = reinterpret_cast<std::byte*>(std::data(buf));
    auto* const end = sa.to_compact(out);
    auto const cmp = prev != nullptr ? sa.compare(*prev) : 0;
    put(rec,
        "PEX %s type=%d port=%u valid=%d gu=%d any=%d flags=%u vfp=%s mapped=%s cmp=%d compact=%s\n",
        sa.display_name().c_str(),
        static_cast<int>(a.type),
        static_cast<unsigned>(sa.port().host()),
        static_cast<int>(sa.is_valid()),
        static_cast<int>(a.is_global_unicast()),
        static_cast<int>(a.is_any()),
        static_cast<unsigned>(flags),
        vfp.c_str(),
        mapped.c_str(),
        cmp < 0 ? -1 : (cmp > 0 ? 1 : 0),
        hex(std::data(buf), std::data(buf) + (end - out)).c_str());
}

void dump_pex_vec(std::string& rec, std::vector<tr_pex> const& v)
{
    put(rec, "N %zu\n", std::size(v));
    for (size_t i = 0; i < std::size(v); ++i)
    {
        dump_socket_address(rec, v[i].socket_address, v[i].flags, i > 0 ? &v[i - 1].socket_address : nullptr);
    }
}

// compact: [flags:1][len:2 BE][compact bytes...][added_f bytes: rest]
void do_compact(std::string const& d, std::string& rec)
{
    if (std::size(d) < 3)
    {
        rec = "STATUS SHORT\n";
        return;
    }
    auto const flags = static_cast<uint8_t>(d[0]);
    auto const v6 = (flags & 1U) != 0U;
    auto const with_f = (flags & 2U) != 0U;
    auto const want = static_cast<size_t>((static_cast<uint8_t>(d[1]) << 8U) | static_cast<uint8_t>(d[2]));
    auto const clen = std::min(want, std::size(d) - 3);
    auto const compact = d.substr(3, clen);
    auto const fbytes = d.substr(3 + clen);
    rec += "STATUS OK\n";
    put(rec, "FAM %d CLEN %zu FLEN %zu WITHF %d\n", v6 ? 6 : 4, std::size(compact), std::size(fbytes), static_cast<int>(with_f));
    auto const pex = v6 ? tr_pex::from_compact_ipv6(
                              std::data(compact),
                              std::size(compact),
                              with_f ? reinterpret_cast<uint8_t const*>(std::data(fbytes)) : nullptr,
                              std::size(fbytes)) :
                          tr_pex::from_compact_ipv4(
                              std::data(compact),
                              std::size(compact),
                              with_f ? reinterpret_cast<uint8_t const*>(std::data(fbytes)) : nullptr,
                              std::size(fbytes));
    dump_pex_vec(rec, pex);
    // the single-address helpers read a fixed number of bytes
    if (v6 && std::size(compact) >= 16)
    {
        auto const [a, p] = tr_address::from_compact_ipv6(reinterpret_cast<std::byte const*>(std::data(compact)));
        put(rec, "ADDR6 %s adv=%d\n", addr_str(a).c_str(), static_cast<int>(p - reinterpret_cast<std::byte const*>(std::data(compact))));
    }
    if (!v6 && std::size(compact) >= 4)
    {
        auto const [a, p] = tr_address::from_compact_ipv4(reinterpret_cast<std::byte const*>(std::data(compact)));
        put(rec, "ADDR4 %s adv=%d\n", addr_str(a).c_str(), static_cast<int>(p - reinterpret_cast<std::byte const*>(std::data(compact))));
    }
    if (std::size(compact) >= 2)
    {
        auto const [port, p] = tr_port::from_compact(reinterpret_cast<std::byte const*>(std::data(compact)));
        put(rec, "PORT %u adv=%d\n", static_cast<unsigned>(port.host()), static_cast<int>(p - reinterpret_cast<std::byte const*>(std::data(compact))));
    }
}

// ---

struct Reader
{
    std::string const& d;
    size_t pos = 0;

    [[nodiscard]] bool eof() const
    {
        return pos >= std::size(d);
    }

    uint8_t u8()
    {
        return pos < std::size(d) ? static_cast<uint8_t>(d[pos++]) : uint8_t{ 0 };
    }

    uint16_t u16()
    {
        auto const hi = u8();
        return static_cast<uint16_t>((hi << 8U) | u8());
    }

    std::vector<uint8_t> bytes(size_t n)
    {
        auto ret = std::vector<uint8_t>{};
        for (size_t i = 0; i < n && !eof(); ++i)
        {
            ret.push_back(u8());
        }
        return ret;
    }
};

void dump_bf(std::string& rec, char const* tag, tr_bitfield const& bf)
{
    auto const n = bf.size();
    auto const raw = bf.raw();
    put(rec,
        "%s size=%zu count=%zu all=%d none=%d valid=%d empty=%d pct=%08x raw=%s",
        tag,
        n,
        bf.count(),
        static_cast<int>(bf.has_all()),
        static_cast<int>(bf.has_none()),
        static_cast<int>(bf.is_valid()),
        static_cast<int>(bf.empty()),
        [&]
        {
            auto const p = bf.percent();
            uint32_t u = 0;
            std::memcpy(&u, &p, sizeof(u));
            return static_cast<unsigned>(u);
        }(),
        hexcap(raw).c_str());
    auto tests = std::string{};
    for (size_t i : { size_t{ 0 }, size_t{ 1 }, size_t{ 7 }, size_t{ 8 }, n / 2, n > 0 ? n - 1 : 0, n, n + 1, n + 9 })
    {
        tests += bf.test(i) ? '1' : '0';
    }
    put(rec, " tests=%s", tests.c_str());
    if (n > 1)
    {
        put(rec, " c=%zu,%zu,%zu", bf.count(0, n), bf.count(n / 2, n), bf.count(0, n / 2 + 1));
    }
    rec += "\n";
}

// bitfield: [bit_count:2 BE] then ops
void do_bitfield(std::string const& d, std::string& rec)
{
    auto r = Reader{ d };
    auto const n = static_cast<size_t>(r.u16());
    auto bf = tr_bitfield{ n };
    rec += "STATUS OK\n";
    dump_bf(rec, "INIT", bf);
    for (int step = 0; !r.eof() && step < 64; ++step)
    {
        auto const op = r.u8() % 11U;
        switch (op)
        {
        case 0:
            {
                auto const i = static_cast<size_t>(r.u16()) % (n + 16);
                bf.set(i);
                put(rec, "OP set %zu\n", i);
                break;
            }
        case 1:
            {
                auto const i = static_cast<size_t>(r.u16()) % (n + 16);
                bf.unset(i);
                put(rec, "OP unset %zu\n", i);
                break;
            }
        case 2:
        case 3:
            {
                auto b = static_cast<size_t>(r.u16()) % (n + 9);
                auto e = static_cast<size_t>(r.u16()) % (n + 9);
                if (b > e)
                {
                    std::swap(b, e);
                }
                bf.set_span(b, e, op == 2U);
                put(rec, "OP span %zu %zu %d\n", b, e, static_cast<int>(op == 2U));
                break;
            }
        case 4:
            bf.set_has_all();
            rec += "OP has_all\n";
            break;
        case 5:
            bf.set_has_none();
            rec += "OP has_none\n";
            break;
        case 6:
            {
                auto const len = static_cast<size_t>(r.u8()) % 40U;
                auto const raw = r.bytes(len);
                bf.set_raw(std::data(raw), std::size(raw));
                put(rec, "OP raw %zu\n", std::size(raw));
                break;
            }
        case 7:
            {
                auto const len = static_cast<size_t>(r.u8()) % 40U;
                auto const raw = r.bytes(len);
                auto flags = std::vector<char>{};
                for (auto const c : raw)
                {
                    flags.push_back(static_cast<char>(c & 1U));
                }
                auto const bools = std::make_unique<bool[]>(std::size(flags) + 1);
                for (size_t i = 0; i < std::size(flags); ++i)
                {
                    bools[i] = flags[i] != 0;
                }
                bf.set_from_bools(bools.get(), std::size(flags));
                put(rec, "OP bools %zu\n", std::size(flags));
                break;
            }
        default:
            {
                auto other = tr_bitfield{ n };
                auto const sub = r.u8() % 4U;
                if (sub == 0U)
                {
                    other.set_has_all();
                }
                else if (sub == 1U)
                {
                    other.set_has_none();
                }
                else
                {
                    auto const raw = r.bytes(static_cast<size_t>(r.u8()) % 40U);
                    other.set_raw(std::data(raw), std::size(raw));
                }
                if (op == 8U)
                {
                    bf |= other;
                    rec += "OP or\n";
                }
                else if (op == 9U)
                {
                    bf &= other;
                    rec += "OP and\n";
                }
                else
                {
                    put(rec, "OP intersects %d\n", static_cast<int>(bf.intersects(other)));
                }
                dump_bf(rec, "OTHER", other);
                break;
            }
        }
        dump_bf(rec, "ST", bf);
    }
}

// ---

void do_clientid(std::string const& d, std::string& rec)
{
    auto id = tr_peer_id_t{};
    for (size_t i = 0; i < std::size(id) && i < std::size(d); ++i)
    {
        id[i] = static_cast<uint8_t>(d[i]);
    }
    auto buf = std::array<char, 128>{};
    tr_clientForId(std::data(buf), std::size(buf), id);
    rec += "STATUS OK\n";
    put(rec, "NAME %s\n", esc(std::data(buf)).c_str());
    auto small = std::array<char, 9>{};
    tr_clientForId(std::data(small), std::size(small), id);
    put(rec, "SMALL %s\n", esc(std::data(small)).c_str());
}

// ---

// mse: [priv:20][peer pub:96][info_hash:20][data...]
void do_mse(std::string const& d_in, std::string& rec)
{
    auto d = d_in;
    d.resize(std::max<size_t>(std::size(d), 136), '\0');
    auto priv = tr_message_stream_encryption::DH::private_key_bigend_t{};
    std::memcpy(std::data(priv), std::data(d), 20);
    auto peer = tr_message_stream_encryption::DH::key_bigend_t{};
    std::memcpy(std::data(peer), std::data(d) + 20, 96);
    auto ih = tr_sha1_digest_t{};
    std::memcpy(std::data(ih), std::data(d) + 116, 20);
    auto const data = d.substr(136);
    rec += "STATUS OK\n";
    auto dh = tr_message_stream_encryption::DH{ priv };
    auto const pub = dh.publicKey();
    put(rec, "PUB %s\n", hex(std::begin(pub), std::end(pub)).c_str());
    dh.setPeerPublicKey(peer);
    auto const& secret = dh.secret();
    put(rec, "SECRET %s\n", hex(std::begin(secret), std::end(secret)).c_str());
    for (int incoming = 0; incoming < 2; ++incoming)
    {
        auto f = tr_message_stream_encryption::Filter{};
        f.encrypt_init(incoming != 0, dh, ih);
        f.decrypt_init(incoming != 0, dh, ih);
        auto enc = std::string(std::size(data), '\0');
        auto dec = std::string(std::size(data), '\0');
        f.encrypt(std::data(data), std::size(data), std::data(enc));
        f.decrypt(std::data(data), std::size(data), std::data(dec));
        // a second pass continues the keystream
        auto enc2 = std::string(std::size(data), '\0');
        f.encrypt(std::data(data), std::size(data), std::data(enc2));
        put(rec, "ENC%d %s\nDEC%d %s\nENC%d2 %s\n", incoming, hexs(enc).c_str(), incoming, hexs(dec).c_str(), incoming, hexs(enc2).c_str());
    }
}

// ---

void do_announce(std::string const& d, std::string& rec)
{
    auto resp = tr_announce_response{};
    resp.info_hash = tr_sha1::digest("announce-test"sv);
    tr_announcerParseHttpAnnounceResponse(resp, d, "log"sv);
    rec += "STATUS OK\n";
    put(rec,
        "CONNECT %d TIMEOUT %d INTERVAL %lld MININT %lld SEEDERS %s LEECHERS %s DOWNLOADS %s\n",
        static_cast<int>(resp.did_connect),
        static_cast<int>(resp.did_timeout),
        static_cast<long long>(resp.interval),
        static_cast<long long>(resp.min_interval),
        opt(resp.seeders).c_str(),
        opt(resp.leechers).c_str(),
        opt(resp.downloads).c_str());
    put(rec, "ERR %s\nWARN %s\nTID %s\n", esc(resp.errmsg).c_str(), esc(resp.warning).c_str(), esc(resp.tracker_id).c_str());
    put(rec, "EXTIP %s\n", resp.external_ip ? addr_str(*resp.external_ip).c_str() : "-");
    rec += "V4\n";
    dump_pex_vec(rec, resp.pex);
    rec += "V6\n";
    dump_pex_vec(rec, resp.pex6);
}

void do_scrape(std::string const& d, std::string& rec)
{
    auto resp = tr_scrape_response{};
    resp.row_count = 3;
    resp.rows[0].info_hash = tr_sha1::digest("a"sv);
    resp.rows[1].info_hash = tr_sha1::digest("b"sv);
    resp.rows[2].info_hash = tr_sha1::digest("c"sv);
    tr_announcerParseHttpScrapeResponse(resp, d, "log"sv);
    rec += "STATUS OK\n";
    put(rec, "CONNECT %d TIMEOUT %d ROWS %zu MININT %lld ERR %s\n", static_cast<int>(resp.did_connect), static_cast<int>(resp.did_timeout), resp.row_count, static_cast<long long>(resp.min_request_interval), esc(resp.errmsg).c_str());
    for (size_t i = 0; i < 5; ++i)
    {
        auto const& r = resp.rows[i];
        put(rec, "ROW %zu seeders=%s leechers=%s downloads=%s downloaders=%s\n", i, opt(r.seeders).c_str(), opt(r.leechers).c_str(), opt(r.downloads).c_str(), opt(r.downloaders).c_str());
    }
}

} // namespace

#include "driver_peer_session.inc"

int main(int argc, char** argv)
{
    if (argc < 2)
    {
        std::fprintf(stderr, "usage: driver_peer <compact|bitfield|clientid|mse|announce|scrape|msgs|handshake> <file>...\n");
        return 2;
    }
    auto const mode = std::string{ argv[1] };
    // libtransmission logs to stdout; keep records on a private copy of fd 1 and send the rest to stderr
    FILE* const rec_out = fdopen(dup(1), "w");
    dup2(2, 1);
    auto const session_mode = mode == "msgs" || mode == "handshake";
    if (session_mode)
    {
        session_setup();
    }
    for (int i = 2; i < argc; ++i)
    {
        auto const path = std::string{ argv[i] };
        auto const slash = path.rfind('/');
        std::fprintf(rec_out, "== %s\n", (slash == std::string::npos ? path : path.substr(slash + 1)).c_str());
        std::fflush(rec_out);
        std::ifstream f{ path, std::ios::binary };
        std::string const data{ std::istreambuf_iterator<char>{ f }, std::istreambuf_iterator<char>{} };
        std::string rec;
        try
        {
            if (mode == "compact")
            {
                do_compact(data, rec);
            }
            else if (mode == "bitfield")
            {
                do_bitfield(data, rec);
            }
            else if (mode == "clientid")
            {
                do_clientid(data, rec);
            }
            else if (mode == "mse")
            {
                do_mse(data, rec);
            }
            else if (mode == "announce")
            {
                do_announce(data, rec);
            }
            else if (mode == "scrape")
            {
                do_scrape(data, rec);
            }
            else if (mode == "msgs")
            {
                do_msgs(data, rec);
            }
            else if (mode == "handshake")
            {
                do_handshake(data, rec);
            }
            else
            {
                rec = "STATUS BADMODE\n";
            }
        }
        catch (...)
        {
            rec = "STATUS PANIC\n";
        }
        std::fprintf(rec_out, "%sEND\n", rec.c_str());
        std::fflush(rec_out);
    }
    if (session_mode)
    {
        session_teardown();
    }
    return 0;
}
