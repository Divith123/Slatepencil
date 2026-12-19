//! A 32-bit FNV-1a fold over the numbers a batch produces.

/// FNV-1a over 32-bit words, matching `parity/bench/kernel.ts`.
#[derive(Debug, Clone, Copy)]
pub struct Fold(u32);

impl Default for Fold {
    fn default() -> Self {
        Self(0x811c_9dc5)
    }
}

impl Fold {
    /// Mixes one 32-bit word in, byte by byte.
    pub fn word(&mut self, value: u32) {
        for byte in value.to_le_bytes() {
            self.0 = (self.0 ^ u32::from(byte)).wrapping_mul(0x0100_0193);
        }
    }

    /// Mixes a signed amount in as two words (low, then high), so amounts beyond 32 bits count.
    pub fn amount(&mut self, value: i64) {
        let bits = value.cast_unsigned();
        self.word(u32::try_from(bits & 0xffff_ffff).unwrap_or(0));
        self.word(u32::try_from(bits >> 32).unwrap_or(0));
    }

    /// Mixes a string in by its UTF-16 code units, as the TypeScript sees it.
    pub fn text(&mut self, value: &str) {
        self.word(u32::try_from(value.encode_utf16().count()).unwrap_or(u32::MAX));
        for unit in value.encode_utf16() {
            self.word(u32::from(unit));
        }
    }

    /// The checksum so far.
    #[must_use]
    pub const fn finish(self) -> u32 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::Fold;

    #[test]
    fn empty_is_the_offset_basis_and_order_matters() {
        assert_eq!(Fold::default().finish(), 0x811c_9dc5);
        let (mut a, mut b) = (Fold::default(), Fold::default());
        a.word(1);
        a.word(2);
        b.word(2);
        b.word(1);
        assert_ne!(a.finish(), b.finish());
    }

    #[test]
    fn negative_amounts_fold_as_twos_complement() {
        let (mut a, mut b) = (Fold::default(), Fold::default());
        a.amount(-1);
        b.word(0xffff_ffff);
        b.word(0xffff_ffff);
        assert_eq!(a.finish(), b.finish());
    }
}
