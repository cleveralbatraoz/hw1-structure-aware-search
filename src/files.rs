use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};

pub fn checksum(path: &Path) -> Result<String> {
    let mut sha = Sha256::new();
    io::copy(&mut File::open(path)?, &mut sha)?;
    Ok(format!("{:x}", sha.finalize()))
}

pub fn fetch(path: &Path, url: &str, hash: Option<&str>) -> Result<PathBuf> {
    let verify = |file: &Path| -> Result<()> {
        if let Some(expected) = hash {
            ensure!(checksum(file)? == expected, "File hash mismatch for {url}");
        }
        Ok(())
    };
    if !path.exists() {
        fs::create_dir_all(path.parent().context("Missing data directory")?)?;
        let temp = path.with_added_extension("part");
        eprintln!("Download {url}");
        let status = Command::new("curl")
            .args(["-fsSL", "--retry", "3", "--output"])
            .arg(&temp)
            .arg(url)
            .status()
            .context("Install curl")?;
        ensure!(status.success(), "Cannot download {url}");
        verify(&temp)?;
        fs::rename(&temp, path)?;
    } else {
        verify(path)?;
    }
    Ok(path.to_owned())
}

pub fn write_json(path: &Path, value: &impl serde::Serialize) -> Result<()> {
    let mut data = serde_json::to_vec_pretty(value)?;
    data.push(b'\n');
    Ok(fs::write(path, data)?)
}
