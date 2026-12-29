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
    weight: f32,
}

impl<'a> Index<'a> {
    pub fn split(run: &'a Experiment, vectors: &'a [Vector]) -> Result<(Self, &'a [Vector])> {
        let chunks = &run.chunks;
        let count = chunks.flat.len() + chunks.tree.len() + run.questions.len();
        ensure!(
            vectors.len() == count,
            "The vector count differs from the text count"
        );
        let (flat, rest) = vectors.split_at(chunks.flat.len());
        let (tree, queries) = rest.split_at(chunks.tree.len());
        let index = Self {
            sections: &run.sections,
            chunks,
            flat,
            tree,
            weight: run.parent_weight,
        };
        Ok((index, queries))
    }

    pub fn rank(&self, query: &[f32]) -> (Vec<String>, Vec<String>) {
        let flat = search::flat(self.sections, &self.chunks.flat, self.flat, query, 10);
        let tree = search::tree(
            self.sections,
            &self.chunks.tree,
            self.tree,
            query,
            self.weight,
            10,
        );
        (flat, tree)
    }
}

pub fn run(experiment: &Experiment, vectors: &[Vector]) -> Result<Vec<Prediction>> {
    let (index, queries) = Index::split(experiment, vectors)?;
    Ok(experiment
        .questions
        .iter()
        .zip(queries)
        .map(|(question, query)| {
            let (baseline, structured) = index.rank(query);
            Prediction {
                id: question.id.clone(),
                kind: question.kind.clone(),
                gold: question.gold.clone(),
                baseline,
                structured,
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
        let vectors = [vec![1.0], vec![0.5], vec![0.5], vec![1.0], vec![1.0]];
        assert!(run(&experiment, &vectors[..4]).is_err());
        let first = run(&experiment, &vectors).unwrap();
        experiment.questions[0].gold = vec!["b".into()];
        experiment.questions[0].kind = "cross-reference".into();
        let second = run(&experiment, &vectors).unwrap();
        assert_eq!(first[0].baseline, ["a", "b"]);
        assert_eq!(first[0].structured, ["b", "a"]);
        assert_eq!(first[0].baseline, second[0].baseline);
        assert_eq!(first[0].structured, second[0].structured);
    }
}
