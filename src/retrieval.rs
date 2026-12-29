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
