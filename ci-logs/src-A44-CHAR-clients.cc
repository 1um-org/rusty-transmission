// A44 CHAR: runs upstream tr_clientForId on high-byte peer ids. Build with -fsigned-char / -funsigned-char.
#include <array>
#include <cstdio>
#include <cstring>
#include <string>
#include "libtransmission/clients.h"
static std::array<std::byte, 20> mk(char const* pre, size_t n) {
    std::array<std::byte, 20> id; for (auto& b : id) b = std::byte{'x'};
    std::memcpy(id.data(), pre, n); return id; }
int main() {
    struct C { char const* label; char const* p; size_t n; };
    C cs[] = {
      {"blz FE 81", "BLZ\xFE\x81", 5}, {"blz 80 80", "BLZ\x80\x80", 5}, {"blz 7F 7F", "BLZ\x7F\x7F", 5}, {"blz FF FF", "BLZ\xFF\xFF", 5},
      {"tr 80 10Z", "-TR\x80" "10Z-", 8}, {"tr FF 10Z", "-TR\xFF" "10Z-", 8}, {"tr 7F 10Z", "-TR\x7F" "10Z-", 8}, {"tr 34 10Z", "-TR\x34" "10Z-", 8},
      {"tr 33 10Z", "-TR3" "010Z-", 8},
      {"bs 00 90 B S", "\0\x90" "BS", 4}, {"bs 00 FF B S", "\0\xFF" "BS", 4}, {"bs 00 05", "\0\x05" "BS", 4}, {"bs 00 00", "\0\0" "BS", 4},
      {"mainline M\x80", "M\x80" "-1-2-", 6}, {"az -AZ\x80", "-AZ\x80\x81\x82\x83-", 8}, {"-UT\x80", "-UT\x80" "10Z-", 8},
    };
    for (auto& c : cs) {
        auto id = mk(c.p, c.n);
        // memcpy of embedded NULs ok since we pass n
        std::array<char, 128> buf{};
        tr_clientForId(buf.data(), buf.size() - 1, *reinterpret_cast<tr_peer_id_t const*>(id.data()));
        std::printf("%s|", c.label);
        for (char* q = buf.data(); *q; ++q) { unsigned char u = *q; if (u < 0x20 || u >= 0x7f) std::printf("\\x%02x", u); else std::putchar(u); }
        std::printf("\n");
    }
}
