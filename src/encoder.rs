use anyhow::{Result, ensure};
use fastembed::{AutoDevicePolicy, TextEmbedding};

use crate::{
    model::EmbeddingModel,
    vectors::{Embeddings, Vector, dot},
};

pub struct Encoder {
    runtime: TextEmbedding,
    dimensions: usize,
}

impl Encoder {
    pub fn load(model: &dyn EmbeddingModel) -> Result<Self> {
        let options = model
            .options()
            .with_cache_dir(crate::snapshot::prepare(model.manifest())?)
            .with_intra_threads(4)
            .with_auto_device(AutoDevicePolicy::PreferCPU);
        Ok(Self {
            runtime: TextEmbedding::try_new(options)?,
            dimensions: model.dimensions(),
        })
    }

    pub fn truncation(&self, texts: &[String]) -> Result<Vec<bool>> {
        let tokenizer = &self.runtime.tokenizer;
        let Some(limit) = tokenizer.get_truncation() else {
            return Ok(vec![false; texts.len()]);
        };
        let mut options = tokenizers::EncodeOptions::default();
        options.truncation = tokenizers::Override::Off;
        options.padding = tokenizers::Override::Off;
        let tokens = tokenizer
            .encode(texts.to_vec(), &options)
            .wait()
            .map_err(anyhow::Error::from_boxed)?;
        Ok(tokens.iter().map(|t| t.len() > limit.max_length).collect())
    }

    pub fn batch(&mut self, texts: &[String]) -> Result<Embeddings> {
        Ok(Embeddings {
            truncated: self.truncation(texts)?,
            vectors: self.encode(texts)?,
        })
    }

    pub fn encode(&mut self, texts: &[String]) -> Result<Vec<Vector>> {
        let vectors = self.runtime.embed(texts, Some(2))?;
        ensure!(vectors.len() == texts.len(), "Missing embeddings");
        for v in &vectors {
            ensure!(v.len() == self.dimensions, "Incorrect vector size");
            ensure!((dot(v, v) - 1.0).abs() < 0.001, "Expected a unit vector");
        }
        Ok(vectors)
    }
}
