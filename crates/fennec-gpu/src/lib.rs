pub mod descriptor_marks;
pub mod partitioned_locks;
pub mod pool;
pub mod residency;
pub mod sparse_tiling;
pub mod transient_aliasing;
pub mod uma;
pub mod vram_arbiter;

pub use descriptor_marks::DescriptorTracker;
pub use partitioned_locks::PartitionedJournal;
pub use pool::{BlockSuballocator, TextureBlockPool};
pub use residency::{MemoryPressureLevel, ResidencyManager};
pub use sparse_tiling::{SparseTexture, SparseTilePool, TileResidencyState, TILE_SIZE_BYTES};
pub use transient_aliasing::{AliasedHeapBlock, FramePassPhase, TransientAliasingManager};
pub use uma::{UmaAperture, UmaWindow};
pub use vram_arbiter::{ResourcePriority, TrackedVramResource, VramArbiter};
