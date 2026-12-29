use std::collections::BTreeMap;

use crate::chunks::Chunk;
use crate::domain::Section;
use crate::encoder::dot;
use crate::vectors::Vector;

#[derive(Clone, Copy, Debug)]
struct Match {
    score: f32,
    words: usize,
}

impl Match {
    fn order(&self, other: &Self) -> std::cmp::Ordering {
        self.score
            .total_cmp(&other.score)
            .then(self.words.cmp(&other.words))
    }
}

type Scores<'a> = BTreeMap<&'a str, Match>;

fn add<'a>(scores: &mut Scores<'a>, id: &'a str, candidate: Match) {
    scores
        .entry(id)
        .and_modify(|previous| {
            if candidate.order(previous).is_gt() {
                *previous = candidate;
            }
        })
        .or_insert(candidate);
}

fn direct<'a>(chunks: &'a [Chunk], vectors: &[Vector], query: &[f32]) -> Scores<'a> {
    assert_eq!(chunks.len(), vectors.len());
    let mut scores = BTreeMap::new();
    for (chunk, vector) in chunks.iter().zip(vectors) {
        let score = dot(vector, query);
        for span in &chunk.spans {
            add(
                &mut scores,
                &span.section_id,
                Match {
                    score,
                    words: span.words,
                },
            );
        }
    }
    scores
}

fn promote<'a>(sections: &'a [Section], scores: &mut Scores<'a>, weight: f32) {
    for parent in sections.iter().rev().filter(|s| !s.children.is_empty()) {
        let mut children: Vec<_> = parent
            .children
            .iter()
            .filter_map(|id| scores.get(id.as_str()).map(|m| m.score))
            .collect();
        children.sort_unstable_by(|a, b| b.total_cmp(a));
        children.truncate(2);
        if !children.is_empty() {
            let mean = children.iter().sum::<f32>() / children.len() as f32;
            if mean > 0.0 && weight > 0.0 {
                add(
                    scores,
                    &parent.section_id,
                    Match {
                        score: weight * mean,
                        words: 0,
                    },
                );
            }
        }
    }
}

fn best(sections: &[Section], scores: &Scores, k: usize) -> Vec<String> {
    let mut matches: Vec<_> = sections
        .iter()
        .filter_map(|s| {
            scores
                .get(s.section_id.as_str())
                .map(|m| (&s.section_id, m))
        })
        .collect();
    matches.sort_by(|(_, a), (_, b)| b.order(a));
    matches
        .into_iter()
        .take(k)
        .map(|(id, _)| id.clone())
        .collect()
}

pub fn flat(
    sections: &[Section],
    chunks: &[Chunk],
    vectors: &[Vector],
    query: &[f32],
    k: usize,
) -> Vec<String> {
    best(sections, &direct(chunks, vectors, query), k)
}

pub fn tree(
    sections: &[Section],
    chunks: &[Chunk],
    vectors: &[Vector],
    query: &[f32],
    weight: f32,
    k: usize,
) -> Vec<String> {
    let mut scores = direct(chunks, vectors, query);
    promote(sections, &mut scores, weight);
    best(sections, &scores, k)
}
