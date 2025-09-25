use philox_mjr::*;

use std::fs::File;
use std::io::{BufWriter, Write};

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let n_timestep: usize = args[1].parse().unwrap();
    let n_particle: usize = args[2].parse().unwrap();
    let n_kernel: usize = args[3].parse().unwrap();
    let n_draw: usize = args[4].parse().unwrap();

    println!("n_timestep = {n_timestep}");
    println!("n_particle = {n_particle}");
    println!("n_kernel = {n_kernel}");
    println!("n_draw = {n_draw}");

    let key = [123, 420];
    let mut rng = philox4x32_10::BufRng::new(u32x4_from_u128(0), key);

    let f = File::create("stream").unwrap();
    let mut f = BufWriter::new(f);

    for ts in 0..n_timestep {
        for p in 0..n_particle {
            for k in 0..n_kernel {
                //rng.set_ctr(mixed_radix_u32x4_ctr(&[0, k, p, ts], &[32, 32, 32, 32]));

                rng.set_ctr([0_u32, k as u32, p as u32, ts as u32]);

                // Complicated logic is just for nice output: one line per draw
                // block with up to 4 draws shown (whole numbers of blocks of
                // 4xu32 are always drawn)
                //
                // Can just use `rng.next_u32()` in a loop to make as many draws
                // as needed - see src/bin/main_simple.rs
                let mut ctr;
                for d in 0..n_draw {
                    if d % 4 == 0 {
                        ctr = rng.get_ctr();
                        write!(
                            &mut f,
                            "{} {}  {} {} {} {} ",
                            key[0], key[1],
                            ctr[0], ctr[1], ctr[2], ctr[3],
                        ).unwrap();
                    }

                    write!(&mut f, " {}", rng.next_u32()).unwrap();

                    if (d % 4) == 3 || (d + 1) == n_draw {
                        writeln!(&mut f).unwrap();
                    }
                }
            }
        }
    }
}
