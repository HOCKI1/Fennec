use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::RwLock;

/// Priority category for VRAM allocations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ResourcePriority {
    LowAmbientTexture = 0,
    EnvironmentTexture = 1,
    HeroTexture = 2,
    GeometryAndSkeletons = 3,
    RenderTargetsAndDepth = 4, // Never evict
}

#[derive(Debug, Clone)]
pub struct TrackedVramResource {
    pub id: u64,
    pub name: String,
    pub size_bytes: usize,
    pub priority: ResourcePriority,
    pub last_used_frame: u64,
}

/// Proactive LRU Eviction & VRAM Arbiter.
/// Enforces hard memory boundaries for 6GB VRAM targets:
/// - Target: 4.5 - 5.0 GB maximum commit
/// - Prioritized LRU eviction before D3D12/OS driver out-of-memory triggers.
pub struct VramArbiter {
    budget_bytes: usize,
    current_frame: AtomicU64,
    resources: RwLock<HashMap<u64, TrackedVramResource>>,
    allocated_bytes: AtomicU64,
}

impl VramArbiter {
    pub fn new(budget_bytes: usize) -> Self {
        Self {
            budget_bytes,
            current_frame: AtomicU64::new(0),
            resources: RwLock::new(HashMap::new()),
            allocated_bytes: AtomicU64::new(0),
        }
    }

    pub fn advance_frame(&self) -> u64 {
        self.current_frame.fetch_add(1, Ordering::Relaxed) + 1
    }

    pub fn register_resource(
        &self,
        id: u64,
        name: &str,
        size_bytes: usize,
        priority: ResourcePriority,
    ) {
        let frame = self.current_frame.load(Ordering::Relaxed);
        let res = TrackedVramResource {
            id,
            name: name.to_string(),
            size_bytes,
            priority,
            last_used_frame: frame,
        };

        let mut map = self.resources.write().unwrap();
        map.insert(id, res);
        self.allocated_bytes.fetch_add(size_bytes as u64, Ordering::Relaxed);
    }

    pub fn touch_resource(&self, id: u64) {
        let frame = self.current_frame.load(Ordering::Relaxed);
        let mut map = self.resources.write().unwrap();
        if let Some(res) = map.get_mut(&id) {
            res.last_used_frame = frame;
        }
    }

    /// Evaluates if memory pressure exceeds target and returns candidate resource IDs to evict.
    pub fn collect_eviction_candidates(&self) -> Vec<u64> {
        let current_allocated = self.allocated_bytes.load(Ordering::Relaxed) as usize;
        if current_allocated <= self.budget_bytes {
            return Vec::new();
        }

        let bytes_to_free = current_allocated - self.budget_bytes;
        let mut candidates = Vec::new();

        let map = self.resources.read().unwrap();
        let mut sorted: Vec<&TrackedVramResource> = map.values().collect();

        // Sort by priority ascending (Low first), then by last_used_frame ascending (oldest first)
        sorted.sort_by_key(|r| (r.priority, r.last_used_frame));

        let mut freed = 0;
        for res in sorted {
            if res.priority == ResourcePriority::RenderTargetsAndDepth {
                continue; // Cannot evict render targets
            }

            candidates.push(res.id);
            freed += res.size_bytes;
            if freed >= bytes_to_free {
                break;
            }
        }

        candidates
    }

    pub fn evict_resource(&self, id: u64) -> bool {
        let mut map = self.resources.write().unwrap();
        if let Some(res) = map.remove(&id) {
            self.allocated_bytes.fetch_sub(res.size_bytes as u64, Ordering::Relaxed);
            true
        } else {
            false
        }
    }

    pub fn total_allocated_mb(&self) -> f64 {
        self.allocated_bytes.load(Ordering::Relaxed) as f64 / (1024.0 * 1024.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vram_arbiter_eviction_order() {
        let arbiter = VramArbiter::new(100 * 1024 * 1024); // 100 MB budget
        
        arbiter.register_resource(1, "Texture_Grass", 40 * 1024 * 1024, ResourcePriority::LowAmbientTexture);
        arbiter.register_resource(2, "Texture_HeroFace", 40 * 1024 * 1024, ResourcePriority::HeroTexture);
        arbiter.register_resource(3, "GBuffer_Albedo", 40 * 1024 * 1024, ResourcePriority::RenderTargetsAndDepth);

        // Total 120 MB > 100 MB budget -> must evict 20 MB
        let evictions = arbiter.collect_eviction_candidates();
        assert_eq!(evictions.len(), 1);
        assert_eq!(evictions[0], 1); // Grass texture (Low priority) selected first
    }
}
