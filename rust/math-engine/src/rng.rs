//! Repeatable choices: the same seed always gives the same exercise.

use crate::number::{gcd, Ratio};

/// SplitMix64, small and well spread even for neighbouring seeds.
pub(crate) struct Rng(u64);

impl Rng {
    pub(crate) fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub(crate) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// From `low` to `high`, both included.
    pub(crate) fn int(&mut self, low: i128, high: i128) -> i128 {
        low + (self.next() % ((high - low + 1) as u64)) as i128
    }

    pub(crate) fn ratio(&mut self, low: i128, high: i128) -> Ratio {
        Ratio::from(self.int(low, high))
    }

    pub(crate) fn coin(&mut self) -> bool {
        self.next() & 1 == 1
    }

    pub(crate) fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[(self.next() % from.len() as u64) as usize]
    }

    /// A reduced fraction that is not whole, below 1 unless `large`.
    pub(crate) fn proper(&mut self, max: i128, large: bool) -> (i128, i128) {
        loop {
            let d = self.int(2, max);
            let n = self.int(1, if large { 2 * d } else { d - 1 });
            if gcd(n, d) == 1 {
                return (n, d);
            }
        }
    }

    /// Not zero, between `-max` and `max`.
    pub(crate) fn signed(&mut self, max: i128) -> i128 {
        let n = self.int(1, max);
        if self.coin() {
            n
        } else {
            -n
        }
    }
}
