use std::{
    num::NonZeroUsize,
    path::{Path, PathBuf},
};

use anyhow::{Result, ensure};

pub trait EmbeddingModel: Sync {
    fn id(&self) -> &'static str;
    fn label(&self) -> &'static str;
    fn manifest(&self) -> &'static str;
    fn dimensions(&self) -> usize;
    fn passage(&self, text: &str) -> String;
    fn query(&self, text: &str) -> String;

    #[cfg(feature = "model")]
    fn options(&self) -> fastembed::TextInitOptions;

    fn vector_path(&self, data: &Path, corpus: &str, width: NonZeroUsize) -> PathBuf {
        data.join("vectors")
            .join(corpus)
            .join(self.id())
            .join(format!("{width}.bin"))
    }
}

pub struct BgeM3;
pub struct MultilingualE5Small;

pub const MODELS: [&dyn EmbeddingModel; 2] = [&BgeM3, &MultilingualE5Small];

pub fn select(names: &[String]) -> Result<Vec<&'static dyn EmbeddingModel>> {
    for name in names {
        ensure!(
            MODELS.iter().any(|m| m.id() == name),
            "Unknown model {name}"
        );
    }
    Ok(MODELS
        .into_iter()
        .filter(|model| names.is_empty() || names.iter().any(|n| n == model.id()))
        .collect())
}

impl EmbeddingModel for BgeM3 {
    fn label(&self) -> &'static str {
        "BGE-M3"
    }

    fn id(&self) -> &'static str {
        "bge-m3"
    }

    fn manifest(&self) -> &'static str {
        include_str!("../data/models/bge-m3.toml")
    }

    fn dimensions(&self) -> usize {
        1024
    }

    fn passage(&self, text: &str) -> String {
        text.to_owned()
    }

    fn query(&self, text: &str) -> String {
        text.to_owned()
    }

    #[cfg(feature = "model")]
    fn options(&self) -> fastembed::TextInitOptions {
        fastembed::TextInitOptions::new(fastembed::EmbeddingModel::BGEM3).with_max_length(8192)
    }
}

impl EmbeddingModel for MultilingualE5Small {
    fn label(&self) -> &'static str {
        "E5 Small"
    }

    fn id(&self) -> &'static str {
        "multilingual-e5-small"
    }

    fn manifest(&self) -> &'static str {
        include_str!("../data/models/multilingual-e5-small.toml")
    }

    fn dimensions(&self) -> usize {
        384
    }

    fn passage(&self, text: &str) -> String {
        format!("passage: {text}")
    }

    fn query(&self, text: &str) -> String {
        format!("query: {text}")
    }

    #[cfg(feature = "model")]
    fn options(&self) -> fastembed::TextInitOptions {
        fastembed::TextInitOptions::new(fastembed::EmbeddingModel::MultilingualE5Small)
            .with_max_length(512)
    }
}

#[cfg(test)]
mod tests {
    use super::{BgeM3, EmbeddingModel, MODELS, MultilingualE5Small, select};

    #[test]
    fn select_only_known_models() {
        assert_eq!(select(&[]).unwrap().len(), MODELS.len());
        for model in MODELS {
            let selected = select(&[model.id().into()]).unwrap();
            assert_eq!(selected.len(), 1);
            assert_eq!(selected[0].id(), model.id());
        }
        assert!(select(&["unknown".into()]).is_err());
    }

    #[test]
    fn use_each_models_input_format() {
        let path = "Classes > Unions\nText";
        assert_eq!(BgeM3.query("Question"), "Question");
        assert_eq!(BgeM3.passage(path), path);
        assert_eq!(MultilingualE5Small.query("Question"), "query: Question");
        assert_eq!(
            MultilingualE5Small.passage(path),
            "passage: Classes > Unions\nText"
        );
    }
}
