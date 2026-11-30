use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::PathBuf;
use tracing::debug;

pub struct ShaderDiskCache {
    cache_dir: PathBuf,
}

impl ShaderDiskCache {
    pub fn new(cache_dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&cache_dir);
        Self { cache_dir }
    }

    pub fn compute_key(source_bytes: &[u8], features_flags: u64) -> String {
        let mut hasher = blake3::Hasher::new();
        hasher.update(source_bytes);
        hasher.update(&features_flags.to_le_bytes());
        hasher.finalize().to_hex().to_string()
    }

    pub fn get(&self, key: &str) -> Option<Vec<u8>> {
        let path = self.cache_dir.join(format!("{}.dxil", key));
        if let Ok(mut file) = File::open(path) {
            let mut data = Vec::new();
            if file.read_to_end(&mut data).is_ok() {
                debug!("Shader cache hit for key: {}", key);
                return Some(data);
            }
        }
        None
    }

    pub fn put(&self, key: &str, data: &[u8]) {
        let path = self.cache_dir.join(format!("{}.dxil", key));
        if let Ok(mut file) = File::create(path) {
            let _ = file.write_all(data);
            debug!("Stored shader in disk cache for key: {}", key);
        }
    }
}
