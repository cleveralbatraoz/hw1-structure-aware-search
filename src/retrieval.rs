use anyhow::Result;

use crate::{
    chunks::Chunks,
    domain::Section,
    evaluation::Prediction,
    experiment::{Inputs, Run},
    search,
    vectors::Vector,
};

pub struct Index<'a> {
    sections: &'a [Section],
    chunks: &'a Chunks,
    vectors: Inputs<'a, Vector>,
    aggregation: search::Weights,
}

pub struct Rankings {
    pub flat: Vec<String>,
    pub with_headings: Vec<String>,
    pub without_headings: Vec<String>,
}

impl<'a> Index<'a> {
    pub fn new(run: &'a Run<'_>, vectors: &'a [Vector]) -> Result<Self> {
        Ok(Self {
            sections: run.sections,
            chunks: &run.chunks,
            vectors: run.split(vectors)?,
            aggregation: run.aggregation,
        })
    }

    pub fn rank(&self, query: &[f32]) -> Rankings {
        let tree = |vectors| {
            search::tree(
                self.sections,
                &self.chunks.tree,
                vectors,
                query,
                self.aggregation,
                10,
            )
        };
        Rankings {
            flat: search::flat(
                self.sections,
                &self.chunks.flat,
                self.vectors.flat,
                query,
                10,
            ),
            with_headings: tree(self.vectors.with_headings),
            without_headings: tree(self.vectors.without_headings),
        }
    }
}

pub fn run(experiment: &Run<'_>, vectors: &[Vector]) -> Result<Vec<Prediction>> {
    let index = Index::new(experiment, vectors)?;
    Ok(experiment
        .questions
        .iter()
        .zip(index.vectors.questions)
        .map(|(question, query)| {
            let ranks = index.rank(query);
            Prediction {
                id: question.id.clone(),
                kind: question.kind.clone(),
                gold: question.gold.clone(),
                baseline: ranks.flat,
                structured: ranks.with_headings,
                without_headings: ranks.without_headings,
            }
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::run;
    use crate::chunks::{Chunk, Chunks, Span};
    use crate::domain::Section;
    use crate::evaluation::Question;
    use crate::experiment::Run;

    #[test]
    fn keep_reference_labels_out_of_search() {
        let sections: Vec<_> = ["a", "b"]
            .into_iter()
            .map(|id| Section {
                section_id: id.into(),
                ..Default::default()
            })
            .collect();
        let chunks = || {
            sections
                .iter()
                .map(|s| Chunk {
                    text: s.section_id.clone(),
                    spans: vec![Span {
                        section_id: s.section_id.clone(),
                        start: 0,
                        words: 1,
                    }],
                    ..Default::default()
                })
                .collect()
        };
        let questions = [Question {
            id: "test".into(),
            kind: "local".into(),
            question: "Example?".into(),
            gold: vec!["a".into()],
            evidence: vec![],
            parent: None,
            source: None,
        }];
        let experiment = Run {
            corpus: "example",
            width: 1.try_into().unwrap(),
            chunks: Chunks {
                flat: chunks(),
                tree: chunks(),
            },
            sections: &sections,
            questions: &questions,
            aggregation: crate::search::Weights {
                upward: 0.9,
                downward: 0.2,
            },
        };
        let vectors = [
            vec![1.0],
            vec![0.5],
            vec![0.5],
            vec![1.0],
            vec![1.0],
            vec![0.1],
            vec![1.0],
        ];
        assert!(run(&experiment, &vectors[..6]).is_err());
        let first = run(&experiment, &vectors).unwrap();
        let mut changed = questions.clone();
        changed[0].gold = vec!["b".into()];
        changed[0].kind = "cross-reference".into();
        let experiment = Run {
            questions: &changed,
            ..experiment
        };
        let second = run(&experiment, &vectors).unwrap();
        assert_eq!(first[0].baseline, ["a", "b"]);
        assert_eq!(first[0].structured, ["b", "a"]);
        assert_eq!(first[0].without_headings, ["a", "b"]);
        assert_eq!(first[0].without_headings, second[0].without_headings);
        assert_eq!(first[0].baseline, second[0].baseline);
        assert_eq!(first[0].structured, second[0].structured);
    }
}
