use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};
use regex::Regex;
use scraper::{ElementRef, Html, Selector};

use crate::domain::Heading;

type Index = BTreeMap<Vec<usize>, Heading>;

struct Bookmark {
    text: String,
    depth: usize,
    page: usize,
}

fn run(command: &mut Command) -> Result<String> {
    let output = command.output().context("Install the Poppler utilities")?;
    let error = String::from_utf8_lossy(&output.stderr);
    ensure!(output.status.success(), "Cannot read the PDF. {error}");
    Ok(String::from_utf8(output.stdout)?)
}

pub fn pdf_headings(path: &Path, chapters: &[usize]) -> Result<Vec<Heading>> {
    // Poppler includes the full outline with the first page.
    let xml = run(Command::new("pdftohtml")
        .args([
            "-q", "-xml", "-stdout", "-i", "-enc", "UTF-8", "-f", "1", "-l", "1",
        ])
        .arg(path))?;
    parse_outline(&xml, chapters, |pages| {
        let first = pages.start.to_string();
        let last = (pages.end - 1).to_string();
        run(Command::new("pdftotext")
            .args(["-raw", "-enc", "UTF-8", "-f", &first, "-l", &last])
            .arg(path)
            .arg("-"))
    })
}

fn bookmarks(xml: &str) -> Result<Vec<Bookmark>> {
    let document = Html::parse_document(xml);
    let selector = Selector::parse("outline > item").unwrap();
    let mut outline = Vec::new();
    for item in document.select(&selector) {
        let depth = item
            .ancestors()
            .filter_map(ElementRef::wrap)
            .filter(|e| e.value().name() == "outline")
            .count();
        let page = item.attr("page").context("Missing bookmark page")?;
        outline.push(Bookmark {
            text: item.text().collect(),
            depth,
            page: page.parse()?,
        });
    }
    Ok(outline)
}

fn key(id: &str) -> Result<Vec<usize>, std::num::ParseIntError> {
    id.split('.').map(str::parse).collect()
}

fn read_index(text: &str, chapters: &[usize]) -> Result<Index> {
    let entry = Regex::new(r"(?m)^([\w.]+)\s+\((?:Clause )?([0-9.]+)\)\s+([0-9]+)")?;
    let mut index = Index::new();
    for (_, [label, id, page]) in entry.captures_iter(text).map(|m| m.extract()) {
        let number = key(id)?;
        if chapters.contains(&number[0]) {
            let heading = Heading {
                section_id: id.into(),
                label: label.into(),
                page: page.parse()?,
                title: String::new(),
            };
            ensure!(
                index.insert(number, heading).is_none(),
                "Duplicate PDF section {id}"
            );
        }
    }
    for &chapter in chapters {
        ensure!(
            index.contains_key(&[chapter][..]),
            "Missing PDF chapter {chapter}"
        );
    }
    Ok(index)
}

fn read_titles(outline: &[Bookmark], chapters: &[usize], index: &mut Index) -> Result<()> {
    for bookmark in outline {
        let Some((id, title)) = bookmark.text.split_once(' ') else {
            continue;
        };
        let Ok(number) = key(id) else { continue };
        if !chapters.contains(&number[0]) {
            continue;
        }
        let heading = index
            .get_mut(&number)
            .with_context(|| format!("Missing PDF label at {id}"))?;
        ensure!(
            bookmark.depth == number.len() && heading.title.is_empty(),
            "Invalid PDF bookmark at {id}"
        );
        heading.title = title.into();
    }
    Ok(())
}

fn read_terms(text: &str, first_page: usize, index: &mut Index) -> Result<()> {
    // Glossary terms have no bookmarks.
    let term = Regex::new(r"(?m)^([0-9.]+) \[([\w.]+)\]\r?\n([^\r\n]+)")?;
    for (offset, page) in text.split('\x0c').enumerate() {
        for (_, [id, label, title]) in term.captures_iter(page).map(|m| m.extract()) {
            let heading = index.get_mut(&key(id)?).context("Unknown PDF term")?;
            ensure!(heading.label == label, "Incorrect PDF label at {id}");
            heading.page = first_page + offset;
            heading.title = title.into();
        }
    }
    Ok(())
}

pub fn parse_outline(
    xml: &str,
    chapters: &[usize],
    read_pages: impl Fn(Range<usize>) -> Result<String>,
) -> Result<Vec<Heading>> {
    let unique: BTreeSet<_> = chapters.iter().collect();
    ensure!(
        !chapters.is_empty() && unique.len() == chapters.len(),
        "Select distinct chapters"
    );
    let outline = bookmarks(xml)?;
    let roots: Vec<_> = outline.iter().filter(|b| b.depth == 1).collect();
    let pages = |name: &str| {
        let pair = roots
            .windows(2)
            .find(|pair| {
                let title = &pair[0].text;
                title == name
                    || (name.parse::<usize>().is_ok()
                        && title.split_whitespace().next() == Some(name))
            })
            .with_context(|| format!("Missing PDF bookmark for {name}"))?;
        ensure!(pair[0].page < pair[1].page, "Invalid page range for {name}");
        read_pages(pair[0].page..pair[1].page)
    };
    let mut index = read_index(&pages("Cross-references")?, chapters)?;
    read_titles(&outline, chapters, &mut index)?;
    let missing: BTreeSet<_> = index
        .iter()
        .filter(|(_, h)| h.title.is_empty())
        .map(|(number, _)| number[0])
        .collect();
    for chapter in missing {
        let text = pages(&chapter.to_string())?;
        read_terms(&text, index[&[chapter][..]].page, &mut index)?;
    }
    for h in index.values() {
        ensure!(!h.title.is_empty(), "Missing PDF title at {}", h.section_id);
    }
    Ok(index.into_values().collect())
}

#[cfg(test)]
mod tests {
    use super::parse_outline;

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
}
