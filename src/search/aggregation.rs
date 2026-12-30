use super::{Match, Scores, Section};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Aggregation {
    Direct,
    Upward,
    Bidirectional { parent_weight: f32 },
}

pub(super) fn apply<'a>(sections: &'a [Section], scores: &mut Scores<'a>, method: Aggregation) {
    if method == Aggregation::Direct {
        return;
    }
    promote(sections, scores);
    if let Aggregation::Bidirectional { parent_weight } = method {
        propagate(sections, scores, parent_weight);
    }
}

fn promote<'a>(sections: &'a [Section], scores: &mut Scores<'a>) {
    for parent in sections.iter().rev().filter(|s| !s.children.is_empty()) {
        let (sum, count) = parent
            .children
            .iter()
            .filter_map(|id| scores.get(id.as_str()))
            .fold((0.0, 0usize), |(sum, count), child| {
                (sum + child.score, count + 1)
            });
        if count > 0 {
            scores.insert(
                &parent.section_id,
                Match {
                    score: sum / count as f32,
                    words: 0,
                },
            );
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
    use super::{Aggregation, Scores, Section, promote, propagate};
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
        let rank = |method| tree(&sections, &chunks, &vectors, &[1.0], method, 5);
        assert_eq!(rank(Aggregation::Upward), ["a", "c", "q", "p", "b"]);
        assert_eq!(
            rank(Aggregation::Bidirectional { parent_weight: 0.2 }),
            ["c", "q", "a", "p", "b"]
        );
    }

    #[test]
    fn average_every_child_and_use_the_result_at_the_next_level() {
        let sections = [
            node("root", None, &["p", "d"]),
            node("p", Some("root"), &["a", "b", "c"]),
            node("a", Some("p"), &[]),
            node("b", Some("p"), &[]),
            node("c", Some("p"), &[]),
            node("d", Some("root"), &[]),
        ];
        let mut scores: Scores = [("a", 1.0), ("b", 0.75), ("c", -0.25), ("d", 0.25)]
            .into_iter()
            .map(|(id, score)| (id, Match { score, words: 1 }))
            .collect();
        promote(&sections, &mut scores);
        assert_eq!(scores["p"].score, 0.5);
        assert_eq!(scores["root"].score, 0.375);
    }

    #[test]
    fn keep_a_single_negative_score_and_skip_missing_scores() {
        let sections = [
            node("p", None, &["a", "b"]),
            node("a", Some("p"), &[]),
            node("b", Some("p"), &[]),
            node("q", None, &["c"]),
            node("c", Some("q"), &[]),
        ];
        let mut scores = Scores::from([(
            "a",
            Match {
                score: -0.25,
                words: 5,
            },
        )]);
        promote(&sections, &mut scores);
        assert_eq!(scores["p"].score, -0.25);
        assert!(!scores.contains_key("q"));
    }
}
