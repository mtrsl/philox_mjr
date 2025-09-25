#include <Random123/philox.h>

#include <fstream>
#include <format>

int main(int argc, char **argv) {
    r123::Philox4x32 rng;

    r123::Philox4x32::key_type key = {{123, 420}};
    r123::Philox4x32::ctr_type ctr = {{0, 0, 0, 0}};

    // number of blocks of 4 u32s to draw
    const size_t n = std::atoi(argv[1]);

    std::ofstream file;
    file.open("stream_r123");

    for(size_t i = 0; i < n; i += 1) {
        // update ctr
        ctr[0] = i;

        // get 4 draws
        r123::Philox4x32::ctr_type result = rng(ctr, key);

        // output key, ctr and draws
        file << std::format("{} {}  {} {} {} {}  {} {} {} {}\n",
                            key[0], key[1],
                            ctr[0], ctr[1], ctr[2], ctr[3],
                            result[0], result[1], result[2], result[3]);
    }
}
