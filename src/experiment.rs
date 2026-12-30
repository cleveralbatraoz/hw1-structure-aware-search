use anyhow::{Result, ensure};
use serde::Deserialize;
use std::{fs, num::NonZeroUsize, path::Path};

use crate::{chunks, corpus, dataset, evaluation};
use crate::{chunks::Chunks, domain::Section, evaluation::Question, model::EmbeddingModel};

#[derive(Deserialize)]
pub struct Settings {
    pub chapters: Vec<usize>,
    pub words_per_chunk: NonZeroUsize,
    pub parent_weight: f32,
}

pub struct Experiment {
    pub sections: Vec<Section>,
    pub chunks: Chunks,
    pub questions: Vec<Question>,
    pub parent_weight: f32,
}

impl Experiment {
    pub fn load(data: &Path) -> Result<Self> {
        let config: Settings = toml::from_str(&fs::read_to_string("experiment.toml")?)?;
        ensure!(
            (0.0..=1.0).contains(&config.parent_weight),
            "Invalid parent weight"
        );
        let sections = corpus::build(data, &config.chapters)?;
        let questions = dataset::load(&data.join("questions"))?;
        evaluation::validate(&questions, &sections)?;
        let chunks = chunks::build(&sections, config.words_per_chunk);
        Ok(Self {
            sections,
            chunks,
            questions,
            parent_weight: config.parent_weight,
        })
    }

    pub fn texts(&self, model: &dyn EmbeddingModel) -> Vec<String> {
        self.chunks
            .flat
            .iter()
            .chain(&self.chunks.tree)
            .map(|c| c.text.as_str())
            .chain(self.chunks.tree.iter().map(|c| c.body()))
            .map(|text| model.passage(text))
            .chain(self.questions.iter().map(|q| model.query(&q.question)))
            .collect()
    }
}
