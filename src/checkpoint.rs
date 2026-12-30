use std::{fs, path::Path};

use anyhow::Result;

use crate::{
    model::EmbeddingModel,
    vectors::{self, Embeddings},
};

pub fn encode(
    dir: &Path,
    model: &dyn EmbeddingModel,
    texts: &[String],
    mut encode: impl FnMut(&[String]) -> Result<Embeddings>,
) -> Result<Embeddings> {
    fs::create_dir_all(dir)?;
    let mut output = Embeddings::default();
    for (index, batch) in texts.chunks(32).enumerate() {
        let path = dir.join(format!("{index}.bin"));
        let rows = vectors::read_or_build(&path, model, batch, || encode(batch))?;
        output.vectors.extend(rows.vectors);
        output.truncated.extend(rows.truncated);
        eprintln!("Ready: {} of {} texts.", output.vectors.len(), texts.len());
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::encode;
    use crate::model::{BgeM3, EmbeddingModel};
    use crate::vectors::Embeddings;
    use anyhow::Result;

    fn fake(texts: &[String]) -> Embeddings {
        let vectors = texts
            .iter()
            .map(|text| {
                let mut row = vec![0.0; BgeM3.dimensions()];
                row[text.parse::<usize>().unwrap()] = 1.0;
                row
            })
            .collect();
        Embeddings {
            vectors,
            truncated: vec![false; texts.len()],
        }
    }

    #[test]
    fn resume_and_replace_only_invalid_batches() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("batches");
        let mut texts: Vec<_> = (0..33).map(|i| i.to_string()).collect();
        let interrupted = encode(&path, &BgeM3, &texts, |batch| {
            anyhow::ensure!(batch.len() == 32, "Interrupted");
            Ok(fake(batch))
        });
        assert_eq!(interrupted.unwrap_err().to_string(), "Interrupted");

        let check = |texts: &[String], expected: &[String]| -> Result<()> {
            let mut calls = Vec::new();
            let rows = encode(&path, &BgeM3, texts, |batch| {
                calls.extend_from_slice(batch);
                Ok(fake(batch))
            })?;
            assert_eq!(calls, expected);
            assert_eq!(rows, fake(texts));
            Ok(())
        };
        check(&texts, &texts[32..])?;
        check(&texts, &[])?;
        texts[1] = "99".into();
        check(&texts, &texts[..32])?;
        std::fs::write(path.join("1.bin"), b"broken")?;
        check(&texts, &texts[32..])
    }
}
