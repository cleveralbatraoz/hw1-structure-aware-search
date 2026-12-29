use section_search::chunks::{Span, build};
use section_search::domain::{Block, Section};

fn part(id: &str, title: &str, text: &str) -> Section {
    Section {
        section_id: id.into(),
        parent_id: id.rsplit_once('.').map(|(p, _)| p.into()),
        title: title.into(),
        blocks: vec![Block {
            text: text.into(),
            ..Default::default()
        }],
        ..Default::default()
    }
}

#[test]
fn keep_each_source_span_across_a_boundary() {
    let sections = [
        part("1", "A", "one two"),
        part("1.1", "B", "three four five six"),
    ];
    let chunks = build(&sections, 3.try_into().unwrap());
    assert_eq!(chunks.flat.len(), 2);
    assert_eq!(chunks.flat[0].text, "one two three");
    assert_eq!(
        chunks.flat[0].spans,
        [
            Span {
                section_id: "1".into(),
                start: 0,
                words: 2
            },
            Span {
                section_id: "1.1".into(),
                start: 0,
                words: 1
            }
        ]
    );
    assert_eq!(chunks.flat[1].spans[0].start, 1);
    assert_eq!(chunks.tree.len(), 3);
    assert!(chunks.tree.iter().all(|c| c.spans.len() == 1));
    assert_eq!(chunks.tree[0].text, "A\none two");
    assert_eq!(chunks.tree[1].text, "A > B\nthree four five");
    assert_eq!(chunks.tree[2].text, "A > B\nsix");
}

#[test]
fn keep_titles_of_empty_parents() {
    let sections = [part("2", "Root", ""), part("2.1", "Child", "Text")];
    let chunks = build(&sections, 10.try_into().unwrap());
    assert_eq!(chunks.flat[0].text, "Text");
    assert_eq!(chunks.tree.len(), 1);
    assert_eq!(chunks.tree[0].text, "Root > Child\nText");
}
