use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VramProfile {
    Auto,
    Low6Gb,
    Medium8Gb,
    High12GbPlus,
}

impl Default for VramProfile {
    fn default() -> Self {
        Self::Auto
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FennecConfig {
    pub game_path: PathBuf,
    pub data_path: PathBuf,
    
    // VRAM optimization profile
    #[serde(default)]
    pub vram_profile: VramProfile,

    // Performance & Port options
    #[serde(default = "default_true")]
    pub patch_clzero: bool,
    
    #[serde(default = "default_true")]
    pub port_descriptors: bool,
    
    #[serde(default = "default_true")]
    pub port_cbv_raw: bool,
    
    #[serde(default = "default_true")]
    pub port_constants_direct: bool,
    
    #[serde(default = "default_true")]
    pub texture_pool_enabled: bool,
    
    #[serde(default = "default_true")]
    pub residency_management: bool,

    // 6GB specific memory optimizations
    #[serde(default = "default_true")]
    pub transient_aliasing_enabled: bool,

    #[serde(default = "default_true")]
    pub force_mip_drop_under_pressure: bool,

    #[serde(default = "default_true")]
    pub sparse_tiling_enabled: bool,

    #[serde(default = "default_true")]
    pub upscale_enabled: bool,
    
    #[serde(default = "default_true")]
    pub direct_dxil: bool,
    
    #[serde(default = "default_true")]
    pub wave64_on_wave32: bool,

    // Resource limits
    #[serde(default = "default_uma_windows")]
    pub uma_windows: usize,

    #[serde(default = "default_partition_count")]
    pub lock_partitions: usize,

    #[serde(default = "default_texture_block_size")]
    pub texture_block_bytes: usize,

    #[serde(default = "default_vram_target_mb")]
    pub vram_target_mb: usize,
}

fn default_true() -> bool { true }
fn default_uma_windows() -> usize { 8 }
fn default_partition_count() -> usize { 64 }
fn default_texture_block_size() -> usize { 64 * 1024 * 1024 } // 64 MiB
fn default_vram_target_mb() -> usize { 5120 } // 5 GiB default target (safe for 6GB cards)

impl Default for FennecConfig {
    fn default() -> Self {
        Self {
            game_path: PathBuf::from("game"),
            data_path: PathBuf::from("data"),
            vram_profile: VramProfile::default(),
            patch_clzero: true,
            port_descriptors: true,
            port_cbv_raw: true,
            port_constants_direct: true,
            texture_pool_enabled: true,
            residency_management: true,
            transient_aliasing_enabled: true,
            force_mip_drop_under_pressure: true,
            sparse_tiling_enabled: true,
            upscale_enabled: true,
            direct_dxil: true,
            wave64_on_wave32: true,
            uma_windows: default_uma_windows(),
            lock_partitions: default_partition_count(),
            texture_block_bytes: default_texture_block_size(),
            vram_target_mb: default_vram_target_mb(),
        }
    }
}
