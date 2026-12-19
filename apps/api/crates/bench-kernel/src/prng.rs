//! mulberry32: the same generator as `parity/lib/prng.ts`, so Rust and TypeScript draw identical batches.

/// A seeded generator.
#[derive(Debug, Clone)]
pub struct Rng(u32);

impl Rng {
    /// Starts at `seed`.
    #[must_use]
    pub const fn new(seed: u32) -> Self {
        Self(seed)
    }

    /// A float in [0, 1) as 32 random bits over 2^32 (so it can be compared across languages).
    pub fn next_u32(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 0x3d));
        t ^ (t >> 14)
    }

    /// An integer in `lo..=hi`, drawn as `lo + floor(next * (hi - lo + 1))` over a 2^32 denominator,
    /// exactly as the TypeScript does (in `f64`, which holds every operand exactly).
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0 <= floor(x * span) < span <= 2^32
    pub fn int(&mut self, lo: u32, hi: u32) -> u32 {
        let span = f64::from(hi - lo + 1);
        lo + (f64::from(self.next_u32()) / 4_294_967_296.0 * span).floor() as u32
    }
}

#[cfg(test)]
mod tests {
    use super::Rng;

    #[test]
    fn the_stream_is_the_published_mulberry32_one() {
        // First outputs for seed 1, computed with the TypeScript generator in parity/lib/prng.ts.
        let mut rng = Rng::new(1);
        assert_eq!(
            [rng.next_u32(), rng.next_u32(), rng.next_u32()],
            [2_693_262_067, 11_749_833, 2_265_367_787]
        );
    }

    #[test]
    fn ints_stay_inside_their_range() {
        let mut rng = Rng::new(7);
        assert!((0..10_000).all(|_| (3..=9).contains(&rng.int(3, 9))));
    }
}
