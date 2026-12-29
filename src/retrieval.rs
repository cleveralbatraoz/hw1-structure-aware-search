use anyhow::{Result, ensure};

use crate::{evaluation::Prediction, experiment::Experiment, search, vectors::Vector};

pub fn run(experiment: &Experiment, vectors: &[Vector]) -> Result<Vec<Prediction>> {
    let chunks = &experiment.chunks;
    let count = chunks.flat.len() + chunks.tree.len() + experiment.questions.len();
    ensure!(
        vectors.len() == count,
        "The vector count differs from the text count"
    );
    let (flat, rest) = vectors.split_at(chunks.flat.len());
    let (tree, queries) = rest.split_at(chunks.tree.len());
    let sections = &experiment.sections;
    Ok(experiment
        .questions
        .iter()
        .zip(queries)
        .map(|(question, query)| {
            let baseline = search::flat(sections, &chunks.flat, flat, query, 10);
            let structured = search::tree(
                sections,
                &chunks.tree,
                tree,
                query,
                experiment.parent_weight,
                10,
            );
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
