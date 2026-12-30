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
    pub sweep_words: Vec<NonZeroUsize>,
}

impl Settings {
    pub fn load() -> Result<Self> {
        Ok(toml::from_str(&fs::read_to_string("experiment.toml")?)?)
    }
}

pub struct Experiment {
    pub sections: Vec<Section>,
    pub chunks: Chunks,
    pub questions: Vec<Question>,
    pub parent_weight: f32,
}

pub struct Inputs<'a, T> {
    pub flat: &'a [T],
    pub with_headings: &'a [T],
    pub without_headings: &'a [T],
    pub questions: &'a [T],
}

impl Experiment {
    pub fn load(data: &Path) -> Result<Self> {
        Self::from_settings(data, &Settings::load()?)
    }

    pub fn from_settings(data: &Path, config: &Settings) -> Result<Self> {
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

    pub fn split<'a, T>(&self, values: &'a [T]) -> Result<Inputs<'a, T>> {
        let flat = self.chunks.flat.len();
        let tree = self.chunks.tree.len();
        ensure!(
            values.len() == flat + 2 * tree + self.questions.len(),
            "Incorrect input count"
        );
        let (flat, rest) = values.split_at(flat);
        let (with_headings, rest) = rest.split_at(tree);
        let (without_headings, questions) = rest.split_at(tree);
        Ok(Inputs {
            flat,
            with_headings,
            without_headings,
            questions,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Experiment;
    use crate::{
        chunks,
        domain::{Block, Section},
        evaluation::Question,
        model::MultilingualE5Small,
    };

    #[test]
    fn keep_the_same_text_and_query_for_both_tree_methods() {
        let sections: Vec<_> = ["one", "two"]
            .into_iter()
            .map(|word| Section {
                section_id: word.into(),
                title: "Title".into(),
                blocks: vec![Block {
                    text: word.into(),
                    ..Default::default()
                }],
                ..Default::default()
            })
            .collect();
        let run = Experiment {
            chunks: chunks::build(&sections, 2.try_into().unwrap()),
            sections,
            questions: vec![Question {
                id: "1".into(),
                kind: "local".into(),
                question: "Which?".into(),
                gold: vec!["one".into()],
                evidence: vec![],
                source: None,
                parent: None,
            }],
            parent_weight: 0.9,
        };
        let texts = run.texts(&MultilingualE5Small);
        let parts = run.split(&texts).unwrap();
        assert_eq!(parts.flat, ["passage: one two"]);
        assert_eq!(parts.without_headings, ["passage: one", "passage: two"]);
        assert_eq!(
            parts.with_headings,
            ["passage: Title\none", "passage: Title\ntwo"]
        );
        assert_eq!(parts.questions, ["query: Which?"]);
    }
}
