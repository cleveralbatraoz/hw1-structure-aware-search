use super::{Match, Scores, Section, add};
use serde::Deserialize;

#[derive(Clone, Copy, Default, Deserialize)]
pub struct Weights {
    pub upward: f32,
    pub downward: f32,
}

pub(super) fn apply<'a>(sections: &'a [Section], scores: &mut Scores<'a>, weights: Weights) {
    if weights.upward > 0.0 {
        promote(sections, scores, weights.upward);
    }
    if weights.downward > 0.0 {
        propagate(sections, scores, weights.downward);
    }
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
            if mean > 0.0 {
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

fn propagate(sections: &[Section], scores: &mut Scores<'_>, weight: f32) {
    for section in sections {
        let Some(parent) = section
            .parent_id
            .as_deref()
            .and_then(|id| scores.get(id))
            .copied()
        else {
            continue;
        };
        if let Some(current) = scores.get_mut(section.section_id.as_str()) {
            current.score = (1.0 - weight) * current.score + weight * parent.score;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Scores, Section, Weights, propagate};
    use crate::chunks::{Chunk, Span};
    use crate::search::{Match, tree};

    fn node(id: &str, parent: Option<&str>, children: &[&str]) -> Section {
        Section {
            section_id: id.into(),
            parent_id: parent.map(str::to_owned),
            children: children.iter().map(|s| s.to_string()).collect(),
            ..Default::default()
        }
    }

    #[test]
    fn use_the_updated_parent_score_at_each_level() {
        let sections = [
            node("a", None, &["b"]),
            node("b", Some("a"), &["c"]),
            node("c", Some("b"), &[]),
            node("d", None, &[]),
        ];
        let mut scores: Scores = [("a", 0.5), ("b", 0.75), ("c", 0.3), ("d", 0.4)]
            .into_iter()
            .map(|(id, score)| (id, Match { score, words: 0 }))
            .collect();
        propagate(&sections, &mut scores, 0.2);
        assert_eq!(scores["a"].score, 0.5);
        assert!((scores["b"].score - 0.7).abs() < 1e-6);
        assert!((scores["c"].score - 0.38).abs() < 1e-6);
        assert_eq!(scores["d"].score, 0.4);
    }

    #[test]
    fn change_the_order_across_branches_only_after_the_downward_pass() {
        let sections = [
            node("p", None, &["a", "b"]),
            node("a", Some("p"), &[]),
            node("b", Some("p"), &[]),
            node("q", None, &["c"]),
            node("c", Some("q"), &[]),
        ];
        let chunks = ["a", "b", "c"].map(|id| Chunk {
            spans: vec![Span {
                section_id: id.into(),
                start: 0,
                words: 1,
            }],
            ..Default::default()
        });
        let vectors = [vec![0.9], vec![0.1], vec![0.85]];
        let rank = |downward| {
            tree(
                &sections,
                &chunks,
                &vectors,
                &[1.0],
                Weights {
                    upward: 0.9,
                    downward,
                },
                5,
            )
        };
        assert_eq!(rank(0.0), ["a", "c", "q", "p", "b"]);
        assert_eq!(rank(0.2), ["c", "a", "q", "p", "b"]);
    }

    #[test]
    fn keep_the_score_if_the_parent_has_no_score() {
        let sections = [node("p", None, &["c"]), node("c", Some("p"), &[])];
        let mut scores = Scores::from([(
            "c",
            Match {
                score: -0.1,
                words: 5,
            },
        )]);
        super::apply(
            &sections,
            &mut scores,
            Weights {
                upward: 0.9,
                downward: 0.2,
            },
        );
        assert_eq!(scores.len(), 1);
        assert_eq!(scores["c"].score, -0.1);
    }
}
