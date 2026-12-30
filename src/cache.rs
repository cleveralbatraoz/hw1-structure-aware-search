use std::path::Path;

use anyhow::{Context, Result};

use crate::{
    experiment::Run,
    model::EmbeddingModel,
    vectors::{self, Embeddings},
};

pub struct Cache<'a> {
    data: &'a Path,
    model: &'a dyn EmbeddingModel,
    #[cfg(feature = "model")]
    encoder: Option<crate::encoder::Encoder>,
    #[cfg(feature = "model")]
    questions: Option<(Vec<String>, Embeddings)>,
}

impl<'a> Cache<'a> {
    pub fn new(data: &'a Path, model: &'a dyn EmbeddingModel) -> Self {
        Self {
            data,
            model,
            #[cfg(feature = "model")]
            encoder: None,
            #[cfg(feature = "model")]
            questions: None,
        }
    }

    pub fn get(&mut self, run: &Run<'_>) -> Result<Embeddings> {
        let path = self.model.vector_path(self.data, run.corpus, run.width);
        let texts = run.texts(self.model);
        eprintln!("Check {}", path.display());
        #[cfg(not(feature = "model"))]
        {
            vectors::read(&path, self.model, &texts).with_context(|| {
                format!(
                    "Run git lfs pull or enable the model feature to build {}",
                    path.display()
                )
            })
        }
        #[cfg(feature = "model")]
        {
            let start = texts.len() - run.questions.len();
            let (passages, questions) = texts.split_at(start);
            let saved = self.questions.as_ref().is_some_and(|(q, _)| q == questions);
            let rows = vectors::read_or_build(&path, self.model, &texts, || {
                let mut rows = self.build(run.corpus, &run.width.to_string(), passages)?;
                let queries = match &self.questions {
                    Some((_, cached)) if saved => cached,
                    _ => &self.build(run.corpus, "questions", questions)?,
                };
                rows.vectors.extend_from_slice(&queries.vectors);
                rows.truncated.extend_from_slice(&queries.truncated);
                Ok(rows)
            })?;
            if !saved {
                self.questions = Some((
                    questions.to_vec(),
                    Embeddings {
                        vectors: rows.vectors[start..].to_vec(),
                        truncated: rows.truncated[start..].to_vec(),
                    },
                ));
            }
            Ok(rows)
        }
    }

    #[cfg(feature = "model")]
    fn build(&mut self, corpus: &str, name: &str, texts: &[String]) -> Result<Embeddings> {
        let dir = self
            .data
            .join("checkpoints")
            .join(corpus)
            .join(self.model.id())
            .join(name);
        eprintln!(
            "Build vectors for {corpus} with {} ({name}).",
            self.model.id()
        );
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
