use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::{collections::BTreeSet, fs, num::NonZeroUsize, path::Path};

use crate::{chunks, corpus, dataset, evaluation};
use crate::{
    chunks::Chunks, domain::Section, evaluation::Question, model::EmbeddingModel, search::Weights,
};

#[derive(Deserialize)]
pub struct Corpus {
    pub id: String,
    pub chapters: Vec<usize>,
}

#[derive(Deserialize)]
pub struct Settings {
    pub corpora: Vec<Corpus>,
    pub words_per_chunk: Vec<NonZeroUsize>,
    pub aggregation: Weights,
}

impl Settings {
    pub fn load() -> Result<Self> {
        Self::parse(&fs::read_to_string("experiment.toml")?)
    }

    fn parse(text: &str) -> Result<Self> {
        let config: Self = toml::from_str(text)?;
        ensure!(!config.corpora.is_empty(), "Specify at least one corpus");
        let mut ids = BTreeSet::new();
        for corpus in &config.corpora {
            let id = &corpus.id;
            ensure!(id != "mean", "The mean report uses this ID");
            ensure!(
                !id.is_empty()
                    && id
                        .bytes()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-'),
                "Invalid corpus ID {id}"
            );
            ensure!(ids.insert(id), "Duplicate corpus ID {id}");
            ensure!(!corpus.chapters.is_empty(), "Select chapters for {id}");
        }
        let sizes = &config.words_per_chunk;
        ensure!(!sizes.is_empty(), "Specify at least one chunk size");
        ensure!(
            sizes.iter().collect::<BTreeSet<_>>().len() == sizes.len(),
            "Each chunk size must be unique"
        );
        let Weights { upward, downward } = config.aggregation;
        ensure!((0.0..=1.0).contains(&upward), "Invalid upward weight");
        ensure!((0.0..=1.0).contains(&downward), "Invalid downward weight");
        Ok(config)
    }
}

pub struct Experiment {
    pub id: String,
    pub sections: Vec<Section>,
    pub questions: Vec<Question>,
    sizes: Vec<NonZeroUsize>,
    aggregation: Weights,
}

pub struct Run<'a> {
    pub corpus: &'a str,
    pub sections: &'a [Section],
    pub questions: &'a [Question],
    pub width: NonZeroUsize,
    pub chunks: Chunks,
    pub aggregation: Weights,
}

pub struct Inputs<'a, T> {
    pub flat: &'a [T],
    pub with_headings: &'a [T],
    pub without_headings: &'a [T],
    pub questions: &'a [T],
}

impl Experiment {
    pub fn load_all(data: &Path) -> Result<Vec<Self>> {
        let settings = Settings::load()?;
        settings
            .corpora
            .into_iter()
            .map(|corpus| {
                let sections = corpus::build(data, &corpus.chapters)?;
                let questions = dataset::load(&data.join("questions").join(&corpus.id))?;
                evaluation::validate(&questions, &sections)
                    .with_context(|| format!("Check questions for {}", corpus.id))?;
                Ok(Self {
                    id: corpus.id,
                    sections,
                    questions,
                    sizes: settings.words_per_chunk.clone(),
                    aggregation: settings.aggregation,
                })
            })
            .collect()
    }

    pub fn runs(&self) -> impl Iterator<Item = Run<'_>> {
        self.sizes.iter().map(|&width| Run {
            corpus: &self.id,
            sections: &self.sections,
            questions: &self.questions,
            width,
            chunks: chunks::build(&self.sections, width),
            aggregation: self.aggregation,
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
    use super::{Experiment, Settings, Weights};
    use crate::{
        domain::{Block, Section},
        evaluation::Question,
        model::MODELS,
    };

    #[test]
    fn require_valid_weights_for_both_passes() {
        let parse = |weights: &str| {
            Settings::parse(&format!(
                "corpora = [{{id='a', chapters=[1]}}]\nwords_per_chunk = [96]\naggregation = {{{weights}}}"
            ))
        };
        assert!(parse("upward=0.9, downward=0.2").is_ok());
        assert!(parse("upward=0.9").is_err());
        assert!(parse("upward=-0.1, downward=0.2").is_err());
        assert!(parse("upward=0.9, downward=1.1").is_err());
        assert!(parse("upward=0.9, downward=nan").is_err());
    }

    #[test]
    fn require_distinct_positive_chunk_sizes() {
        let parse = |sizes: &str| {
            Settings::parse(&format!(
                "corpora = [{{id='test', chapters=[1]}}]\naggregation = {{upward=0.9, downward=0.2}}\nwords_per_chunk = [{sizes}]"
            ))
        };
        for sizes in ["", "0", "1, 1", "3, 0", "3, -1"] {
            assert!(parse(sizes).is_err());
        }
        assert!(parse("7, 11").is_ok());
    }

    #[test]
    fn keep_corpus_directories_distinct() {
        let parse = |corpora: &str| {
            Settings::parse(&format!(
                "corpora = [{corpora}]\naggregation = {{upward=0.9, downward=0.2}}\nwords_per_chunk = [1]"
            ))
        };
        let entry = "{id='a', chapters=[1]}";
        assert!(parse(entry).is_ok());
        assert!(parse("").is_err());
        assert!(parse(&format!("{entry}, {entry}")).is_err());
        assert!(parse("{id='../x', chapters=[1]}").is_err());
        assert!(parse("{id='mean', chapters=[1]}").is_err());
        assert!(parse("{id='a', chapters=[]}").is_err());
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
            id: "example".into(),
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
            sizes: vec![2.try_into().unwrap()],
            aggregation: Weights {
                upward: 0.9,
                downward: 0.2,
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
