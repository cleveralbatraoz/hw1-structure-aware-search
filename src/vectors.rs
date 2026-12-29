use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

use crate::model::MANIFEST;

pub type Vector = Vec<f32>;
const DIM: usize = 1024;

pub fn dot(a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn fingerprint(texts: &[&str]) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(MANIFEST);
    for text in texts {
        hash.update((text.len() as u64).to_le_bytes());
        hash.update(text);
    }
    hash.finalize().into()
}

pub fn read(path: &Path, texts: &[&str]) -> Result<Vec<Vector>> {
    let bytes = fs::read(path).context("Run `git lfs pull` to get the vectors")?;
    ensure!(
        bytes.len() == 32 + texts.len() * 4 * DIM,
        "Check the vector file. Run `git lfs install --local` and `git lfs pull`."
    );
    ensure!(
        bytes[..32] == fingerprint(texts),
        "The model or text changed. Build the vectors again."
    );
    let vectors: Vec<Vector> = bytes[32..]
        .chunks_exact(4 * DIM)
        .map(|row| {
            row.chunks_exact(4)
                .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
                .collect()
        })
        .collect();
    ensure!(
        vectors.iter().all(|v| (dot(v, v) - 1.).abs() < 0.001),
        "Invalid vector"
    );
    Ok(vectors)
}

pub fn write(path: &Path, texts: &[&str], vectors: &[Vector]) -> Result<()> {
    ensure!(
        vectors.len() == texts.len() && vectors.iter().all(|v| v.len() == DIM),
        "Invalid vector count or size"
    );
    let mut bytes = fingerprint(texts).to_vec();
    for value in vectors.iter().flatten() {
        bytes.extend(value.to_le_bytes());
    }
    fs::write(path, bytes)?;
    Ok(())
}

#[cfg(feature = "model")]
pub fn compute(texts: &[&str]) -> Result<Vec<Vector>> {
    let mut encoder = crate::encoder::Encoder::load()?;
    let mut vectors = Vec::with_capacity(texts.len());
    for part in texts.chunks(32) {
        vectors.extend(encoder.encode(part)?);
        eprintln!("Encoded {} of {} texts.", vectors.len(), texts.len());
    }
    Ok(vectors)
}

#[cfg(test)]
mod tests {
    use super::{read, write};
    use std::fs;

    #[test]
    fn reject_an_incompatible_vector_file() {
        let path = std::env::temp_dir().join(format!("section-search-{}.bin", std::process::id()));
        let mut row = vec![0.0; 1024];
        row[2] = 1.0;
        let input = vec![row];
        write(&path, &["one"], &input).unwrap();
        assert_eq!(read(&path, &["one"]).unwrap(), input);
        assert!(read(&path, &["two"]).is_err());
        assert!(read(&path, &["one", "two"]).is_err());
        fs::remove_file(path).unwrap();
    }
}
