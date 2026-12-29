use section_search::chunks::{Chunk, Span};
use section_search::domain::Section;
use section_search::search::{flat, tree};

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
