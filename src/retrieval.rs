use anyhow::{Result, ensure};

use crate::{
    chunks::Chunks, domain::Section, evaluation::Prediction, experiment::Experiment, search,
    vectors::Vector,
};

pub struct Index<'a> {
    sections: &'a [Section],
    chunks: &'a Chunks,
    flat: &'a [Vector],
    tree: &'a [Vector],
    without_headings: &'a [Vector],
    weight: f32,
}

pub struct Rankings {
    pub flat: Vec<String>,
    pub with_headings: Vec<String>,
    pub without_headings: Vec<String>,
}

impl<'a> Index<'a> {
    pub fn split(run: &'a Experiment, vectors: &'a [Vector]) -> Result<(Self, &'a [Vector])> {
        let chunks = &run.chunks;
        let count = chunks.flat.len() + 2 * chunks.tree.len() + run.questions.len();
        ensure!(
            vectors.len() == count,
            "The vector count differs from the text count"
        );
        let (flat, rest) = vectors.split_at(chunks.flat.len());
        let (tree, rest) = rest.split_at(chunks.tree.len());
        let (without_headings, queries) = rest.split_at(chunks.tree.len());
        let index = Self {
            sections: &run.sections,
            chunks,
            flat,
            tree,
            without_headings,
            weight: run.parent_weight,
        };
        Ok((index, queries))
    }

    pub fn rank(&self, query: &[f32]) -> Rankings {
        let tree = |vectors| {
            search::tree(
                self.sections,
                &self.chunks.tree,
                vectors,
                query,
                self.weight,
                10,
            )
        };
        Rankings {
            flat: search::flat(self.sections, &self.chunks.flat, self.flat, query, 10),
            with_headings: tree(self.tree),
            without_headings: tree(self.without_headings),
        }
    }
}

pub fn run(experiment: &Experiment, vectors: &[Vector]) -> Result<Vec<Prediction>> {
    let (index, queries) = Index::split(experiment, vectors)?;
    Ok(experiment
        .questions
        .iter()
        .zip(queries)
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
    use crate::experiment::Experiment;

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
        let mut experiment = Experiment {
            chunks: Chunks {
                flat: chunks(),
                tree: chunks(),
            },
            sections,
            questions: vec![Question {
                id: "test".into(),
                kind: "local".into(),
                question: "Example?".into(),
                gold: vec!["a".into()],
                evidence: vec![],
                parent: None,
                source: None,
            }],
            parent_weight: 0.9,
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
        experiment.questions[0].gold = vec!["b".into()];
        experiment.questions[0].kind = "cross-reference".into();
        let second = run(&experiment, &vectors).unwrap();
        assert_eq!(first[0].baseline, ["a", "b"]);
        assert_eq!(first[0].structured, ["b", "a"]);
        assert_eq!(first[0].without_headings, ["a", "b"]);
        assert_eq!(first[0].without_headings, second[0].without_headings);
        assert_eq!(first[0].baseline, second[0].baseline);
        assert_eq!(first[0].structured, second[0].structured);
    }
}
