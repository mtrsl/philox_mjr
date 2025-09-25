#!/bin/bash

# build
g++ -O3 -std=c++20 test_r123.cpp -I/Users/marussel/Downloads/random123-main/include/ -o test_r123
cargo build --release --bin main

# run
time ./target/release/main 1 1 1 $((4 * $1))
time ./test_r123 $1

# compare
diff -q stream stream_r123
