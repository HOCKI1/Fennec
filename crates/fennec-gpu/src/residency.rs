use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use tracing::{debug, warn};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryPressureLevel {
    Normal,
    Moderate, // Free commit < 4 GiB: limit streaming to 64 MiB/frame
    High,     // Free commit < 1.5 GiB: limit streaming to 16 MiB/frame
    Critical, // Free commit < 512 MiB: pause texture sweep to avoid OOM
}

pub struct ResidencyManager {
    available_commit_mb: AtomicU64,
    current_level: AtomicUsize,
    last_sample_tick: AtomicU64,
}

impl ResidencyManager {
    pub fn new() -> Self {
        Self {
            available_commit_mb: AtomicU64::new(16 * 1024), // 16 GiB default
            current_level: AtomicUsize::new(MemoryPressureLevel::Normal as usize),
            last_sample_tick: AtomicU64::new(0),
        }
    }

    /// Updates current memory pressure from host metrics.
    pub fn update_memory_status(&self, free_ram_mb: u64, free_commit_mb: u64) -> MemoryPressureLevel {
        self.available_commit_mb.store(free_commit_mb, Ordering::Relaxed);

        let level = if free_commit_mb < 512 || free_ram_mb < 1024 {
            warn!("CRITICAL memory pressure! Free commit: {} MB, Free RAM: {} MB. Halting texture uploads.", free_commit_mb, free_ram_mb);
            MemoryPressureLevel::Critical
        } else if free_commit_mb < 1536 || free_ram_mb < 2048 {
            warn!("HIGH memory pressure! Limiting texture streaming budget to 16 MB/frame.");
            MemoryPressureLevel::High
        } else if free_commit_mb < 4096 || free_ram_mb < 3072 {
            debug!("Moderate memory pressure. Limiting texture streaming budget to 64 MB/frame.");
            MemoryPressureLevel::Moderate
        } else {
            MemoryPressureLevel::Normal
        };

        self.current_level.store(level as usize, Ordering::Relaxed);
        level
    }

    pub fn max_streaming_bytes_per_frame(&self) -> usize {
        match self.current_level.load(Ordering::Relaxed) {
            x if x == MemoryPressureLevel::Critical as usize => 0,
            x if x == MemoryPressureLevel::High as usize => 16 * 1024 * 1024,
            x if x == MemoryPressureLevel::Moderate as usize => 64 * 1024 * 1024,
            _ => 256 * 1024 * 1024, // 256 MiB normal budget
        }
    }
}
