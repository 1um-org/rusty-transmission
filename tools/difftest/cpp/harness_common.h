// Shared harness checks for the C++ reference drivers (driver.cc, driver_lib.cc, driver_peer.cc).
// A harness error must never look like a clean record stream: input errors exit 2 with a message,
// and a timeout or failed syscall in the session harness emits `STATUS HARNESS` and aborts.
#pragma once

#include <cerrno>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <iterator>
#include <string>
#include <string_view>

// Record stream of the running driver; set by main() so a harness abort still lands there.
inline FILE* g_harness_rec = nullptr;

[[noreturn]] inline void harness_die(std::string const& msg)
{
    std::fprintf(stderr, "driver: %s\n", msg.c_str());
    std::exit(2);
}

[[noreturn]] inline void harness_abort(std::string const& what)
{
    auto const line = "STATUS HARNESS " + what + "\n";
    if (g_harness_rec != nullptr)
    {
        std::fputs(line.c_str(), g_harness_rec);
        std::fflush(g_harness_rec);
    }
    std::fputs(line.c_str(), stderr);
    std::abort();
}

// ": <strerror>" suffix for a failed syscall; `err` is errno saved right after the failing call.
inline std::string harness_errno_text(int err)
{
    return std::string{ ": " } + std::strerror(err);
}

// Same as harness_abort, with the errno text appended after the existing message (consumers match the prefix).
[[noreturn]] inline void harness_abort_errno(std::string const& what, int err)
{
    harness_abort(what + harness_errno_text(err));
}

inline std::string read_file_or_die(std::string const& path)
{
    errno = 0;
    auto f = std::ifstream{ path, std::ios::binary };
    if (!f)
    {
        auto const err = errno;
        harness_die("cannot read " + path + harness_errno_text(err));
    }
    return std::string{ std::istreambuf_iterator<char>{ f }, std::istreambuf_iterator<char>{} };
}

// Hex field: "-" is empty; otherwise an even number of hex digits. Anything else exits 2.
inline std::string unhex_or_die(std::string_view h)
{
    auto out = std::string{};
    if (h == "-")
    {
        return out;
    }
    if (std::size(h) % 2 != 0)
    {
        harness_die("odd-length hex field: " + std::string{ h });
    }
    auto const val = [&h](char c)
    {
        if (c >= '0' && c <= '9')
        {
            return c - '0';
        }
        if (c >= 'a' && c <= 'f')
        {
            return c - 'a' + 10;
        }
        if (c >= 'A' && c <= 'F')
        {
            return c - 'A' + 10;
        }
        harness_die("non-hex character in field: " + std::string{ h });
    };
    for (size_t i = 0; i + 1 < std::size(h); i += 2)
    {
        out += static_cast<char>((val(h[i]) << 4) | val(h[i + 1]));
    }
    return out;
}

// Record stream: a private copy of fd 1; fd 1 itself is then sent to stderr.
inline FILE* record_stream_or_die()
{
    auto const fd = dup(1);
    if (fd < 0 || dup2(2, 1) < 0)
    {
        harness_die("cannot duplicate stdout for the record stream");
    }
    auto* const rec = fdopen(fd, "w");
    if (rec == nullptr)
    {
        harness_die("fdopen failed for the record stream");
    }
    return rec;
}
