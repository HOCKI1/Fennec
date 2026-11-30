use fennec_core::memory::{align_up, UMA_WINDOW_SIZE};
use tracing::info;

pub struct UmaWindow {
    pub index: usize,
    pub base_address: u64,
    pub size: usize,
    pub is_coherent: bool,
}

/// Unified Memory Architecture (UMA) virtualization.
/// On console, CPU and GPU share physical RAM.
/// On PC, memory is partitioned into 4 GiB-aligned windows opened directly as D3D12 heaps
/// (`ID3D12Device3::OpenExistingHeapFromAddress`), avoiding per-frame staging copy passes.
pub struct UmaAperture {
    base_address: u64,
    num_windows: usize,
    windows: Vec<UmaWindow>,
}

impl UmaAperture {
    pub fn new(base_address: u64, num_windows: usize) -> Self {
        let aligned_base = align_up(base_address as usize, UMA_WINDOW_SIZE) as u64;
        let mut windows = Vec::with_capacity(num_windows);

        for i in 0..num_windows {
            windows.push(UmaWindow {
                index: i,
                base_address: aligned_base + (i as u64 * UMA_WINDOW_SIZE as u64),
                size: UMA_WINDOW_SIZE,
                is_coherent: i == 0 || i >= 4, // Reserve middle windows for sparse textures if needed
            });
        }

        info!(
            "Initialized UMA Aperture: {} windows of 4 GiB (Total: {} GiB) starting at 0x{:X}",
            num_windows,
            num_windows * 4,
            aligned_base
        );

        Self {
            base_address: aligned_base,
            num_windows,
            windows,
        }
    }

    #[inline]
    pub fn resolve_address(&self, gpu_address: u64) -> Option<(usize, u32)> {
        if gpu_address < self.base_address {
            return None;
        }

        let offset_from_base = gpu_address - self.base_address;
        let window_idx = (offset_from_base >> 32) as usize;

        if window_idx < self.num_windows {
            let offset_in_window = (offset_from_base & 0xFFFF_FFFF) as u32;
            Some((window_idx, offset_in_window))
        } else {
            None
        }
    }

    pub fn windows(&self) -> &[UmaWindow] {
        &self.windows
    }
}
