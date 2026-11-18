// C++ half of the replaced-library differential test (Phase 4 U9a).
// Reads one case per line from a file and prints one record per case: "<line number>\t<record>".
// The Rust half (tools/difftest/src/bin/difftest-lib.rs) prints the same format. Keep the two in step.
// Usage: driver_lib <mode> <casefile>
// Modes: pct ratio values clients addr num range utf8 dh observable mime transports fpm dht
#include <unistd.h>

#include <algorithm>
#include <array>
#include <chrono>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <fstream>
#include <functional>
#include <iostream>
#include <iterator>
#include <map>
#include <memory>
#include <optional>
#include <sstream>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#include <dht/dht.h>

#include <event2/event.h>

#include "libtransmission/block-info.h"
#include "libtransmission/clients.h"
#include "libtransmission/file-piece-map.h"
#include "libtransmission/net.h"
#include "libtransmission/observable.h"
#include "libtransmission/peer-mse.h"
#include "libtransmission/session-thread.h"
#include "libtransmission/session.h"
#include "libtransmission/timer-ev.h"
#include "libtransmission/timer.h"
#include "libtransmission/torrent-files.h"
#include "libtransmission/tr-dht.h"
#include "libtransmission/utils.h"
#include "libtransmission/values.h"
#include "libtransmission/variant.h"
#include "harness_common.h"

using namespace std::literals;

namespace
{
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
    return s.empty() ? "-" : s;
}

std::string hexs(std::string_view sv)
{
    return hex(std::begin(sv), std::end(sv));
}


std::string dbits(double d)
{
    uint64_t u = 0;
    std::memcpy(&u, &d, sizeof(u));
    char buf[24];
    std::snprintf(buf, sizeof(buf), "%016llx", static_cast<unsigned long long>(u));
    return buf;
}

double bitsd(std::string const& h)
{
    auto const u = static_cast<uint64_t>(std::stoull(h, nullptr, 16));
    double d = 0;
    std::memcpy(&d, &u, sizeof(d));
    return d;
}

std::vector<std::string> split(std::string const& line)
{
    auto ret = std::vector<std::string>{};
    auto ss = std::istringstream{ line };
    for (std::string tok; ss >> tok;)
    {
        ret.push_back(tok);
    }
    return ret;
}

// ---

std::string do_pct(std::vector<std::string> const& a)
{
    auto const x = bitsd(a.at(0));
    return "t0=" + dbits(tr_truncd(x, 0)) + " t1=" + dbits(tr_truncd(x, 1)) + " t2=" + dbits(tr_truncd(x, 2)) +
        " t3=" + dbits(tr_truncd(x, 3)) + " t8=" + dbits(tr_truncd(x, 8)) + " pct=" + esc(tr_strpercent(x)) +
        " ratio=" + esc(tr_strratio(x, "None", "Inf"));
}

std::string do_ratio(std::vector<std::string> const& a)
{
    auto const num = std::stoull(a.at(0));
    auto const den = std::stoull(a.at(1));
    auto const r = tr_getRatio(num, den);
    return "r=" + dbits(r) + " s=" + esc(tr_strratio(r, "None", "Inf"));
}

template<typename V, typename U>
std::string value_record(V const& v, size_t buflen)
{
    auto buf = std::array<char, 128>{};
    auto const sv = v.to_string(std::data(buf), std::min(buflen, std::size(buf) - 1));
    auto ret = "bq=" + std::to_string(v.base_quantity()) + " str=" + esc(sv) + " full=" + esc(v.to_string()) + " cnt=";
    for (int i = 0; i < 5; ++i)
    {
        ret += dbits(v.count(static_cast<U>(i))) + (i < 4 ? "," : "");
    }
    return ret;
}

std::string do_values(std::vector<std::string> const& a)
{
    using namespace libtransmission::Values;
    // forms: u <u64> <unit> <buflen> | d <bits> <unit> <buflen> | n <i64> <unit> <buflen>
    auto const kind = a.at(0);
    auto const unit = static_cast<int>(std::stoi(a.at(2)));
    auto const buflen = static_cast<size_t>(std::stoul(a.at(3)));
    if (kind == "u")
    {
        auto const q = static_cast<uint64_t>(std::stoull(a.at(1)));
        return "mem{" + value_record<Memory, MemoryUnits>(Memory{ q, static_cast<MemoryUnits>(unit) }, buflen) + "} sto{" +
            value_record<Storage, StorageUnits>(Storage{ q, static_cast<StorageUnits>(unit) }, buflen) + "} spd{" +
            value_record<Speed, SpeedUnits>(Speed{ q, static_cast<SpeedUnits>(unit) }, buflen) + "}";
    }
    if (kind == "n")
    {
        auto const q = static_cast<int64_t>(std::stoll(a.at(1)));
        return "mem{" + value_record<Memory, MemoryUnits>(Memory{ q, static_cast<MemoryUnits>(unit) }, buflen) + "} sto{" +
            value_record<Storage, StorageUnits>(Storage{ q, static_cast<StorageUnits>(unit) }, buflen) + "} spd{" +
            value_record<Speed, SpeedUnits>(Speed{ q, static_cast<SpeedUnits>(unit) }, buflen) + "}";
    }
    auto const d = bitsd(a.at(1));
    return "mem{" + value_record<Memory, MemoryUnits>(Memory{ d, static_cast<MemoryUnits>(unit) }, buflen) + "} sto{" +
        value_record<Storage, StorageUnits>(Storage{ d, static_cast<StorageUnits>(unit) }, buflen) + "} spd{" +
        value_record<Speed, SpeedUnits>(Speed{ d, static_cast<SpeedUnits>(unit) }, buflen) + "}";
}

std::string do_clients(std::vector<std::string> const& a)
{
    auto const raw = unhex_or_die(a.at(0));
    auto id = tr_peer_id_t{};
    std::memcpy(std::data(id), std::data(raw), std::min(std::size(raw), std::size(id)));
    auto const buflen = static_cast<size_t>(std::stoul(a.at(1)));
    auto buf = std::array<char, 128>{};
    tr_clientForId(std::data(buf), std::min(buflen, std::size(buf) - 1), id);
    return "name=" + esc(std::data(buf));
}

std::string do_addr(std::vector<std::string> const& a)
{
    auto const kind = a.at(0);
    auto const raw = unhex_or_die(a.at(1));
    auto ret = std::string{};
    if (kind == "s")
    {
        auto const addr = tr_address::from_string(raw);
        ret += "addr=" + (addr ? esc(addr->display_name()) : "none");
        auto const sa = tr_socket_address::from_string(raw);
        ret += " sa=" + (sa ? esc(sa->display_name()) : "none");
    }
    else if (kind == "c4" && std::size(raw) >= 6U)
    {
        auto const* const p = reinterpret_cast<std::byte const*>(std::data(raw));
        auto const [sa, end] = tr_socket_address::from_compact_ipv4(p);
        ret += "sa=" + esc(sa.display_name()) + " used=" + std::to_string(end - p);
    }
    else if (kind == "c6" && std::size(raw) >= 18U)
    {
        auto const* const p = reinterpret_cast<std::byte const*>(std::data(raw));
        auto const [sa, end] = tr_socket_address::from_compact_ipv6(p);
        ret += "sa=" + esc(sa.display_name()) + " used=" + std::to_string(end - p);
    }
    else
    {
        ret = "skip";
    }
    return ret;
}

template<typename T>
std::string num_one(std::string_view name, std::string_view sv, int base)
{
    auto rem = std::string_view{};
    auto const v = tr_num_parse<T>(sv, &rem, base);
    auto ret = std::string{ name } + "=";
    if (!v)
    {
        return ret + "none";
    }
    if constexpr (std::is_same_v<T, char> || std::is_same_v<T, unsigned char>)
    {
        ret += std::to_string(static_cast<int>(*v));
    }
    else
    {
        ret += std::to_string(*v);
    }
    return ret + "@" + std::to_string(std::size(sv) - std::size(rem));
}

std::string do_num(std::vector<std::string> const& a)
{
    auto const base = std::stoi(a.at(0));
    auto const raw = unhex_or_die(a.at(1));
    auto const sv = std::string_view{ raw };
    auto ret = num_one<int>("i", sv, base) + " " + num_one<long>("l", sv, base) + " " + num_one<long long>("ll", sv, base) + " " +
        num_one<unsigned>("u", sv, base) + " " + num_one<unsigned long>("ul", sv, base) + " " +
        num_one<unsigned long long>("ull", sv, base) + " " + num_one<unsigned short>("us", sv, base) + " " +
        num_one<unsigned char>("uc", sv, base) + " " + num_one<char>("c", sv, base);
    auto rem = std::string_view{};
    auto const d = tr_num_parse<double>(sv, &rem);
    ret += " f=" + (d ? dbits(*d) + "@" + std::to_string(std::size(sv) - std::size(rem)) : "none");
    auto const d2 = tr_num_parse<double>(sv);
    ret += " f2=" + (d2 ? dbits(*d2) : "none");
    return ret;
}

std::string do_range(std::vector<std::string> const& a)
{
    auto const raw = unhex_or_die(a.at(0));
    auto const v = tr_num_parse_range(raw);
    auto ret = "n=" + std::to_string(std::size(v)) + " [";
    for (auto const i : v)
    {
        ret += std::to_string(i) + ",";
    }
    return ret + "]";
}

std::string do_utf8(std::vector<std::string> const& a)
{
    auto const raw = unhex_or_die(a.at(0));
    auto ret = "conv=" + hexs(tr_strv_convert_utf8(raw)) + " rep=" + hexs(tr_strv_replace_invalid(raw));
    for (uint32_t const cp : { 0x41U, 0x7FFU, 0xFFFDU, 0x10FFFFU, 0xD800U, 0x110000U })
    {
        ret += " r" + std::to_string(cp) + "=" + hexs(tr_strv_replace_invalid(raw, cp));
    }
    return ret;
}

std::string do_dh(std::vector<std::string> const& a)
{
    auto const priv = unhex_or_die(a.at(0));
    auto const peer = unhex_or_die(a.at(1));
    auto pk = tr_message_stream_encryption::DH::private_key_bigend_t{};
    std::memcpy(std::data(pk), std::data(priv), std::min(std::size(priv), std::size(pk)));
    auto peer_key = tr_message_stream_encryption::DH::key_bigend_t{};
    std::memcpy(std::data(peer_key), std::data(peer), std::min(std::size(peer), std::size(peer_key)));
    auto dh = tr_message_stream_encryption::DH{ pk };
    auto const pub = dh.publicKey();
    dh.setPeerPublicKey(peer_key);
    return "pub=" + hex(std::begin(pub), std::end(pub)) + " secret=" + hex(std::begin(dh.secret()), std::end(dh.secret()));
}

std::string do_observable(std::vector<std::string> const& a)
{
    // ops: o = add an observer, rN = drop observer N, e = emit (value = running counter)
    auto obs = libtransmission::SimpleObservable<int, std::string>{};
    auto tags = std::vector<std::optional<libtransmission::ObserverTag>>{};
    auto log = std::string{};
    int counter = 0;
    for (auto const& op : a)
    {
        if (op == "o")
        {
            auto const idx = std::size(tags);
            tags.emplace_back(obs.observe([idx, &log](int v, std::string s) { log += std::to_string(idx) + ":" + std::to_string(v) + s + ","; }));
        }
        else if (op == "e")
        {
            log += "|";
            obs.emit(++counter, "x");
        }
        else if (op[0] == 'r')
        {
            auto const idx = static_cast<size_t>(std::stoul(op.substr(1)));
            if (idx < std::size(tags))
            {
                tags[idx].reset();
            }
        }
    }
    tags.clear();
    return log;
}

std::string do_mime(std::vector<std::string> const& a)
{
    auto files = tr_torrent_files{};
    for (auto const& tok : a)
    {
        auto const colon = tok.find(':');
        files.add(unhex_or_die(tok.substr(colon + 1)), std::stoull(tok.substr(0, colon)));
    }
    return "mime=" + esc(files.primary_mime_type());
}

std::string do_transports(std::vector<std::string> const& a)
{
    tr_lib_init(); // registers the built-in converters; without it every save is `[]`
    auto const raw = unhex_or_die(a.at(0));
    auto parsed = tr_variant_serde::json().parse(raw);
    if (!parsed)
    {
        return "parse-error";
    }
    auto map = tr_variant::Map{ 1U };
    map.try_emplace(TR_KEY_preferred_transports, std::move(*parsed));
    auto settings = tr_session::Settings{};
    settings.load(tr_variant{ std::move(map) });
    auto ret = std::string{ "loaded=" };
    for (auto const t : settings.preferred_transports)
    {
        ret += std::to_string(static_cast<int>(t)) + ",";
    }
    auto const saved = settings.save();
    auto const it = saved.find(TR_KEY_preferred_transports);
    ret += " saved=" + (it != std::end(saved) ? esc(tr_variant_serde::json().compact().to_string(it->second)) : "absent");
    return ret;
}

std::string do_fpm(std::vector<std::string> const& a)
{
    // <piece_size> <file size>...
    auto const piece_size = static_cast<uint32_t>(std::stoul(a.at(0)));
    auto sizes = std::vector<uint64_t>{};
    auto total = uint64_t{};
    for (size_t i = 1; i < std::size(a); ++i)
    {
        sizes.push_back(std::stoull(a[i]));
        total += sizes.back();
    }
    if (total == 0U)
    {
        return "skip";
    }
    auto const bi = tr_block_info{ total, piece_size };
    auto const fpm = tr_file_piece_map{ bi, std::data(sizes), std::size(sizes) };
    auto ret = "pieces=" + std::to_string(bi.piece_count()) + " files:";
    for (size_t i = 0; i < std::size(sizes); ++i)
    {
        auto const ps = fpm.piece_span_for_file(i);
        auto const bs = fpm.byte_span_for_file(i);
        ret += " " + std::to_string(ps.begin) + "-" + std::to_string(ps.end) + "/" + std::to_string(bs.begin) + "-" + std::to_string(bs.end);
    }
    ret += " edge:";
    for (tr_piece_index_t p = 0; p < bi.piece_count(); ++p)
    {
        auto const fs = fpm.file_span_for_piece(p);
        ret += std::string{ fpm.is_edge_piece(p) ? "E" : "." } + std::to_string(fs.begin) + "-" + std::to_string(fs.end) + ",";
    }
    ret += " off:";
    for (auto const off : { uint64_t{ 0 }, std::min(uint64_t{ 1 }, total - 1U), total / 2, total - 1 }) // offsets in range only
    {
        auto const fo = fpm.file_offset(off);
        ret += std::to_string(fo.index) + "+" + std::to_string(fo.offset) + ",";
    }
    return ret;
}

// --- dht: tr_dht.020, bootstrap file parsing seen through ping_node()

class MockDht final : public tr_dht::API
{
public:
    int get_nodes(struct sockaddr_in*, int*, struct sockaddr_in6*, int*) override
    {
        return 0;
    }
    int nodes(int, int* good, int* dubious, int* cached, int* incoming) override
    {
        if (good != nullptr)
        {
            *good = 0;
        }
        if (dubious != nullptr)
        {
            *dubious = 0;
        }
        if (cached != nullptr)
        {
            *cached = 0;
        }
        if (incoming != nullptr)
        {
            *incoming = 0;
        }
        return 0;
    }
    int periodic(void const*, size_t, sockaddr const*, int, time_t*, dht_callback_t, void*) override
    {
        return 0;
    }
    int ping_node(struct sockaddr const* sa, int) override
    {
        if (auto const a = tr_socket_address::from_sockaddr(sa); a)
        {
            pinged_.push_back(a->display_name());
        }
        return 0;
    }
    int search(unsigned char const*, int, int, dht_callback_t, void*) override
    {
        return 0;
    }
    int init(int, int, unsigned char const*, unsigned char const*) override
    {
        return 0;
    }
    int uninit() override
    {
        return 0;
    }
    std::vector<std::string> pinged_;
};

class MockTimer final : public libtransmission::Timer
{
public:
    explicit MockTimer(std::unique_ptr<Timer> real)
        : real_{ std::move(real) }
    {
    }
    void stop() override
    {
        real_->stop();
    }
    void set_callback(std::function<void()> cb) override
    {
        real_->set_callback(std::move(cb));
    }
    void set_repeating(bool r = true) override
    {
        real_->set_repeating(r);
    }
    void set_interval(std::chrono::milliseconds) override
    {
        real_->set_interval(5ms);
    }
    void start() override
    {
        real_->start();
    }
    [[nodiscard]] std::chrono::milliseconds interval() const noexcept override
    {
        return real_->interval();
    }
    [[nodiscard]] bool is_repeating() const noexcept override
    {
        return real_->is_repeating();
    }

private:
    std::unique_ptr<Timer> const real_;
};

class MockTimerMaker final : public libtransmission::TimerMaker
{
public:
    explicit MockTimerMaker(struct event_base* evb)
        : real_{ evb }
    {
    }
    [[nodiscard]] std::unique_ptr<libtransmission::Timer> create() override
    {
        return std::make_unique<MockTimer>(real_.create());
    }
    libtransmission::EvTimerMaker real_;
};

class MockMediator final : public tr_dht::Mediator
{
public:
    explicit MockMediator(struct event_base* evb)
        : timers_{ evb }
    {
    }
    [[nodiscard]] std::vector<tr_torrent_id_t> torrents_allowing_dht() const override
    {
        return {};
    }
    [[nodiscard]] tr_sha1_digest_t torrent_info_hash(tr_torrent_id_t) const override
    {
        return {};
    }
    [[nodiscard]] std::string_view config_dir() const override
    {
        return config_dir_;
    }
    [[nodiscard]] bool may_write_config_dir() const override
    {
        return false;
    }
    [[nodiscard]] libtransmission::TimerMaker& timer_maker() override
    {
        return timers_;
    }
    [[nodiscard]] tr_dht::API& api() override
    {
        return dht_;
    }
    void add_pex(tr_sha1_digest_t const&, tr_pex const*, size_t) override
    {
    }
    std::string config_dir_;
    MockDht dht_;
    MockTimerMaker timers_;
};

std::string do_dht(std::vector<std::string> const& a, int lineno)
{
    auto const content = unhex_or_die(a.at(0));
    auto const dir = "/tmp/u9a-dht-cpp-" + std::to_string(getpid()) + "-" + std::to_string(lineno);
    (void)!std::system(("rm -rf " + dir + " && mkdir -p " + dir).c_str());
    {
        auto ofs = std::ofstream{ dir + "/dht.bootstrap", std::ios::binary };
        ofs << content;
    }
    auto* const evb = event_base_new();
    auto mediator = MockMediator{ evb };
    mediator.config_dir_ = dir;
    auto const n_lines = static_cast<int>(std::count(std::begin(content), std::end(content), '\n')) + 2;
    {
        auto dht = tr_dht::create(mediator, tr_port::from_host(909), 404, 418);
        // the first bootstrap timer fires after 5 ms and then every 5 ms (MockTimer); run long enough for every queued node
        auto const deadline = std::chrono::steady_clock::now() + std::chrono::milliseconds(60 + n_lines * 12);
        while (std::chrono::steady_clock::now() < deadline)
        {
            auto tv = timeval{ 0, 5000 };
            event_base_loopexit(evb, &tv);
            event_base_dispatch(evb);
        }
    }
    event_base_free(evb);
    (void)!std::system(("rm -rf " + dir).c_str());
    auto ret = std::string{ "n=" } + std::to_string(std::size(mediator.dht_.pinged_)) + " [";
    for (auto const& s : mediator.dht_.pinged_)
    {
        ret += s + ",";
    }
    return ret + "]";
}
} // namespace

int main(int argc, char** argv)
{
    if (argc < 3)
    {
        std::cerr << "usage: driver_lib <mode> <casefile>\n";
        return 2;
    }
    auto const mode = std::string{ argv[1] };
    // libtransmission logs to stdout; keep records on a private copy of fd 1 and send the rest to stderr
    FILE* const rec_out = record_stream_or_die();
    g_harness_rec = rec_out;
    if (mode == "dht")
    {
        tr_session_thread::tr_evthread_init();
    }
    errno = 0;
    auto f = std::ifstream{ argv[2] };
    if (!f)
    {
        auto const err = errno;
        harness_die(std::string{ "cannot read " } + argv[2] + harness_errno_text(err));
    }
    auto line = std::string{};
    for (int n = 1; std::getline(f, line); ++n)
    {
        std::string rec;
        auto const a = split(line);
        try
        {
            if (mode == "pct")
            {
                rec = do_pct(a);
            }
            else if (mode == "ratio")
            {
                rec = do_ratio(a);
            }
            else if (mode == "values")
            {
                rec = do_values(a);
            }
            else if (mode == "clients")
            {
                rec = do_clients(a);
            }
            else if (mode == "addr")
            {
                rec = do_addr(a);
            }
            else if (mode == "num")
            {
                rec = do_num(a);
            }
            else if (mode == "range")
            {
                rec = do_range(a);
            }
            else if (mode == "utf8")
            {
                rec = do_utf8(a);
            }
            else if (mode == "dh")
            {
                rec = do_dh(a);
            }
            else if (mode == "observable")
            {
                rec = do_observable(a);
            }
            else if (mode == "mime")
            {
                rec = do_mime(a);
            }
            else if (mode == "transports")
            {
                rec = do_transports(a);
            }
            else if (mode == "fpm")
            {
                rec = do_fpm(a);
            }
            else if (mode == "dht")
            {
                rec = do_dht(a, n);
            }
            else
            {
                rec = "BADMODE";
            }
        }
        catch (...)
        {
            rec = "EXCEPTION";
        }
        std::fprintf(rec_out, "%d\t%s\n", n, rec.c_str());
        std::fflush(rec_out);
    }
    return 0;
}
