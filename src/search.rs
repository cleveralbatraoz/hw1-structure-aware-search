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

#[cfg(test)]
mod tests {
    use super::{flat, tree};
    use crate::chunks::{Chunk, Span};
    use crate::domain::Section;

    fn section(id: &str, children: &[&str]) -> Section {
        Section {
            section_id: id.into(),
            children: children.iter().map(|s| s.to_string()).collect(),
            ..Default::default()
        }
    }

    fn chunk(spans: &[(&str, usize)]) -> Chunk {
        Chunk {
            text: String::new(),
            spans: spans
                .iter()
                .map(|&(id, words)| Span {
                    section_id: id.into(),
                    start: 0,
                    words,
                })
                .collect(),
        }
    }

    #[test]
    fn keep_the_best_score_and_each_id_once() {
        let sections = [section("a", &[]), section("b", &[]), section("c", &[])];
        let chunks = [
            chunk(&[("a", 1)]),
            chunk(&[("a", 1), ("b", 2)]),
            chunk(&[("c", 1)]),
        ];
        let vectors = [vec![0.2], vec![0.9], vec![0.8]];
        assert_eq!(
            flat(&sections, &chunks, &vectors, &[1.], 10),
            ["b", "a", "c"]
        );
        assert_eq!(flat(&sections, &chunks, &vectors, &[1.], 1), ["b"]);
    }

    #[test]
    fn promote_from_the_two_best_children_at_each_level() {
        let sections = [
            section("r", &["p"]),
            section("p", &["a", "b", "c"]),
            section("a", &[]),
            section("b", &[]),
            section("c", &[]),
            section("d", &[]),
        ];
        let chunks = [
            chunk(&[("a", 1)]),
            chunk(&[("b", 1)]),
            chunk(&[("c", 1)]),
            chunk(&[("d", 1)]),
        ];
        let vectors = [vec![1.0], vec![0.6], vec![0.1], vec![0.7]];
        assert_eq!(
            tree(&sections, &chunks, &vectors, &[1.], 0.9, 10),
            ["a", "p", "d", "r", "b", "c"]
        );
        assert_eq!(
            tree(&sections, &chunks, &vectors, &[1.], 0.0, 10),
            ["a", "d", "b", "c"]
        );
    }

    #[test]
    fn keep_a_stronger_parent_score_and_break_ties_in_source_order() {
        let sections = [
            section("p", &["b", "a"]),
            section("b", &[]),
            section("a", &[]),
        ];
        let chunks = [chunk(&[("a", 2)]), chunk(&[("p", 1)]), chunk(&[("b", 2)])];
        let vectors = [vec![0.8], vec![0.95], vec![0.8]];
        assert_eq!(
            tree(&sections, &chunks, &vectors, &[1.], 0.9, 10),
            ["p", "b", "a"]
        );
    }
}
