// Native subset of benchmarks/library/memory.cc. Time only the decode.
// Both decoders get fresh state and reuse the same preallocated output.
#include <chrono>
#include <cstdint>
#include <fstream>
#include <iostream>
#include <string>
#include <google/vcdecoder.h>
#include <xdelta3.h>

static std::string load(const char* path) {
    std::ifstream f(path, std::ios::binary | std::ios::ate);
    f.exceptions(std::ios::badbit | std::ios::failbit);
    std::string data(f.tellg(), '\0');
    f.seekg(0);
    f.read(data.data(), data.size());
    return data;
}

int main(int argc, char** argv) try {
    if (argc != 7) return 2;
    const std::string mode = argv[1];
    const bool xd = mode == "xdelta3";
    int count = std::stoi(argv[6]);
    if (count <= 0 || (!xd && mode != "open-vcdiff")) return 2;
    const auto source = load(argv[2]), patch = load(argv[3]), expected = load(argv[4]);
    std::string out;
    out.reserve(expected.size());
    using clock = std::chrono::steady_clock;
    for (int i = 0; i < count; ++i) {
        out.assign(expected.size(), i % 2 == 0 ? 165 : 90);
        if (!xd) out.clear();
        usize_t written = 0;
        bool ok;
        const auto start = clock::now();
        if (xd) {
            ok = !xd3_decode_memory(reinterpret_cast<const uint8_t*>(patch.data()), patch.size(),
                                    reinterpret_cast<const uint8_t*>(source.data()), source.size(),
                                    reinterpret_cast<uint8_t*>(out.data()), &written, out.size(), 0);
        } else {
            open_vcdiff::VCDiffStreamingDecoder decoder;
            if (!decoder.SetMaximumTargetFileSize(expected.size())) return 2;
            decoder.StartDecoding(source.data(), source.size());
            ok = decoder.DecodeChunk(patch.data(), patch.size(), &out) && decoder.FinishDecoding();
            written = out.size();
        }
        const auto elapsed = clock::now() - start;
        if (!ok) return 1;
        if (written != expected.size() || out != expected) return 4;
        std::cout << std::chrono::duration_cast<std::chrono::nanoseconds>(elapsed).count() << '\n';
    }
    std::ofstream f(argv[5], std::ios::binary);
    f.exceptions(std::ios::badbit | std::ios::failbit);
    f.write(out.data(), out.size());
    f.close();
    return 0;
} catch (const std::exception& e) {
    std::cerr << e.what() << '\n';
    return 3;
}
