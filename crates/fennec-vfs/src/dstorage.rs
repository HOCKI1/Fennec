use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use tracing::{error, info};

pub enum CompressionFormat {
    None,
    Zlib,
    BcPack,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MipDropStrategy {
    KeepAll,
    DropHighestMip, // Drops 0th mip (saves ~75% texture RAM)
    DropTopTwoMips, // Drops 0th and 1st mips (saves ~93% texture RAM)
}

pub struct DStorageRequest {
    pub file_path: PathBuf,
    pub offset: u64,
    pub size: usize,
    pub compression: CompressionFormat,
    pub mip_drop: MipDropStrategy,
    pub destination: Arc<std::sync::Mutex<Vec<u8>>>,
    pub completion_signal: Arc<std::sync::atomic::AtomicBool>,
}

pub struct DStorageQueue {
    sender: Sender<DStorageRequest>,
}

impl DStorageQueue {
    pub fn new() -> Self {
        let (sender, receiver): (Sender<DStorageRequest>, Receiver<DStorageRequest>) = channel();

        thread::Builder::new()
            .name("fennec-dstorage-worker".into())
            .spawn(move || {
                info!("DirectStorage background queue worker thread started.");
                while let Ok(req) = receiver.recv() {
                    Self::process_request(req);
                }
            })
            .expect("Failed to spawn dstorage worker");

        Self { sender }
    }

    pub fn enqueue(&self, request: DStorageRequest) {
        let _ = self.sender.send(request);
    }

    fn process_request(req: DStorageRequest) {
        let mut file = match File::open(&req.file_path) {
            Ok(f) => f,
            Err(e) => {
                error!("DirectStorage failed to open {:?}: {}", req.file_path, e);
                req.completion_signal.store(true, std::sync::atomic::Ordering::Release);
                return;
            }
        };

        if let Err(e) = file.seek(SeekFrom::Start(req.offset)) {
            error!("DirectStorage seek failed: {}", e);
            req.completion_signal.store(true, std::sync::atomic::Ordering::Release);
            return;
        }

        let mut raw_buf = vec![0u8; req.size];
        if let Err(e) = file.read_exact(&mut raw_buf) {
            error!("DirectStorage read failed: {}", e);
            req.completion_signal.store(true, std::sync::atomic::Ordering::Release);
            return;
        }

        let mut decompressed = match req.compression {
            CompressionFormat::None => raw_buf,
            CompressionFormat::Zlib => {
                match miniz_oxide::inflate::decompress_to_vec(&raw_buf) {
                    Ok(data) => data,
                    Err(e) => {
                        error!("DirectStorage zlib inflate failed: {:?}", e);
                        raw_buf
                    }
                }
            }
            CompressionFormat::BcPack => {
                // Pass-through to BCPack streaming decoder
                raw_buf
            }
        };

        // Apply Mip-Drop slicing if requested (e.g. for 6GB VRAM profile)
        match req.mip_drop {
            MipDropStrategy::KeepAll => {},
            MipDropStrategy::DropHighestMip => {
                // 0th mip in standard linear mip-chains takes roughly 75% of bytes
                if decompressed.len() > 1024 {
                    let slice_start = (decompressed.len() * 3) / 4;
                    decompressed = decompressed[slice_start..].to_vec();
                }
            }
            MipDropStrategy::DropTopTwoMips => {
                // Top two mips take roughly 93.75% of bytes
                if decompressed.len() > 1024 {
                    let slice_start = (decompressed.len() * 15) / 16;
                    decompressed = decompressed[slice_start..].to_vec();
                }
            }
        }

        let mut dest = req.destination.lock().unwrap();
        *dest = decompressed;

        req.completion_signal.store(true, std::sync::atomic::Ordering::Release);
    }
}
