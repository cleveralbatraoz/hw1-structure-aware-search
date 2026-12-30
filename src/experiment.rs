use anyhow::{Result, ensure};
use serde::Deserialize;
use std::{collections::BTreeSet, fs, num::NonZeroUsize, path::Path};

use crate::{chunks, corpus, dataset, evaluation};
use crate::{chunks::Chunks, domain::Section, evaluation::Question, model::EmbeddingModel};

#[derive(Deserialize)]
pub struct Settings {
    pub chapters: Vec<usize>,
    pub words_per_chunk: Vec<NonZeroUsize>,
    pub parent_weight: f32,
}

impl Settings {
    pub fn load() -> Result<Self> {
        Self::parse(&fs::read_to_string("experiment.toml")?)
    }

    fn parse(text: &str) -> Result<Self> {
        let config: Self = toml::from_str(text)?;
        let sizes = &config.words_per_chunk;
        ensure!(!sizes.is_empty(), "Specify at least one chunk size");
        ensure!(
            sizes.iter().collect::<BTreeSet<_>>().len() == sizes.len(),
            "Each chunk size must be unique"
        );
        ensure!(
            (0.0..=1.0).contains(&config.parent_weight),
            "Invalid parent weight"
        );
        Ok(config)
    }
}

pub struct Experiment {
    pub sections: Vec<Section>,
    pub questions: Vec<Question>,
    settings: Settings,
}

pub struct Run<'a> {
    pub sections: &'a [Section],
    pub questions: &'a [Question],
    pub width: NonZeroUsize,
    pub chunks: Chunks,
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
        let settings = Settings::load()?;
        let sections = corpus::build(data, &settings.chapters)?;
        let questions = dataset::load(&data.join("questions"))?;
        evaluation::validate(&questions, &sections)?;
        Ok(Self {
            sections,
            questions,
            settings,
        })
    }

    pub fn runs(&self) -> impl Iterator<Item = Run<'_>> {
        self.settings.words_per_chunk.iter().map(|&width| Run {
            sections: &self.sections,
            questions: &self.questions,
            width,
            chunks: chunks::build(&self.sections, width),
            parent_weight: self.settings.parent_weight,
        })
    }
}

impl Run<'_> {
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
    use super::{Experiment, Settings};
    use crate::{
        domain::{Block, Section},
        evaluation::Question,
        model::MODELS,
    };

    #[test]
    fn require_distinct_positive_chunk_sizes() {
        let parse = |sizes: &str| {
            Settings::parse(&format!(
                "chapters = [1]\nparent_weight = 0.9\nwords_per_chunk = [{sizes}]"
            ))
        };
        for sizes in ["", "0", "1, 1", "3, 0", "3, -1"] {
            assert!(parse(sizes).is_err());
        }
        assert!(parse("7, 11").is_ok());
    }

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
        let experiment = Experiment {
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
            settings: Settings {
                chapters: vec![1],
                words_per_chunk: vec![2.try_into().unwrap()],
                parent_weight: 0.9,
            },
        };
        let run = experiment.runs().next().unwrap();
        for model in MODELS {
            let texts = run.texts(model);
            let parts = run.split(&texts).unwrap();
            assert_eq!(parts.flat, [model.passage("one two")]);
            assert_eq!(
                parts.without_headings,
                [model.passage("one"), model.passage("two")]
            );
            assert_eq!(
                parts.with_headings,
                [model.passage("Title\none"), model.passage("Title\ntwo")]
            );
            assert_eq!(parts.questions, [model.query("Which?")]);
        }
    }
}
