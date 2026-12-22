use std::io;
use std::path::{Path, PathBuf};

use tokio::fs;

/// The folder of the photos' files, which are all JPEG.
#[derive(Debug, Clone)]
pub struct PhotoFolder {
    path: PathBuf,
}

impl PhotoFolder {
    pub async fn open(path: &Path) -> io::Result<Self> {
        fs::create_dir_all(path).await?;
        Ok(Self {
            path: path.to_owned(),
        })
    }

    pub async fn add(&self, name: &str, jpeg: &[u8]) -> io::Result<()> {
        fs::write(self.path.join(name), jpeg).await
    }

    pub async fn read(&self, name: &str) -> io::Result<Vec<u8>> {
        fs::read(self.path.join(name)).await
    }

    pub async fn remove(&self, name: &str) -> io::Result<()> {
        fs::remove_file(self.path.join(name)).await
    }
}
