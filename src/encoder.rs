use anyhow::{Result, ensure};
use fastembed::{AutoDevicePolicy, TextEmbedding};

use crate::{
    model::EmbeddingModel,
    vectors::{Vector, dot},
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

    pub fn encode(&mut self, texts: &[String]) -> Result<Vec<Vector>> {
        let mut vectors = Vec::with_capacity(texts.len());
        for part in texts.chunks(32) {
            let batch = self.runtime.embed(part, Some(2))?;
            ensure!(batch.len() == part.len(), "Missing embeddings");
            for v in &batch {
                ensure!(v.len() == self.dimensions, "Incorrect vector size");
                ensure!((dot(v, v) - 1.0).abs() < 0.001, "Expected a unit vector");
            }
            vectors.extend(batch);
            if texts.len() > 32 {
                eprintln!("Encoded {} of {} texts.", vectors.len(), texts.len());
            }
        }
        Ok(vectors)
    }
}
