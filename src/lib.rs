/// Convert a `u128` to a `u32` array. The least significant 32 bits in `value` end up in the first
/// element of the array
pub fn u32x4_from_u128(value: u128) -> [u32; 4] {
    [
        value as u32,
        (value >> 32) as u32,
        (value >> 64) as u32,
        (value >> 96) as u32,
    ]
}

/// Convert a `u64` to a `u32` array. The least significant 32 bits in `value` end up in the first
/// element of the array
pub fn u32x2_from_u64(value: u64) -> [u32; 2] {
    [value as u32, (value >> 32) as u32]
}

/// Given a list of individual counter values and their capacities in bits, construct a single
/// counter by bitshifting the input values into the appropriate positions 
pub fn mixed_radix_u32x4_ctr(ctrs: &[usize], sizes: &[u32]) -> [u32; 4] {
    assert_eq!(ctrs.len(), sizes.len());
    assert_eq!(sizes.iter().sum::<u32>(), 128_u32);

    // TODO Not currently checking that the values in `ctrs` (which are usize) actually fit in the
    // number of bits given in `sizes`

    // Work out the amount to shift each ctr by from the sizes Basically just an iterator that
    // produces the cumulative sum of the elements of sizes, except that we pad with an initial
    // zero because the first ctr doesn't need shifting. This means the last size isn't used for
    // the shifting (the zipped iterator terminates after the ctrs iter, which has n elements not
    // (n + 1), stops producing `Some(...)`)
    let shifts = std::iter::once(0_u32).chain(sizes.iter().scan(0, |acc, &s| {
        *acc += s;
        Some(*acc)
    }));

    let ctr = ctrs
        .iter()
        .zip(shifts)
        .fold(0_u128, |acc, (&c, s)| acc | (c as u128) << s);

    u32x4_from_u128(ctr)
}

pub mod philox4x32_10 {
    // I've checked that the output stream is identical (up to 50M u32s) as that from the Random123
    // library (only checked a single key though)
    const ROUNDS: usize = 10;
    const M0: u32 = 0xD251_1F53u32;
    const M1: u32 = 0xCD9E_8D57u32;

    // Weyl constants
    const W0: u32 = 0x9E37_79B9u32;
    const W1: u32 = 0xBB67_AE85u32;

    /// Generate the 4xu32 block for the given `(ctr, key)` pair using Philox4x32-10
    pub fn generate_block(mut ctr: [u32; 4], mut key: [u32; 2]) -> [u32; 4] {
        for _ in 0..ROUNDS {
            // multiply pairs
            // TODO when implementing in Cuda, can use the _umulhi intrinsic
            let p0 = (ctr[0] as u64).wrapping_mul(M0 as u64);
            let p1 = (ctr[2] as u64).wrapping_mul(M1 as u64);

            // put the hi/low parts of the products into separate u32s
            let hi0 = (p0 >> 32) as u32;
            let lo0 = p0 as u32;
            let hi1 = (p1 >> 32) as u32;
            let lo1 = p1 as u32;

            // mix
            let new0 = hi1 ^ ctr[1] ^ key[0];
            let new1 = lo1;
            let new2 = hi0 ^ ctr[3] ^ key[1];
            let new3 = lo0;

            ctr = [new0, new1, new2, new3];

            // add Weyl constants to key words
            key[0] = key[0].wrapping_add(W0);
            key[1] = key[1].wrapping_add(W1);
        }

        ctr
    }

    /// A buffered Philox4x32-10 generator
    pub struct BufRng {
        ctr: [u32; 4],
        key: [u32; 2],
        buf: [u32; 4],
        idx: usize,
    }

    impl BufRng {
        /// Construct a new buffered Philox4x32-10 generator
        pub fn new(ctr: [u32; 4], key: [u32; 2]) -> Self {
            BufRng {
                ctr,
                key,
                buf: [0; 4],
                idx: 4,
            }
        }

        /// Sets the counter to `ctr` and ensures new draws will be from the start of the block
        pub fn set_ctr(&mut self, ctr: [u32; 4]) {
            self.ctr = ctr;
            self.idx = 4;
        }

        /// Get the current value of `ctr` (mainly for debugging)
        pub fn get_ctr(&self) -> [u32; 4] {
            self.ctr
        }

        /// Increments the ctr, handling any overflow by spilling over into the next most
        /// significant word when needed
        // Probably overkill in practice since we'll be setting all parts of the ctr manually
        // except possibly for the part corresponding to the number of draw blocks
        pub fn increment_ctr(&mut self) {
            let (nw_0, carry_0) = self.ctr[0].overflowing_add(1);
            self.ctr[0] = nw_0;
            if carry_0 {
                let (nw_1, carry_1) = self.ctr[1].overflowing_add(1);
                self.ctr[1] = nw_1;
                if carry_1 {
                    let (nw_2, carry_2) = self.ctr[2].overflowing_add(1);
                    self.ctr[2] = nw_2;
                    if carry_2 {
                        self.ctr[3] = self.ctr[3].wrapping_add(1);
                    }
                }
            }
        }

        /// Get a `u32` from the stream, drawing new blocks and buffering etc as needed
        pub fn next_u32(&mut self) -> u32 {
            if self.idx == 4 {
                self.buf = generate_block(self.ctr, self.key);
                self.increment_ctr();
                self.idx = 0;
            }
            let result = self.buf[self.idx];
            self.idx += 1;
            result
        }
    }
}
