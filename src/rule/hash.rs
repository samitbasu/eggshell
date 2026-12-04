//! The content hash of rules: fast, and fixed, the same in every build, on
//! every target and in every run, so that it can key a cache and, later, be
//! saved.

use std::hash::{Hash, Hasher};

/// The hash of `value`'s content.
pub(crate) fn content_hash<T: Hash + ?Sized>(value: &T) -> u64 {
    let mut hasher = FoldHasher::default();
    value.hash(&mut hasher);
    hasher.finish()
}

/// A folded-multiply hasher, as foldhash's: each word is mixed in by a
/// 64×64→128-bit multiply whose halves are xored.
struct FoldHasher {
    state: u64,
}

impl Default for FoldHasher {
    fn default() -> Self {
        Self { state: SEED }
    }
}

/// The fractional digits of π, as foldhash seeds with.
const SEED: u64 = 0x243f_6a88_85a3_08d3;
const MULTIPLIER: u64 = 0x1319_8a2e_0370_7344;
const FINISH: u64 = 0xa409_3822_299f_31d0;

fn folded_multiply(x: u64, y: u64) -> u64 {
    let full = u128::from(x) * u128::from(y);
    (full as u64) ^ ((full >> 64) as u64)
}

impl FoldHasher {
    fn mix(&mut self, word: u64) {
        self.state = folded_multiply(self.state ^ word, MULTIPLIER);
    }
}

impl Hasher for FoldHasher {
    fn write(&mut self, bytes: &[u8]) {
        let (words, rest) = bytes.as_chunks::<8>();
        for word in words {
            self.mix(u64::from_le_bytes(*word));
        }
        let mut word = [0; 8];
        for (to, from) in word.iter_mut().zip(rest) {
            *to = *from;
        }
        // The length, so that trailing zero bytes are not lost.
        self.mix(u64::from_le_bytes(word) ^ ((rest.len() as u64) << 56));
    }

    fn write_u8(&mut self, n: u8) {
        self.mix(u64::from(n));
    }

    fn write_u16(&mut self, n: u16) {
        self.mix(u64::from(n));
    }

    fn write_u32(&mut self, n: u32) {
        self.mix(u64::from(n));
    }

    fn write_u64(&mut self, n: u64) {
        self.mix(n);
    }

    fn write_usize(&mut self, n: usize) {
        self.mix(n as u64);
    }

    fn write_i8(&mut self, n: i8) {
        self.write_u8(n as u8);
    }

    fn write_i16(&mut self, n: i16) {
        self.write_u16(n as u16);
    }

    fn write_i32(&mut self, n: i32) {
        self.write_u32(n as u32);
    }

    fn write_i64(&mut self, n: i64) {
        self.write_u64(n as u64);
    }

    fn write_isize(&mut self, n: isize) {
        self.write_usize(n as usize);
    }

    fn finish(&self) -> u64 {
        folded_multiply(self.state, FINISH)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A change here changes every saved hash: the algorithm is pinned.
    #[test]
    fn the_hash_is_fixed() {
        assert_eq!(
            content_hash(&(1_u32, "flex", [2.5_f32.to_bits()])),
            0x453c_ba22_ed28_a3c3
        );
    }

    #[test]
    fn a_byte_string_is_hashed_with_its_length() {
        assert_ne!(content_hash(&[0_u8; 3][..]), content_hash(&[0_u8; 4][..]));
        assert_ne!(content_hash("ab"), content_hash("ab\0"));
    }

    #[test]
    fn widths_and_orders_tell_apart() {
        assert_ne!(content_hash(&(1_u32, 2_u32)), content_hash(&(2_u32, 1_u32)));
        assert_ne!(content_hash(&1_u64), content_hash(&2_u64));
    }
}
