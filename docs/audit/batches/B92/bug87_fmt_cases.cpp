// BUG-87 evidence: prints, with upstream's bundled {fmt}, every case of docs/audit/batches/B92/bug87_fmt_cases.txt: the
// formats of the shim golden test b67_sh_fmt_runtime_specs (all three arg sets) and the field-id / spec cases found by
// the BUG-87 review rounds; then the chrono `%Ez`/`%Oz`/`%z`/`%Z` cases of fmt::gmtime (the `std::tm` path of
// fmt_strftime_gmt). The strftime cases of b67_sh_fmt_strftime are not printed: their output did not change.
// Line format: `"<format>" <arg set or time_t> <result>`, where result is the hex of the output bytes, or
// `PANIC fmt_runtime: <what()>` when {fmt} throws (the shim panics with the same message).
// Build: g++ -std=c++17 -DFMT_HEADER_ONLY -I upstream/third-party/fmt/include docs/audit/batches/B92/bug87_fmt_cases.cpp
// Run:   ./a.out docs/audit/batches/B92/bug87_fmt_cases.txt
#include <chrono>
#include <cstdint>
#include <cstdio>
#include <exception>
#include <fstream>
#include <iostream>
#include <string>

#include <fmt/chrono.h>
#include <fmt/format.h>

static std::string hex(std::string const& s)
{
    std::string r;
    char b[3];
    for (unsigned char c : s)
    {
        std::snprintf(b, sizeof b, "%02x", c);
        r += b;
    }
    return r;
}

template<typename F>
static void line(std::string const& label, F&& f)
{
    std::string res;
    try
    {
        res = hex(f());
    }
    catch (std::exception const& e)
    {
        res = std::string{ "PANIC fmt_runtime: " } + e.what();
    }
    std::printf("%s %s\n", label.c_str(), res.c_str());
}

// arg sets of b67_sh_fmt_runtime_specs: 0 = a:12345i64 s:"héllo" n:-3.5f64; 1 = a:"text" s:"x" n:7u8;
// 2 = a:'c' s:true n:0.1f32
static std::string run(char const* f, int set)
{
    using fmt::arg;
    auto const rt = fmt::runtime(f);
    switch (set)
    {
    case 0:
        return fmt::format(rt, arg("a", int64_t{ 12345 }), arg("s", "h\xc3\xa9llo"), arg("n", -3.5));
    case 1:
        return fmt::format(rt, arg("a", "text"), arg("s", std::string{ "x" }), arg("n", uint8_t{ 7 }));
    default:
        return fmt::format(rt, arg("a", 'c'), arg("s", true), arg("n", 0.1F));
    }
}

int main(int argc, char** argv)
{
    if (argc < 2)
    {
        std::fprintf(stderr, "usage: %s cases.txt\n", argv[0]);
        return 2;
    }
    std::ifstream in{ argv[1] };
    std::string l;
    while (std::getline(in, l))
    {
        auto const tab = l.find('\t');
        auto const set = std::stoi(l.substr(0, tab));
        auto const f = l.substr(tab + 1);
        line("\"" + f + "\" " + std::to_string(set), [&] { return run(f.c_str(), set); });
    }
    char const* const tfmts[] = { "%Ez", "%Oz", "%%Ez", "%%Oz", "%Ez%Oz", "%FT%T%Ez", "%z", "%Z" };
    for (auto const* tf : tfmts)
    {
        for (std::time_t const t : { std::time_t{ 0 }, std::time_t{ 290088000 }, std::time_t{ 1700000000 } })
        {
            line("\"" + std::string{ tf } + "\" " + std::to_string(t), [&] { return fmt::format(fmt::runtime(std::string{ "{:" } + tf + "}"), fmt::gmtime(t)); });
        }
    }
}
