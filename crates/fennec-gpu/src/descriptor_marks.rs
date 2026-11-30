use fennec_core::bitmap::AtomicDirtyBitmap;
use std::sync::{Arc, Mutex};

/// Tracks patched descriptor-table stores from the game executable.
/// Replaces full linear scans over 600,000 slots per frame with event-driven dirty slot collection.
pub struct DescriptorTracker {
    dirty_bitmap: Arc<AtomicDirtyBitmap>,
    temp_slots_buffer: Mutex<Vec<usize>>,
}

impl DescriptorTracker {
    pub const TOTAL_TRACKED_SLOTS: usize = 1_000_000;

    pub fn new() -> Self {
        Self {
            dirty_bitmap: Arc::new(AtomicDirtyBitmap::new(Self::TOTAL_TRACKED_SLOTS)),
            temp_slots_buffer: Mutex::new(Vec::with_capacity(4096)),
        }
    }

    /// Called by the patched instruction site in the game executable.
    #[inline]
    pub fn mark_written_slot(&self, slot: usize) {
        self.dirty_bitmap.mark(slot);
    }

    /// Gathers all slots modified during the current frame and resets their dirty state.
    pub fn take_dirty_slots(&self, out: &mut Vec<usize>) {
        self.dirty_bitmap.drain_dirty(out);
    }
}
