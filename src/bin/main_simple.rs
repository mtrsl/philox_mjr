use philox_mjr::*;

use std::fs::File;
use std::io::{Write, BufWriter};

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let n: usize = args[1].parse().unwrap();

    let key = u32x2_from_u64(123);
    let mut rng = philox4x32_10::BufRng::new(u32x4_from_u128(0), key);

    let f = File::create("stream_simple").unwrap();
    let mut f = BufWriter::new(f);

    for _ in 0..n {
        let draw = rng.next_u32();
        writeln!(&mut f, "{}", draw).unwrap();
    }
}
