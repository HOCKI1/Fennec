use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::RwLock;

pub const TILE_SIZE_BYTES: usize = 64 * 1024; // 64 KiB standard D3D12 tile

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileResidencyState {
    Unmapped,
    Resident(u32), // Physical tile pool index
    PendingLoad,
}

/// Sparse / Tiled Texture representation.
/// Manages virtual-to-physical 64KB tile mappings for giant virtual textures,
/// avoiding allocating non-visible mip levels or offscreen segments in VRAM.
pub struct SparseTexture {
    pub id: u64,
    pub width: u32,
    pub height: u32,
    pub mips: u32,
    pub total_tiles: usize,
    tiles: RwLock<Vec<TileResidencyState>>,
    resident_count: AtomicU64,
}

impl SparseTexture {
    pub fn new(id: u64, width: u32, height: u32, mips: u32) -> Self {
        // Calculate approximate tile count
        let mut total_tiles = 0;
        let mut w = width;
        let mut h = height;
        for _ in 0..mips {
            let tiles_w = (w as usize + 255) / 256;
            let tiles_h = (h as usize + 255) / 256;
            total_tiles += (tiles_w * tiles_h).max(1);
            w = (w / 2).max(1);
            h = (h / 2).max(1);
        }

        Self {
            id,
            width,
            height,
            mips,
            total_tiles,
            tiles: RwLock::new(vec![TileResidencyState::Unmapped; total_tiles]),
            resident_count: AtomicU64::new(0),
        }
    }

    /// Maps a 64KB physical tile to a virtual tile slot.
    pub fn map_tile(&self, tile_index: usize, physical_slot: u32) -> bool {
        let mut tiles = self.tiles.write().unwrap();
        if tile_index < tiles.len() {
            if let TileResidencyState::Unmapped = tiles[tile_index] {
                self.resident_count.fetch_add(1, Ordering::Relaxed);
            }
            tiles[tile_index] = TileResidencyState::Resident(physical_slot);
            true
        } else {
            false
        }
    }

    /// Unmaps a physical tile when it goes out of screen view.
    pub fn unmap_tile(&self, tile_index: usize) -> bool {
        let mut tiles = self.tiles.write().unwrap();
        if tile_index < tiles.len() {
            if let TileResidencyState::Resident(_) = tiles[tile_index] {
                self.resident_count.fetch_sub(1, Ordering::Relaxed);
                tiles[tile_index] = TileResidencyState::Unmapped;
                true
            } else {
                false
            }
        } else {
            false
        }
    }

    pub fn resident_memory_bytes(&self) -> usize {
        (self.resident_count.load(Ordering::Relaxed) as usize) * TILE_SIZE_BYTES
    }

    pub fn virtual_memory_bytes(&self) -> usize {
        self.total_tiles * TILE_SIZE_BYTES
    }
}

/// Physical 64KB Tile Pool in D3D12 Default VRAM heap.
pub struct SparseTilePool {
    pool_size_tiles: usize,
    free_tiles: RwLock<Vec<u32>>,
}

impl SparseTilePool {
    pub fn new(pool_size_tiles: usize) -> Self {
        let free_tiles = (0..pool_size_tiles as u32).collect();
        Self {
            pool_size_tiles,
            free_tiles: RwLock::new(free_tiles),
        }
    }

    pub fn allocate_tile(&self) -> Option<u32> {
        let mut free = self.free_tiles.write().unwrap();
        free.pop()
    }

    pub fn free_tile(&self, slot: u32) {
        let mut free = self.free_tiles.write().unwrap();
        free.push(slot);
    }

    pub fn used_tiles(&self) -> usize {
        self.pool_size_tiles - self.free_tiles.read().unwrap().len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sparse_texture_savings() {
        // 4K texture with 12 mips
        let tex = SparseTexture::new(1, 4096, 4096, 12);
        let pool = SparseTilePool::new(1024);

        // Initially zero resident bytes
        assert_eq!(tex.resident_memory_bytes(), 0);
        assert!(tex.virtual_memory_bytes() > 0);

        // Map only 10 visible tiles
        for i in 0..10 {
            let slot = pool.allocate_tile().unwrap();
            assert!(tex.map_tile(i, slot));
        }

        assert_eq!(tex.resident_memory_bytes(), 10 * 64 * 1024);
        assert!(tex.resident_memory_bytes() < tex.virtual_memory_bytes());
    }
}
