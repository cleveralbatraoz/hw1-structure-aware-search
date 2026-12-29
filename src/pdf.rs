use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use lopdf::{Document, TocType};
use regex::Regex;

use crate::domain::Heading;

type Index = BTreeMap<Vec<usize>, Heading>;

fn key(id: &str) -> Result<Vec<usize>, std::num::ParseIntError> {
    id.split('.').map(str::parse).collect()
}

fn read_index(text: &str, chapters: &[usize]) -> Result<Index> {
    let entry = Regex::new(r"([\w.]+)\s+\(\s*(?:Clause\s+)?([0-9.]+)\s*\)\s+([0-9]+)")?;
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

fn read_titles(outline: &[TocType], chapters: &[usize], index: &mut Index) -> Result<()> {
    for bookmark in outline {
        let Some((id, title)) = bookmark.title.split_once(' ') else {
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
            bookmark.level == number.len() && heading.title.is_empty(),
            "Invalid PDF bookmark at {id}"
        );
        heading.title = title.into();
    }
    Ok(())
}

fn pages(outline: &[TocType], name: &str) -> Result<Range<usize>> {
    let mut roots = outline.iter().filter(|item| item.level == 1);
    let first = roots
        .find(|item| item.title.split_whitespace().next() == Some(name))
        .with_context(|| format!("Missing PDF bookmark for {name}"))?;
    let next = roots.next().context("Missing next PDF bookmark")?;
    ensure!(first.page < next.page, "Invalid page range for {name}");
    Ok(first.page..next.page)
}

fn read_terms(page: &str, number: usize, index: &mut Index) -> Result<()> {
    // Glossary terms have no bookmarks.
    let term = Regex::new(r"(?m)^([0-9.]+) \[([\w.]+)\]\r?\n([^\r\n]+)")?;
    for (_, [id, label, title]) in term.captures_iter(page).map(|m| m.extract()) {
        let heading = index.get_mut(&key(id)?).context("Unknown PDF term")?;
        ensure!(heading.label == label, "Incorrect PDF label at {id}");
        heading.page = number;
        heading.title = title.into();
    }
    Ok(())
}

fn parse_outline(
    outline: &[TocType],
    chapters: &[usize],
    labels: &str,
    read_page: impl Fn(usize) -> Result<String>,
) -> Result<Vec<Heading>> {
    let unique: BTreeSet<_> = chapters.iter().collect();
    ensure!(
        !chapters.is_empty() && unique.len() == chapters.len(),
        "Select distinct chapters"
    );
    let mut index = read_index(labels, chapters)?;
    read_titles(outline, chapters, &mut index)?;
    let missing: BTreeSet<_> = index
        .iter()
        .filter(|(_, h)| h.title.is_empty())
        .map(|(number, _)| number[0])
        .collect();
    for chapter in missing {
        let start = index[&[chapter][..]].page;
        for (offset, page) in pages(outline, &chapter.to_string())?.enumerate() {
            read_terms(&read_page(page)?, start + offset, &mut index)?;
        }
    }
    for h in index.values() {
        ensure!(!h.title.is_empty(), "Missing PDF title at {}", h.section_id);
    }
    Ok(index.into_values().collect())
}

pub fn pdf_headings(path: &Path, chapters: &[usize]) -> Result<Vec<Heading>> {
    let doc = Document::load(path)?;
    let toc = doc.get_toc()?;
    ensure!(
        toc.errors.is_empty(),
        "Invalid PDF outline: {:?}",
        toc.errors
    );
    let index = pages(&toc.toc, "Cross-references")?
        .map(u32::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    let labels = doc.extract_text(&index)?;
    parse_outline(&toc.toc, chapters, &labels, |page| {
        let parts = doc
            .extract_text_chunks(&[page.try_into()?])
            .into_iter()
            .collect::<Result<Vec<_>, _>>()?;
        Ok(parts
            .iter()
            .map(|line| line.trim())
            .collect::<Vec<_>>()
            .join("\n"))
    })
}

#[cfg(test)]
mod tests {
    use super::{TocType, pages, parse_outline};

    fn outline() -> Vec<TocType> {
        [
            ("5 Terms", 1, 8),
            ("6 Rules", 1, 10),
            ("6.2 Read <data>", 2, 10),
            ("6.10 Write data", 2, 11),
            ("Cross-references", 1, 12),
            ("Index", 1, 14),
        ]
        .into_iter()
        .map(|(title, level, page)| TocType {
            title: title.into(),
            level,
            page,
        })
        .collect()
    }

    const LABELS: &str =
        "write ( 6.10 ) 7 read ( 6.2 ) 6 rules ( Clause 6 ) 6 term ( 5.1 ) 4 terms ( Clause 5 ) 4";

    #[test]
    fn sort_bookmarks_by_number() {
        assert_eq!(pages(&outline(), "Cross-references").unwrap(), 12..14);
        let sections = parse_outline(&outline(), &[6], LABELS, |_| panic!()).unwrap();
        assert_eq!(sections.len(), 3);
        assert_eq!(sections[1].section_id, "6.2");
        assert_eq!(sections[1].title, "Read <data>");
        assert_eq!(sections[2].label, "write");
        assert_eq!(sections[2].page, 7);
    }

    #[test]
    fn get_the_page_of_a_term_without_a_bookmark() {
        let sections = parse_outline(&outline(), &[5], LABELS, |page| match page {
            8 => Ok("Terms".into()),
            9 => Ok("5.1 [term]\nExample".into()),
            _ => panic!("Unexpected page"),
        })
        .unwrap();
        assert_eq!(sections[1].title, "Example");
        assert_eq!(sections[1].page, 5);
    }

    #[test]
    fn reject_invalid_sections() {
        let mut flat = outline();
        flat[2].level = 1;
        let mut wrong = outline();
        wrong[2].title = "6.2.1 Read".into();
        let labels = LABELS.replace("6.2", "6.2.1");
        assert!(parse_outline(&flat, &[6], LABELS, |_| panic!()).is_err());
        assert!(parse_outline(&wrong, &[6], &labels, |_| panic!()).is_err());
        assert!(parse_outline(&outline(), &[6], "rules (Clause 6) 6", |_| panic!()).is_err());
        assert!(parse_outline(&outline(), &[6, 6], LABELS, |_| panic!()).is_err());
    }
}
