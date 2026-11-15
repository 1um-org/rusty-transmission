// C++ half of the parser differential test (U1). Prints one canonical record per input;
// the Rust half (tools/difftest/src/main.rs) prints the same format. Keep the two in step.
// Usage: driver <benc|json|metainfo|magnet> <file>...
#include <unistd.h>

#include <algorithm>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <fstream>
#include <iostream>
#include <iterator>
#include <sstream>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#include "libtransmission/error.h"
#include "libtransmission/magnet-metainfo.h"
#include "libtransmission/quark.h"
#include "libtransmission/torrent-metainfo.h"
#include "libtransmission/variant.h"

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
    return s;
}

std::string hex(std::string_view b)
{
    return hex(std::begin(b), std::end(b));
}

void dump(tr_variant const& v, std::string& out)
{
    char buf[64];
    switch (v.index())
    {
    case 0:
        out += "none";
        break;
    case 1:
        out += "null";
        break;
    case 2:
        out += *v.get_if<bool>() ? "b1" : "b0";
        break;
    case 3:
        out += "i" + std::to_string(*v.get_if<int64_t>());
        break;
    case 4:
    {
        double const d = *v.get_if<double>();
        uint64_t bits = 0;
        std::memcpy(&bits, &d, sizeof(bits));
        std::snprintf(buf, sizeof(buf), "d%016llx", static_cast<unsigned long long>(bits));
        out += buf;
        break;
    }
    case 5:
    case 6:
    {
        auto const s = *v.value_if<std::string_view>();
        out += "s" + std::to_string(s.size()) + ":" + hex(s);
        break;
    }
    case 7:
    {
        out += '[';
        bool first = true;
        for (auto const& c : *v.get_if<tr_variant::Vector>())
        {
            if (!first)
            {
                out += ',';
            }
            first = false;
            dump(c, out);
        }
        out += ']';
        break;
    }
    default:
    {
        auto const* const m = v.get_if<tr_variant::Map>();
        std::vector<std::pair<std::string_view, tr_variant const*>> e;
        for (auto const& [k, c] : *m)
        {
            e.emplace_back(tr_quark_get_string_view(k), &c);
        }
        std::sort(std::begin(e), std::end(e), [](auto const& a, auto const& b) { return a.first < b.first; });
        out += '{';
        bool first = true;
        for (auto const& [k, c] : e)
        {
            if (!first)
            {
                out += ',';
            }
            first = false;
            out += hex(k) + "=";
            dump(*c, out);
        }
        out += '}';
        break;
    }
    }
}

void do_variant(bool json, std::string const& data, std::string& o)
{
    auto const mk = [json]() { return json ? tr_variant_serde::json() : tr_variant_serde::benc(); };
    auto serde = mk();
    auto v = serde.parse(data);
    o += "END_OFFSET " + std::to_string(serde.end() == nullptr ? -1 : static_cast<long long>(serde.end() - data.data())) + "\n";
    if (!v)
    {
        o += "STATUS ERR\nERRCODE " + std::to_string(serde.error_.code()) + "\nERRMSG " + esc(serde.error_.message()) + "\n";
        return;
    }
    std::string d;
    dump(*v, d);
    o += "STATUS OK\nDUMP " + d + "\n";
    o += "BENC " + esc(tr_variant_serde::benc().to_string(*v)) + "\n";
    o += "JSON " + esc(tr_variant_serde::json().to_string(*v)) + "\n";
    o += "JSONC " + esc(tr_variant_serde::json().compact().to_string(*v)) + "\n";
    auto ip = mk();
    std::string d2;
    if (auto v2 = ip.inplace().parse(data); v2)
    {
        dump(*v2, d2);
    }
    else
    {
        d2 = "ERR";
    }
    o += std::string{ "INPLACE " } + (d == d2 ? "same" : "DIFF") + "\n";
}

void magnet_common(tr_magnet_metainfo const& m, std::string& o)
{
    auto const& h = m.info_hash();
    o += "NAME " + esc(m.name()) + "\n";
    o += "HASH1 " + hex(std::begin(h), std::end(h)) + "\n";
    o += "HASH1STR " + esc(m.info_hash_string().sv()) + "\n";
    o += "HASH2STR " + esc(m.info_hash2_string().sv()) + "\n";
    for (auto const& t : m.announce_list())
    {
        o += "TRACKER " + std::to_string(t.tier) + " " + esc(t.announce.sv()) + " " + esc(t.scrape.sv()) + "\n";
    }
    for (size_t i = 0; i < m.webseed_count(); ++i)
    {
        o += "WEBSEED " + esc(m.webseed(i)) + "\n";
    }
    o += "MAGNET " + esc(m.magnet()) + "\n";
}

void do_magnet(std::string const& data, std::string& o)
{
    auto m = tr_magnet_metainfo{};
    auto err = tr_error{};
    if (m.parseMagnet(data, &err))
    {
        o += "STATUS OK\n";
        magnet_common(m, o);
    }
    else
    {
        o += "STATUS ERR\nERRCODE " + std::to_string(err.code()) + "\nERRMSG " + esc(err.message()) + "\n";
    }
}

void do_metainfo(std::string const& data, std::string& o)
{
    auto tm = tr_torrent_metainfo{};
    auto err = tr_error{};
    if (!tm.parse_benc(data, &err))
    {
        o += "STATUS ERR\nERRCODE " + std::to_string(err.code()) + "\nERRMSG " + esc(err.message()) + "\n";
        return;
    }
    o += "STATUS OK\n";
    magnet_common(tm, o);
    o += "V1 " + std::to_string(tm.has_v1_metadata() ? 1 : 0) + " V2 " + std::to_string(tm.has_v2_metadata() ? 1 : 0) + "\n";
    o += "INFODICT " + std::to_string(tm.info_dict_offset()) + " " + std::to_string(tm.info_dict_size()) + "\n";
    o += "PIECES size=" + std::to_string(tm.piece_size()) + " count=" + std::to_string(tm.piece_count()) +
        " total=" + std::to_string(tm.total_size()) + " blocks=" + std::to_string(tm.block_count()) + "\n";
    uint64_t h = 0xcbf29ce484222325ULL;
    size_t n = 0;
    if (tm.has_v1_metadata())
    {
        n = tm.piece_count();
        for (size_t i = 0; i < n; ++i)
        {
            for (auto const b : tm.piece_hash(i))
            {
                h ^= static_cast<uint64_t>(static_cast<unsigned char>(b));
                h *= 0x100000001b3ULL;
            }
        }
    }
    char buf[32];
    std::snprintf(buf, sizeof(buf), "%016llx", static_cast<unsigned long long>(h));
    o += "PIECEHASHES " + std::to_string(n) + " " + buf + "\n";
    o += "FILES " + std::to_string(tm.file_count()) + "\n";
    for (size_t i = 0; i < tm.file_count(); ++i)
    {
        o += "FILE " + std::to_string(tm.file_size(i)) + " " + esc(tm.file_subpath(i)) + "\n";
    }
    o += "COMMENT " + esc(tm.comment()) + "\n";
    o += "CREATOR " + esc(tm.creator()) + "\n";
    o += "SOURCE " + esc(tm.source()) + "\n";
    o += "DATE " + std::to_string(tm.date_created()) + "\n";
    o += "PRIVATE " + std::to_string(tm.is_private() ? 1 : 0) + "\n";
}
} // namespace

int main(int argc, char** argv)
{
    if (argc < 2)
    {
        std::cerr << "usage: driver <benc|json|metainfo|magnet> <file>...\n";
        return 2;
    }
    auto const mode = std::string{ argv[1] };
    // libtransmission logs to stdout; keep records on a private copy of fd 1 and send the rest to stderr
    FILE* const rec_out = fdopen(dup(1), "w");
    dup2(2, 1);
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
            if (mode == "benc")
            {
                do_variant(false, data, rec);
            }
            else if (mode == "json")
            {
                do_variant(true, data, rec);
            }
            else if (mode == "metainfo")
            {
                do_metainfo(data, rec);
            }
            else if (mode == "magnet")
            {
                do_magnet(data, rec);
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
    return 0;
}
