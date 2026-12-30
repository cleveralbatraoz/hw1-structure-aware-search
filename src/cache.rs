use std::{num::NonZeroUsize, path::Path};

use anyhow::{Context, Result};

use crate::{
    experiment::Experiment,
    model::EmbeddingModel,
    vectors::{self, Embeddings},
};

pub struct Cache<'a> {
    data: &'a Path,
    model: &'a dyn EmbeddingModel,
    #[cfg(feature = "model")]
    encoder: Option<crate::encoder::Encoder>,
}

impl<'a> Cache<'a> {
    pub fn new(data: &'a Path, model: &'a dyn EmbeddingModel) -> Self {
        Self {
            data,
            model,
            #[cfg(feature = "model")]
            encoder: None,
        }
    }

    pub fn get(
        &mut self,
        run: &Experiment,
        width: NonZeroUsize,
        reference: Option<&Embeddings>,
    ) -> Result<Embeddings> {
        let path = self.model.vector_path(self.data, width);
        let texts = run.texts(self.model);
        eprintln!("Check {}", path.display());
        #[cfg(not(feature = "model"))]
        {
            let _ = reference;
            vectors::read(&path, self.model, &texts).with_context(|| {
                format!(
                    "Run git lfs pull or enable the model feature to build {}",
                    path.display()
                )
            })
        }
        #[cfg(feature = "model")]
        {
            vectors::read_or_build(&path, self.model, &texts, || {
                let n = reference.map_or(0, |_| run.questions.len());
                let mut rows = self.build(width, &texts[..texts.len() - n])?;
                if let Some(saved) = reference {
                    let start = saved
                        .vectors
                        .len()
                        .checked_sub(n)
                        .context("Missing question vectors")?;
                    rows.vectors.extend_from_slice(&saved.vectors[start..]);
                    rows.truncated.extend_from_slice(&saved.truncated[start..]);
                }
                Ok(rows)
            })
        }
    }

    #[cfg(feature = "model")]
    fn build(&mut self, width: NonZeroUsize, texts: &[String]) -> Result<Embeddings> {
        let dir = self
            .data
            .join("checkpoints")
            .join(self.model.id())
            .join(width.to_string());
        eprintln!("Build vectors for {} at {width} words.", self.model.id());
        crate::checkpoint::encode(&dir, self.model, texts, |batch| {
            if self.encoder.is_none() {
                self.encoder = Some(crate::encoder::Encoder::load(self.model)?);
            }
            self.encoder
                .as_mut()
                .context("Missing encoder")?
                .batch(batch)
        })
    }
}
