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
    // every (format, arg set) line of b67_sh_fmt_runtime_specs whose text differs between base d5807140 and the fixed shim
    C const specs[] = {
        { "{a:.3}", 0 }, { "{a:.3}", 2 }, { "{a:10.2}", 0 }, { "{a:10.2}", 2 },
        { "{a:x>3.1}", 0 }, { "{a:x>3.1}", 2 }, { "{a:.0}", 0 }, { "{a:.0}", 2 },
        { "{a:08.3}", 0 }, { "{a:08.3}", 2 }, { "{a:>.2}", 0 }, { "{a:>.2}", 2 },
        { "{a:x}", 0 }, { "{a:10x}", 0 }, { "{s:.2}", 2 }, { "{n:06}", 0 },
        { "{n:.1}", 0 }, { "{n:.1}", 1 }, { "{n:.1}", 2 }, { "{", 0 },
        { "{", 1 }, { "{", 2 }, { "{a", 0 }, { "{a", 1 },
        { "{a", 2 }, { "{zz}", 0 }, { "{zz}", 1 }, { "{zz}", 2 },
        { "{9}", 0 }, { "{9}", 1 }, { "{9}", 2 }, { "{a:99999999999999999999}", 0 },
        { "{a:99999999999999999999}", 1 }, { "{a:99999999999999999999}", 2 }, { "{a:.99999999999999999999}", 0 }, { "{a:.99999999999999999999}", 1 },
        { "{a:.99999999999999999999}", 2 }, { "{ a }", 0 }, { "{ a }", 1 }, { "{ a }", 2 },
        { "{a:>8.3x}", 0 }, { "{a:>8.3x}", 2 },
    };
    for (auto const& c : specs)
    {
        line("\"" + std::string{ c.f } + "\" " + std::to_string(c.set), [&] { return run(c.f, c.set); });
    }
}
