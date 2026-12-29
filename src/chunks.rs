use std::collections::BTreeMap;
use std::num::NonZeroUsize;

use serde::Serialize;

use crate::domain::Section;

#[derive(Debug, PartialEq, Serialize)]
pub struct Span {
    pub section_id: String,
    pub start: usize,
    pub words: usize,
}

#[derive(Debug, Serialize)]
pub struct Chunk {
    #[serde(skip)]
    pub text: String,
    pub spans: Vec<Span>,
}

#[derive(Serialize)]
pub struct Chunks {
    pub flat: Vec<Chunk>,
    pub tree: Vec<Chunk>,
}

struct Word<'a> {
    id: &'a str,
    offset: usize,
    value: &'a str,
}

fn words(section: &Section) -> impl Iterator<Item = Word<'_>> {
    section
        .blocks
        .iter()
        .flat_map(|b| b.text.split_whitespace())
        .enumerate()
        .map(|(offset, value)| Word {
            id: &section.section_id,
            offset,
            value,
        })
}

fn split(tokens: &[Word], width: NonZeroUsize, prefix: &str) -> Vec<Chunk> {
    tokens
        .chunks(width.get())
        .map(|window| {
            let spans = window
                .chunk_by(|a, b| a.id == b.id)
                .map(|part| Span {
                    section_id: part[0].id.into(),
                    start: part[0].offset,
                    words: part.len(),
                })
                .collect();
            let body = window.iter().map(|w| w.value).collect::<Vec<_>>().join(" ");
            Chunk {
                text: format!("{prefix}{body}"),
                spans,
            }
        })
        .collect()
}

pub fn build(sections: &[Section], width: NonZeroUsize) -> Chunks {
    let stream: Vec<_> = sections.iter().flat_map(words).collect();
    let flat = split(&stream, width, "");
    let mut titles = BTreeMap::new();
    let mut tree = Vec::new();
    for section in sections {
        let path = match &section.parent_id {
            None => section.title.clone(),
            Some(parent) => format!("{} > {}", titles[parent], section.title),
        };
        let body: Vec<_> = words(section).collect();
        tree.extend(split(&body, width, &format!("{path}\n")));
        titles.insert(&section.section_id, path);
    }
    Chunks { flat, tree }
}
