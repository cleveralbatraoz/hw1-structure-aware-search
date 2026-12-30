use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use anyhow::{Context, Result, bail, ensure};
use regex::Regex;
use scraper::{ElementRef, Html, Selector};

use crate::domain::{Block, HTML, Section};

pub fn chapter_index(html: &str) -> Result<BTreeMap<usize, String>> {
    let doc = Html::parse_document(html);
    let chapters = Selector::parse("div.wrapper > div[id]").unwrap();
    let number = Selector::parse(":scope > h2 > a.secnum").unwrap();
    let mut index = BTreeMap::new();
    for chapter in doc.select(&chapters) {
        let Some(link) = chapter.select(&number).next() else {
            continue;
        };
        if let Ok(id) = text(link).parse() {
            let slug = chapter.attr("id").context("Missing chapter label")?;
            ensure!(
                index.insert(id, slug.to_owned()).is_none(),
                "Duplicate chapter {id}"
            );
        }
    }
    ensure!(!index.is_empty(), "No numbered chapters");
    Ok(index)
}

pub fn parse_chapter(html: &str) -> Result<Vec<Section>> {
    let doc = Html::parse_document(html);
    let root = Selector::parse("div.wrapper").unwrap();
    let chapter = doc.select(&root).next().context("Missing chapter")?;
    let mut sections = Vec::new();
    read_section(chapter, None, &mut sections)?;
    Ok(sections)
}

fn read_section(node: ElementRef, parent: Option<&str>, out: &mut Vec<Section>) -> Result<()> {
    let heading = node.child_elements().next().context("Missing heading")?;
    let field = |class_name: &str| {
        heading
            .child_elements()
            .find(|e| class(*e) == class_name)
            .map(text)
            .with_context(|| format!("Missing {class_name} in heading"))
    };
    let id = field("secnum")?;
    ensure!(
        id.rsplit_once('.').map(|(p, _)| p) == parent,
        "Incorrect nesting at {id}"
    );
    let label = field("abbr_ref")?.trim_matches(['[', ']']).to_owned();
    out.push(Section {
        section_id: id.clone(),
        title: words(&render(heading).replace('\u{200b}', "")),
        parent_id: parent.map(str::to_owned),
        url: format!("{HTML}{label}"),
        label,
        blocks: blocks(node).with_context(|| format!("Invalid content in {id}"))?,
        ..Default::default()
    });
    for child in node.child_elements().filter(|e| class(*e) == "section") {
        read_section(child, Some(&id), out)?;
    }
    Ok(())
}

fn blocks(node: ElementRef) -> Result<Vec<Block>> {
    static BREAKS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\n(?: *\n)+").unwrap());
    let mut blocks = Vec::new();
    let mut paragraph = 0;
    for child in node.child_elements().filter(|e| e.value().name() == "div") {
        let anchor = child.attr("id");
        let (kind, number) = match class(child) {
            "section" | "footnoteSeparator" => continue,
            "para" => {
                paragraph += 1;
                let marker = child
                    .child_elements()
                    .find(|e| class(*e) == "marginalizedparent")
                    .context("Missing paragraph number")?;
                ensure!(
                    text(marker) == paragraph.to_string(),
                    "Expected paragraph {paragraph}"
                );
                ("para", Some(paragraph))
            }
            "footnote" => {
                let (_, id) = anchor
                    .and_then(|s| s.rsplit_once('-'))
                    .context("Missing footnote number")?;
                ("footnote", Some(id.parse()?))
            }
            "texpara" => {
                if text(child).trim().is_empty() {
                    continue;
                }
                let grammar = child
                    .descendent_elements()
                    .any(|e| matches!(class(e), "bnf" | "simplebnf"));
                (if grammar { "grammar" } else { "text" }, None)
            }
            kind => bail!("Unknown block type {kind}"),
        };
        blocks.push(Block {
            kind: kind.to_owned(),
            number,
            anchor: anchor.map(str::to_owned),
            text: BREAKS.replace_all(render(child).trim(), "\n").into_owned(),
            references: references(child),
        });
    }
    Ok(blocks)
}

fn references(node: ElementRef) -> Vec<String> {
    static TARGET: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^((?:\d+|[A-Z])(?:\.\d+)*)\x{2003}").unwrap());
    node.descendent_elements()
        .filter(|e| e.value().name() == "a" && e.attr("href").is_some())
        .filter_map(|e| TARGET.captures(e.attr("title")?).map(|m| m[1].to_owned()))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn class(node: ElementRef<'_>) -> &str {
    node.attr("class")
        .and_then(|s| s.split_whitespace().next())
        .unwrap_or_default()
}

fn text(node: ElementRef) -> String {
    node.text().collect()
}

fn words(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn render(node: ElementRef) -> String {
    static SPACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
    let tag = node.value().name();
    let style = class(node);
    match (tag, style) {
        ("title", _)
        | (
            _,
            "secnum" | "abbr_ref" | "sourceLinkParent" | "itemDeclLink" | "footnoteBacklink"
            | "footnotenum",
        ) => return String::new(),
        ("br", _) => return "\n".to_owned(),
        ("tr", _) => {
            let cells = node
                .child_elements()
                .filter(|e| e.value().name() == "td" && class(*e) != "hidden")
                .map(|cell| words(&text(cell)))
                .collect::<Vec<_>>();
            return format!("\n{}\n", cells.join(" | "));
        }
        (_, "codeblock") => return format!("\n{}\n", text(node).trim_end()),
        (_, "footnoteref") => return format!(" [{}]", text(node)),
        (_, "marginalized") => return format!("{} ", text(node)),
        _ => {}
    }
    let mut output = String::new();
    for child in node.children() {
        if let Some(t) = child.value().as_text() {
            output.push_str(&SPACE.replace_all(t, " "));
        } else if let Some(e) = ElementRef::wrap(child) {
            if style == "para" && class(e) == "marginalizedparent" {
                continue;
            }
            output.push_str(&render(e));
        }
    }
    if matches!(tag, "li" | "text")
        || matches!(
            style,
            "texpara" | "example" | "note" | "figure" | "bnf" | "simplebnf" | "itemize"
        )
    {
        return format!("\n{}\n", output.trim());
    }
    output
}

#[cfg(test)]
mod tests {
    use super::{chapter_index, parse_chapter};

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
    fn remove_optional_line_breaks_from_headings_only() {
        let html = CHAPTER
            .replace("> Test ", "> Class thread&#x200b;::&#x200b;id ")
            .replace("int  n;", "a&#x200b;::b");
        let sections = parse_chapter(&html).unwrap();
        assert_eq!(sections[1].title, "Class thread::id");
        assert!(sections[1].blocks[0].text.contains("a\u{200b}::b"));
    }

    #[test]
    fn reject_invalid_numbers() {
        assert!(parse_chapter(&CHAPTER.replace("4.1", "5.1")).is_err());
        assert!(parse_chapter(&CHAPTER.replace(">1</a>", ">2</a>")).is_err());
    }
}
