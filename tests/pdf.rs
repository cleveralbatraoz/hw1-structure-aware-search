use section_search::pdf::parse_outline;

const OUTLINE: &str = r#"
<outline>
    <item page="8">5 Terms</item>
    <item page="10">6 Rules</item>
    <outline>
        <item page="10">6.2 Read &lt;data&gt;</item>
        <item page="11">6.10 Write data</item>
    </outline>
    <item page="12">Cross-references</item>
    <item page="14">Index</item>
</outline>"#;

const LABELS: &str =
    "write (6.10) 7\nread (6.2) 6\nrules (Clause 6) 6\nterm (5.1) 4\nterms (Clause 5) 4";

#[test]
fn sort_bookmarks_by_number() {
    let sections = parse_outline(OUTLINE, &[6], |pages| {
        assert_eq!(pages, 12..14);
        Ok(LABELS.into())
    })
    .unwrap();
    assert_eq!(sections.len(), 3);
    assert_eq!(sections[1].section_id, "6.2");
    assert_eq!(sections[1].title, "Read <data>");
    assert_eq!(sections[2].label, "write");
    assert_eq!(sections[2].page, 7);
}

#[test]
fn get_the_page_of_a_term_without_a_bookmark() {
    let sections = parse_outline(OUTLINE, &[5], |pages| match pages.start {
        12 => Ok(LABELS.into()),
        8 => Ok("Terms\x0c5.1 [term]\nExample".into()),
        _ => panic!("Unexpected page range"),
    })
    .unwrap();
    assert_eq!(sections[1].title, "Example");
    assert_eq!(sections[1].page, 5);
}

#[test]
fn reject_invalid_sections() {
    let flat = OUTLINE.replace("<outline>", "").replace("</outline>", "");
    let wrong = OUTLINE.replace("6.2 ", "6.2.1 ");
    let labels = LABELS.replace("6.2)", "6.2.1)");
    assert!(parse_outline(&flat, &[6], |_| Ok(LABELS.into())).is_err());
    assert!(parse_outline(&wrong, &[6], |_| Ok(labels.clone())).is_err());
    assert!(parse_outline(OUTLINE, &[6], |_| Ok("rules (Clause 6) 6".into())).is_err());
    assert!(parse_outline(OUTLINE, &[6, 6], |_| Ok(LABELS.into())).is_err());
}
