use anyhow::{Result, ensure};
use fastembed::{AutoDevicePolicy, EmbeddingModel, TextEmbedding, TextInitOptions};

pub struct Encoder(TextEmbedding);

impl Encoder {
    pub fn load() -> Result<Self> {
        let options = TextInitOptions::new(EmbeddingModel::BGEM3)
            .with_cache_dir(crate::model::prepare()?)
            .with_max_length(8192)
            .with_intra_threads(4)
            .with_auto_device(AutoDevicePolicy::PreferCPU);
        Ok(Self(TextEmbedding::try_new(options)?))
    }

    pub fn encode(&mut self, texts: &[&str]) -> Result<Vec<Vec<f32>>> {
        let vectors = self.0.embed(texts, Some(2))?;
        ensure!(vectors.len() == texts.len(), "Missing embeddings");
        for v in &vectors {
            ensure!(v.len() == 1024, "Incorrect vector size");
            ensure!((dot(v, v) - 1.0).abs() < 0.001, "Expected a unit vector");
        }
        Ok(vectors)
    }
}

pub fn dot(a: &[f32], b: &[f32]) -> f32 {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}
