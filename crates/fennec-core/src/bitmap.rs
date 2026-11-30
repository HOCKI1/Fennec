use std::sync::atomic::{AtomicU64, Ordering};

/// A high-performance two-level atomic dirty bitmap.
/// Used for tracking descriptor table stores and dirty memory regions
/// without requiring full linear scans over hundreds of thousands of slots.
pub struct AtomicDirtyBitmap {
    /// Level 1: coarse mask (each bit represents 64 words, i.e., 4096 slots).
    coarse: Vec<AtomicU64>,
    /// Level 0: fine bits (1 bit per tracked slot/entry).
    fine: Vec<AtomicU64>,
    total_slots: usize,
}

impl AtomicDirtyBitmap {
    pub fn new(total_slots: usize) -> Self {
        let fine_words = (total_slots + 63) / 64;
        let coarse_words = (fine_words + 63) / 64;

        let mut fine = Vec::with_capacity(fine_words);
        for _ in 0..fine_words {
            fine.push(AtomicU64::new(0));
        }

        let mut coarse = Vec::with_capacity(coarse_words);
        for _ in 0..coarse_words {
            coarse.push(AtomicU64::new(0));
        }

        Self {
            coarse,
            fine,
            total_slots,
        }
    }

    #[inline]
    pub fn mark(&self, index: usize) {
        if index >= self.total_slots {
            return;
        }

        let word_idx = index / 64;
        let bit_idx = index % 64;
        let mask = 1u64 << bit_idx;

        // Set fine bit
        let old = self.fine[word_idx].fetch_or(mask, Ordering::Release);
        if old == 0 {
            // Set coarse bit when first bit in word becomes set
            let coarse_word_idx = word_idx / 64;
            let coarse_bit_idx = word_idx % 64;
            self.coarse[coarse_word_idx].fetch_or(1u64 << coarse_bit_idx, Ordering::Release);
        }
    }

    /// Drains all marked indices into a caller-supplied buffer and clears them atomically.
    pub fn drain_dirty(&self, out: &mut Vec<usize>) {
        out.clear();

        for (c_idx, c_word) in self.coarse.iter().enumerate() {
            let coarse_val = c_word.swap(0, Ordering::AcqRel);
            if coarse_val == 0 {
                continue;
            }

            let mut c_bits = coarse_val;
            while c_bits != 0 {
                let bit = c_bits.trailing_zeros();
                let fine_word_idx = c_idx * 64 + bit as usize;
                c_bits &= !(1u64 << bit);

                if fine_word_idx < self.fine.len() {
                    let fine_val = self.fine[fine_word_idx].swap(0, Ordering::AcqRel);
                    let mut f_bits = fine_val;
                    while f_bits != 0 {
                        let f_bit = f_bits.trailing_zeros();
                        let slot = fine_word_idx * 64 + f_bit as usize;
                        if slot < self.total_slots {
                            out.push(slot);
                        }
                        f_bits &= !(1u64 << f_bit);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dirty_bitmap() {
        let bitmap = AtomicDirtyBitmap::new(100_000);
        bitmap.mark(42);
        bitmap.mark(63);
        bitmap.mark(64);
        bitmap.mark(99_999);

        let mut dirty = Vec::new();
        bitmap.drain_dirty(&mut dirty);

        assert_eq!(dirty, vec![42, 63, 64, 99_999]);

        // After drain, it should be empty
        bitmap.drain_dirty(&mut dirty);
        assert!(dirty.is_empty());
    }
}
