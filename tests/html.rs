use section_search::html::{chapter_index, parse_chapter};

const CHAPTER: &str = r#"
<div class="wrapper">
    <h1><a class="secnum">4</a> Main <a class="abbr_ref">[main]</a></h1>
    <div class="section">
        <h2><a class="secnum">4.1</a> Test <a class="abbr_ref">[main.test]</a></h2>
        <div class="para" id="test-1">
            <div class="marginalizedparent"><a class="marginalized">1</a></div>
            <div class="sourceLinkParent">#</div>
            <div class="texpara">See <a href="other" title="6.2&emsp;Other">the next rule</a>.</div>
            <span class="codeblock">int  n;</span>
        </div>
    </div>
</div>
"#;

#[test]
fn read_only_numbered_chapters() {
    let index = chapter_index(
        r#"
        <div class="wrapper">
            <div id="main"><h2><a class="secnum">4</a></h2></div>
            <div id="annex"><h2><a class="secnum">A</a></h2></div>
        </div>"#,
    )
    .unwrap();
    assert_eq!(index.len(), 1);
    assert_eq!(index[&4], "main");
}

#[test]
fn keep_text_in_its_own_section() {
    let sections = parse_chapter(CHAPTER).unwrap();
    assert_eq!(sections.len(), 2);
    assert!(sections[0].blocks.is_empty());
    assert_eq!(sections[1].parent_id.as_deref(), Some("4"));
    assert_eq!(sections[1].title, "Test");
    let block = &sections[1].blocks[0];
    assert_eq!(block.number, Some(1));
    assert_eq!(block.text, "See the next rule.\nint  n;");
    assert_eq!(block.references, ["6.2"]);
}

#[test]
fn reject_invalid_numbers() {
    assert!(parse_chapter(&CHAPTER.replace("4.1", "5.1")).is_err());
    assert!(parse_chapter(&CHAPTER.replace(">1</a>", ">2</a>")).is_err());
}
