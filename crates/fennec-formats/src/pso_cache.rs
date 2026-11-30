use anyhow::{bail, Result};
use tracing::info;

pub struct PsoHeader {
    pub magic: [u8; 4], // "PS\0\x09"
    pub graphics_pso_count: u32,
    pub compute_pso_count: u32,
    pub meta_index_count: u32,
    pub shader_index_count: u32,
    pub meta_blob_size: u32,
    pub code_blob_size: u32,
}

/// Reverse-engineered parser for Xbox Series Pipeline State Object (PSO) caches.
/// Contains precompiled graphics PSOs and compute PSOs.
pub struct ConsolePsoCache {
    pub header: PsoHeader,
}

impl ConsolePsoCache {
    pub const MAGIC: [u8; 4] = [0x50, 0x53, 0x00, 0x09]; // "PS\0\x09"

    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < 0x80 {
            bail!("Buffer too small for PSO cache header");
        }

        let magic: [u8; 4] = bytes[0..4].try_into()?;
        if magic != Self::MAGIC {
            bail!("Invalid PSO cache magic: {:?}", magic);
        }

        // Read offsets starting at +0x50
        let read_u32 = |offset: usize| -> u32 {
            u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
        };

        let graphics_pso_count = read_u32(0x50);
        let compute_pso_count = read_u32(0x54);
        let meta_index_count = read_u32(0x58);
        let shader_index_count = read_u32(0x5C);
        let meta_blob_size = read_u32(0x60);
        let code_blob_size = read_u32(0x64);

        info!(
            "Parsed Console PSO Cache: {} graphics PSOs, {} compute PSOs, code blob: {:.2} MB",
            graphics_pso_count,
            compute_pso_count,
            code_blob_size as f64 / (1024.0 * 1024.0)
        );

        Ok(Self {
            header: PsoHeader {
                magic,
                graphics_pso_count,
                compute_pso_count,
                meta_index_count,
                shader_index_count,
                meta_blob_size,
                code_blob_size,
            },
        })
    }
}
