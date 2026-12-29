use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};

use crate::domain::{HTML, Heading, PDF, Section};
use crate::{files, html, pdf};

pub fn build(data: &Path, chapters: &[usize]) -> Result<Vec<Section>> {
    let manifest = fs::read_to_string(data.join("sources.sha256"))?;
    let hashes: BTreeMap<_, _> = manifest
        .lines()
        .map(|s| {
            s.split_once("  ")
                .map(|(hash, name)| (name, hash))
                .context("Invalid source list")
        })
        .collect::<Result<_>>()?;
    let source = |name: &str, url: &str| {
        files::fetch(&data.join("raw").join(name), url, hashes.get(name).copied())
    };
    let index = html::chapter_index(&fs::read_to_string(source("index.html", HTML)?)?)?;
    let mut numbers = chapters.to_vec();
    numbers.sort_unstable();
    ensure!(
        !numbers.is_empty() && numbers.iter().all(|n| index.contains_key(n)),
        "Select numbered chapters"
    );
    let headings = pdf::pdf_headings(&source("n4950.pdf", PDF)?, &numbers)?;
    let mut sections = Vec::new();
    for number in numbers {
        let slug = &index[&number];
        let path = source(&format!("{slug}.html"), &format!("{HTML}{slug}"))?;
        sections.extend(html::parse_chapter(&fs::read_to_string(path)?)?);
    }
    assemble(sections, headings)
}

pub fn assemble(mut sections: Vec<Section>, headings: Vec<Heading>) -> Result<Vec<Section>> {
    ensure!(
        sections.len() == headings.len(),
        "Different section counts in HTML and PDF"
    );
    let ids: BTreeMap<_, _> = sections
        .iter()
        .enumerate()
        .map(|(i, s)| (s.section_id.clone(), i))
        .collect();
    ensure!(ids.len() == sections.len(), "Duplicate section ID");
    for (i, h) in headings.into_iter().enumerate() {
        let s = &mut sections[i];
        ensure!(
            s.section_id == h.section_id && s.title == h.title && s.label == h.label,
            "The HTML and PDF headings differ at {}",
            h.section_id
        );
        s.page = h.page;
        let refs: BTreeSet<_> = s
            .blocks
            .iter()
            .flat_map(|b| &b.references)
            .filter(|&id| id != &s.section_id)
            .cloned()
            .collect();
        (s.internal_refs, s.external_refs) = refs.into_iter().partition(|id| ids.contains_key(id));
        if let Some(parent) = &s.parent_id {
            let &p = ids.get(parent).context("Missing parent")?;
            ensure!(p < i, "A parent must precede its children");
            sections[p].children.push(h.section_id);
        }
    }
    Ok(sections)
}

pub fn outline(sections: &[Section]) -> String {
    let mut text = String::from("# C++23 · N4950\n\nPage numbers refer to the printed draft.\n\n");
    for s in sections {
        let indent = "    ".repeat(s.section_id.matches('.').count());
        writeln!(
            text,
            "{indent}- [{} {}]({}) · p. {}",
            s.section_id, s.title, s.url, s.page
        )
        .unwrap();
    }
    text
}

pub fn save(folder: &Path, sections: &[Section]) -> Result<()> {
    fs::create_dir_all(folder)?;
    files::write_json(&folder.join("sections.json"), &sections)?;
    Ok(fs::write(folder.join("outline.md"), outline(sections))?)
}

#[cfg(test)]
mod tests {
    use super::assemble;
    use crate::domain::{Heading, Section};

    #[test]
    fn detect_a_title_change() {
        let section = Section {
            title: "Test".into(),
            ..Default::default()
        };
        assert!(assemble(vec![section], vec![Heading::default()]).is_err());
    }
}
