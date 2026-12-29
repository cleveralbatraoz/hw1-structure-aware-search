use section_search::corpus::{assemble, build};
use section_search::domain::{Heading, Section};
use std::path::Path;

#[test]
fn detect_a_title_change() {
    let section = Section {
        title: "Test".into(),
        ..Default::default()
    };
    assert!(assemble(vec![section], vec![Heading::default()]).is_err());
}

#[test]
#[ignore = "Requires the N4950 sources and Poppler"]
fn verify_the_corpus_and_independent_chapters() {
    let data = Path::new("data");
    let sections = build(data, &[11, 12]).unwrap();
    assert_eq!(sections.len(), 97);
    for (kind, expected) in [("para", 471), ("grammar", 11), ("footnote", 23)] {
        let blocks = sections
            .iter()
            .flat_map(|s| &s.blocks)
            .filter(|b| b.kind == kind);
        assert_eq!(blocks.count(), expected);
    }
    for section in &sections {
        assert!(!section.blocks.is_empty() || !section.children.is_empty());
        assert!(section.blocks.iter().all(|b| !b.text.trim().is_empty()));
        for id in &section.children {
            assert!(
                sections
                    .iter()
                    .any(|s| &s.section_id == id
                        && s.parent_id.as_ref() == Some(&section.section_id))
            );
        }
    }
    let get = |id: &str| sections.iter().find(|s| s.section_id == id).unwrap();
    assert_eq!((get("11").page, get("12").page), (267, 329));
    assert!(get("12.2.1").internal_refs.iter().any(|id| id == "11.8"));
    assert!(get("12.2.1").external_refs.iter().any(|id| id == "9.4"));
    for s in build(data, &[12]).unwrap() {
        assert_eq!(s.blocks, get(&s.section_id).blocks);
        if s.section_id == "12.2.1" {
            assert!(s.external_refs.iter().any(|id| id == "11.8"));
        }
    }
    let control = build(data, &[10, 13]).unwrap();
    let roots: Vec<_> = control
        .iter()
        .filter(|s| s.parent_id.is_none())
        .map(|s| s.title.as_str())
        .collect();
    assert_eq!(roots, ["Modules", "Templates"]);
}
