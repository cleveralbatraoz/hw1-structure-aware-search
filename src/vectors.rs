use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

use crate::model::EmbeddingModel;

pub type Vector = Vec<f32>;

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

pub fn read(path: &Path, model: &dyn EmbeddingModel, texts: &[String]) -> Result<Vec<Vector>> {
    let width = 4 * model.dimensions();
    let bytes = fs::read(path).context("Run `git lfs pull` to get the vectors")?;
    ensure!(
        bytes.len() == 32 + texts.len() * width,
        "Check the vector file. Run `git lfs install --local` and `git lfs pull`."
    );
    ensure!(
        bytes[..32] == fingerprint(model, texts),
        "The model or text changed. Build the vectors again."
    );
    let vectors: Vec<Vector> = bytes[32..]
        .chunks_exact(width)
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

pub fn write(
    path: &Path,
    model: &dyn EmbeddingModel,
    texts: &[String],
    vectors: &[Vector],
) -> Result<()> {
    ensure!(
        vectors.len() == texts.len() && vectors.iter().all(|v| v.len() == model.dimensions()),
        "Invalid vector count or size"
    );
    let mut bytes = fingerprint(model, texts).to_vec();
    for value in vectors.iter().flatten() {
        bytes.extend(value.to_le_bytes());
    }
    fs::write(path, bytes)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{read, write};
    use crate::model::{BgeM3, MultilingualE5Small};

    #[test]
    fn reject_an_incompatible_vector_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vectors.bin");
        let mut row = vec![0.0; 1024];
        row[2] = 1.0;
        let input = vec![row];
        let texts = ["one".to_owned()];
        write(&path, &BgeM3, &texts, &input).unwrap();
        assert_eq!(read(&path, &BgeM3, &texts).unwrap(), input);
        assert!(read(&path, &BgeM3, &["two".into()]).is_err());
        assert!(read(&path, &BgeM3, &[]).is_err());
        assert!(read(&path, &MultilingualE5Small, &texts).is_err());
        assert!(write(&path, &MultilingualE5Small, &texts, &input).is_err());
    }
}
