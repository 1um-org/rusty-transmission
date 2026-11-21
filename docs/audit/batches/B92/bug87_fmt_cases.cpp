// BUG-87 evidence: prints, with upstream's bundled {fmt}, the input cases of the shim golden tests
// b67_sh_fmt_runtime_specs and b67_sh_fmt_strftime whose output changed with BUG-87.
// Line format equals the golden test texts: `"<format>" <arg set or time_t> <result>`, where result is the hex of the
// output bytes, or `PANIC fmt_runtime: <what()>` when {fmt} throws (the shim panics with the same message).
// Build: g++ -std=c++17 -DFMT_HEADER_ONLY -I upstream/third-party/fmt/include docs/audit/batches/B92/bug87_fmt_cases.cpp
#include <chrono>
#include <cstdint>
#include <cstdio>
#include <exception>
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

int main()
{
    struct C
    {
        char const* f;
        int set;
    };
    // every (format, arg set) line of b67_sh_fmt_runtime_specs whose text changed
    C const specs[] = {
        { "{a:x}", 0 },     { "{a:10x}", 0 }, { "{a:>8.3x}", 0 }, { "{n:06}", 0 },   { "{n:.1}", 0 }, { "{n:.1}", 2 },
        { "{", 0 },         { "{", 1 },       { "{", 2 },         { "{a", 0 },       { "{a", 1 },     { "{a", 2 },
        { "{9}", 0 },       { "{9}", 1 },     { "{9}", 2 },       { "{ a }", 0 },    { "{ a }", 1 },  { "{ a }", 2 },
    };
    for (auto const& c : specs)
    {
        line("\"" + std::string{ c.f } + "\" " + std::to_string(c.set), [&] { return run(c.f, c.set); });
    }

    // b67_sh_fmt_strftime: the gmtime column of the spec with %Z, as std::chrono sys_time seconds (chrono-test.cc:325)
    int64_t const ts[] = { 0, 1, -1, 86399, 1000000000, 1700000000, 4102444800, 253402300799, -62135596800, 67768036191676799 };
    for (auto t : ts)
    {
        line("\"%a %b %e %j %U %w %y %Z %%\" " + std::to_string(t),
             [&]
             {
                 std::chrono::time_point<std::chrono::system_clock, std::chrono::seconds> const tp{ std::chrono::seconds{ t } };
                 return fmt::format("{:%a %b %e %j %U %w %y %Z %%}", tp);
             });
    }
}
