use std::collections::HashSet;
use std::fs::{self, File};
use std::io;
use std::path::PathBuf;
use std::sync::RwLock;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MountTarget {
    Game(PathBuf),
    Overlay(PathBuf),
    PassThrough(PathBuf),
}

pub struct CowVfs {
    game_root: PathBuf,
    overlay_root: PathBuf,
    temp_root: PathBuf,
    whiteouts: RwLock<HashSet<PathBuf>>,
}

impl CowVfs {
    pub fn new(game_root: PathBuf, data_root: PathBuf) -> Self {
        let overlay_root = data_root.join("overlay");
        let temp_root = data_root.join("temp");

        let _ = fs::create_dir_all(&overlay_root);
        let _ = fs::create_dir_all(&temp_root);

        Self {
            game_root,
            overlay_root,
            temp_root,
            whiteouts: RwLock::new(HashSet::new()),
        }
    }

    /// Translates console paths (e.g. `GAME:\data\world.rpf`, `T:\cache`) into host paths.
    pub fn resolve_path(&self, console_path: &str) -> MountTarget {
        let normalized = console_path.replace('/', "\\");

        if normalized.starts_with("GAME:") || normalized.starts_with("G:\\") || normalized.starts_with("D:\\") {
            let rel = normalized
                .trim_start_matches("GAME:")
                .trim_start_matches("G:\\")
                .trim_start_matches("D:\\")
                .trim_start_matches('\\');

            let rel_path = PathBuf::from(rel);

            // Check if file is whited-out
            if self.whiteouts.read().unwrap().contains(&rel_path) {
                return MountTarget::PassThrough(self.overlay_root.join(&rel_path));
            }

            // Check if overlay already has a modified version
            let overlay_path = self.overlay_root.join(&rel_path);
            if overlay_path.exists() {
                return MountTarget::Overlay(overlay_path);
            }

            return MountTarget::Game(self.game_root.join(&rel_path));
        }

        if normalized.starts_with("T:") || normalized.starts_with("TEMP:") {
            let rel = normalized
                .trim_start_matches("T:")
                .trim_start_matches("TEMP:")
                .trim_start_matches('\\');
            return MountTarget::PassThrough(self.temp_root.join(rel));
        }

        MountTarget::PassThrough(PathBuf::from(console_path))
    }

    /// Opens a file for reading, checking overlay first, then read-only game root.
    pub fn open_read(&self, console_path: &str) -> io::Result<File> {
        match self.resolve_path(console_path) {
            MountTarget::Overlay(p) | MountTarget::PassThrough(p) => File::open(p),
            MountTarget::Game(p) => File::open(p),
        }
    }

    /// Opens a file for writing. Never writes to game directory; transparently creates
    /// or copies to overlay.
    pub fn open_write(&self, console_path: &str) -> io::Result<File> {
        let normalized = console_path.replace('/', "\\");
        let rel = normalized
            .trim_start_matches("GAME:")
            .trim_start_matches("G:\\")
            .trim_start_matches("D:\\")
            .trim_start_matches('\\');

        let overlay_file = self.overlay_root.join(rel);
        if let Some(parent) = overlay_file.parent() {
            fs::create_dir_all(parent)?;
        }

        // If overlay file doesn't exist but game file does, copy it first (CoW)
        let game_file = self.game_root.join(rel);
        if !overlay_file.exists() && game_file.exists() {
            let _ = fs::copy(&game_file, &overlay_file);
        }

        self.whiteouts.write().unwrap().remove(&PathBuf::from(rel));
        File::create(&overlay_file)
    }
}
