use anyhow::{Context, Result};
use object::pe::*;
use object::read::pe::*;
use std::path::Path;
use tracing::info;

pub struct MappedImage {
    pub entry_point: u64,
    pub image_base: u64,
    pub size_of_image: usize,
    pub memory: Vec<u8>,
    pub pdata_range: Option<(usize, usize)>,
}

pub struct PeLoader;

impl PeLoader {
    pub fn load_and_map(data: &[u8]) -> Result<MappedImage> {
        let pe = PeFile64::parse(data).context("Failed to parse PE file")?;
        let opt = pe.nt_headers().optional_header();
        let image_base = opt.image_base();
        let entry_point = opt.address_of_entry_point() as u64;
        let size_of_image = opt.size_of_image() as usize;

        info!(
            "PE64 parsed: ImageBase=0x{:X}, EntryPoint=0x{:X}, Size=0x{:X}",
            image_base, entry_point, size_of_image
        );

        let mut memory = vec![0u8; size_of_image];

        // Map PE headers
        let header_size = opt.size_of_headers() as usize;
        let copy_header_len = header_size.min(data.len()).min(size_of_image);
        memory[..copy_header_len].copy_from_slice(&data[..copy_header_len]);

        // Map sections
        for section in pe.section_table().iter() {
            let va = section.virtual_address.get(object::LittleEndian) as usize;
            let raw_size = section.size_of_raw_data.get(object::LittleEndian) as usize;
            let raw_ptr = section.pointer_to_raw_data.get(object::LittleEndian) as usize;
            let virt_size = section.virtual_size.get(object::LittleEndian) as usize;

            if raw_size > 0 && raw_ptr < data.len() {
                let bytes_to_copy = raw_size.min(virt_size).min(data.len() - raw_ptr);
                if va + bytes_to_copy <= size_of_image {
                    memory[va..va + bytes_to_copy]
                        .copy_from_slice(&data[raw_ptr..raw_ptr + bytes_to_copy]);
                }
            }
        }

        // Locate exception directory (.pdata)
        let pdata_dir = pe.data_directory(IMAGE_DIRECTORY_ENTRY_EXCEPTION);
        let pdata_range = pdata_dir.map(|dir| (dir.virtual_address.get(object::LittleEndian) as usize, dir.size.get(object::LittleEndian) as usize));

        Ok(MappedImage {
            entry_point,
            image_base,
            size_of_image,
            memory,
            pdata_range,
        })
    }

    pub fn load_from_file(path: &Path) -> Result<MappedImage> {
        let bytes = std::fs::read(path).with_context(|| format!("Failed to read PE file: {:?}", path))?;
        Self::load_and_map(&bytes)
    }
}
