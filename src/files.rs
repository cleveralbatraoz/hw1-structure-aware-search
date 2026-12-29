use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use tempfile::{NamedTempFile, TempPath};
use ureq::{Agent, Error};

pub fn checksum(path: &Path) -> Result<String> {
    let mut sha = Sha256::new();
    io::copy(&mut File::open(path)?, &mut sha)?;
    Ok(format!("{:x}", sha.finalize()))
}

fn retryable(error: &Error) -> bool {
    matches!(
        error,
        Error::StatusCode(408 | 429 | 500..=599)
            | Error::ConnectionFailed
            | Error::HostNotFound
            | Error::Timeout(_)
            | Error::Io(_)
    )
}

fn download(agent: &Agent, dir: &Path, url: &str) -> Result<TempPath, Error> {
    let mut response = agent.get(url).call()?;
    if response.status() != 200 {
        return Err(Error::StatusCode(response.status().as_u16()));
    }
    let mut file = NamedTempFile::new_in(dir)?;
    io::copy(&mut response.body_mut().as_reader(), &mut file)?;
    Ok(file.into_temp_path())
}

fn request(dir: &Path, url: &str) -> Result<TempPath, Error> {
    let agent = Agent::config_builder()
        .https_only(true)
        .timeout_connect(Some(Duration::from_secs(30)))
        .timeout_per_read(Some(Duration::from_secs(90)))
        .build()
        .into();
    for delay in [1, 2, 4] {
        match download(&agent, dir, url) {
            Err(e) if retryable(&e) => thread::sleep(Duration::from_secs(delay)),
            result => return result,
        }
    }
    download(&agent, dir, url)
}

pub fn fetch(path: &Path, url: &str, hash: Option<&str>) -> Result<PathBuf> {
    let verify = |file: &Path| -> Result<()> {
        if let Some(expected) = hash {
            ensure!(checksum(file)? == expected, "File hash mismatch for {url}");
        }
        Ok(())
    };
    if path.try_exists()? {
        verify(path)?;
    } else {
        let dir = path.parent().context("Missing data directory")?;
        fs::create_dir_all(dir)?;
        eprintln!("Download {url}");
        let temp = request(dir, url).with_context(|| format!("Cannot download {url}"))?;
        verify(&temp)?;
        match temp.persist_noclobber(path) {
            Ok(()) => (),
            Err(e) if e.error.kind() == io::ErrorKind::AlreadyExists => verify(path)?,
            Err(e) => return Err(e.into()),
        }
    }
    Ok(path.to_owned())
}

pub fn write_json(path: &Path, value: &impl serde::Serialize) -> Result<()> {
    let mut data = serde_json::to_vec_pretty(value)?;
    data.push(b'\n');
    Ok(fs::write(path, data)?)
}

#[cfg(test)]
mod tests {
    use super::{Error, retryable};

    #[test]
    fn retry_only_temporary_http_errors() {
        for code in [408, 429, 500, 503] {
            assert!(retryable(&Error::StatusCode(code)));
        }
        for code in [206, 403, 404] {
            assert!(!retryable(&Error::StatusCode(code)));
        }
    }
}
