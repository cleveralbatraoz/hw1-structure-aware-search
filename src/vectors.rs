use std::{fs, io::Write, path::Path};

use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use tempfile::NamedTempFile;

use crate::model::EmbeddingModel;

pub type Vector = Vec<f32>;

#[derive(Debug, Default, PartialEq)]
pub struct Embeddings {
    pub vectors: Vec<Vector>,
    pub truncated: Vec<bool>,
}

pub fn dot(a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn fingerprint(model: &dyn EmbeddingModel, texts: &[String]) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(model.manifest());
    for text in texts {
        hash.update((text.len() as u64).to_le_bytes());
        hash.update(text);
    }
    hash.finalize().into()
}

fn decode(bytes: &[u8], width: usize) -> Vec<Vector> {
    bytes
        .chunks_exact(width)
        .map(|row| {
            row.chunks_exact(4)
                .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
                .collect()
        })
        .collect()
}

fn valid(vectors: &[Vector], dimensions: usize) -> bool {
    vectors
        .iter()
        .all(|v| v.len() == dimensions && (dot(v, v) - 1.).abs() < 0.001)
}

pub fn read(path: &Path, model: &dyn EmbeddingModel, texts: &[String]) -> Result<Embeddings> {
    let width = 4 * model.dimensions();
    let bytes = fs::read(path).with_context(|| format!("Cannot read {}", path.display()))?;
    if bytes.starts_with(b"version https://git-lfs.github.com/spec/") {
        return Err(std::io::Error::other("Run `git lfs pull` to get the vector files").into());
    }
    ensure!(
        bytes.len() == 64 + texts.len() * (width + 1),
        "Check {}. Run `git lfs pull`.",
        path.display()
    );
    let (data, checksum) = bytes.split_at(bytes.len() - 32);
    ensure!(
        Sha256::digest(data)[..] == *checksum,
        "Invalid vector file checksum"
    );
    ensure!(
        data[..32] == fingerprint(model, texts),
        "The model or text changed"
    );
    let (flags, payload) = data[32..].split_at(texts.len());
    ensure!(
        flags.iter().all(|flag| *flag <= 1),
        "Invalid token limit data"
    );
    let vectors = decode(payload, width);
    ensure!(valid(&vectors, model.dimensions()), "Invalid vector");
    Ok(Embeddings {
        vectors,
        truncated: flags.iter().map(|&flag| flag == 1).collect(),
    })
}

pub fn write(
    path: &Path,
    model: &dyn EmbeddingModel,
    texts: &[String],
    rows: &Embeddings,
) -> Result<()> {
    ensure!(
        rows.vectors.len() == texts.len()
            && rows.truncated.len() == texts.len()
            && valid(&rows.vectors, model.dimensions()),
        "Invalid vectors"
    );
    let mut bytes = fingerprint(model, texts).to_vec();
    bytes.extend(rows.truncated.iter().map(|&value| u8::from(value)));
    for value in rows.vectors.iter().flatten() {
        bytes.extend(value.to_le_bytes());
    }
    let dir = path.parent().context("Missing vector directory")?;
    fs::create_dir_all(dir)?;
    let mut file = NamedTempFile::new_in(dir)?;
    file.write_all(&bytes)?;
    file.write_all(&Sha256::digest(&bytes))?;
    file.as_file().sync_all()?;
    file.persist(path)?;
    Ok(())
}

#[cfg(any(feature = "model", test))]
pub(crate) fn read_or_build(
    path: &Path,
    model: &dyn EmbeddingModel,
    texts: &[String],
    build: impl FnOnce() -> Result<Embeddings>,
) -> Result<Embeddings> {
    match read(path, model, texts) {
        Ok(rows) => return Ok(rows),
        Err(error)
            if error
                .downcast_ref::<std::io::Error>()
                .is_some_and(|e| e.kind() != std::io::ErrorKind::NotFound) =>
        {
            return Err(error);
        }
        Err(_) => {}
    }
    let rows = build()?;
    write(path, model, texts, &rows)?;
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::{Embeddings, read, write};
    use crate::model::{BgeM3, MultilingualE5Small};
    use std::fs;

    #[test]
    fn reject_an_incompatible_vector_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vectors.bin");
        let mut row = vec![0.0; 1024];
        row[2] = 1.0;
        let input = Embeddings {
            vectors: vec![row],
            truncated: vec![true],
        };
        let texts = ["one".to_owned()];
        write(&path, &BgeM3, &texts, &input).unwrap();
        let saved = read(&path, &BgeM3, &texts).unwrap();
        assert_eq!(saved.vectors, input.vectors);
        assert_eq!(saved.truncated, input.truncated);
        assert!(read(&path, &BgeM3, &["two".into()]).is_err());
        assert!(read(&path, &BgeM3, &[]).is_err());
        assert!(read(&path, &MultilingualE5Small, &texts).is_err());
        assert!(write(&path, &MultilingualE5Small, &texts, &input).is_err());
        let mut bytes = fs::read(&path).unwrap();
        bytes[33] ^= 1;
        fs::write(&path, bytes).unwrap();
        assert!(read(&path, &BgeM3, &texts).is_err());
    }
}
