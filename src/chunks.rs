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

#[derive(Debug, Default, Serialize)]
pub struct Chunk {
    #[serde(skip)]
    pub text: String,
    #[serde(skip)]
    pub(crate) body_start: usize,
    pub spans: Vec<Span>,
}

impl Chunk {
    pub fn body(&self) -> &str {
        &self.text[self.body_start..]
    }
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
                body_start: prefix.len(),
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

#[cfg(test)]
mod tests {
    use super::{Span, build};
    use crate::domain::{Block, Section};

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
    fn remove_only_the_heading_path() {
        let sections = [part("1", "C++", ""), part("1.1", "Café", "Café one two")];
        let chunks = build(&sections, 2.try_into().unwrap());
        assert_eq!(chunks.tree[0].text, "C++ > Café\nCafé one");
        assert_eq!(chunks.tree[0].body(), "Café one");
        assert_eq!(chunks.tree[1].body(), "two");
        assert_eq!(chunks.flat[0].body(), chunks.flat[0].text);
    }

    #[test]
    fn keep_titles_of_empty_parents() {
        let sections = [part("2", "Root", ""), part("2.1", "Child", "Text")];
        let chunks = build(&sections, 10.try_into().unwrap());
        assert_eq!(chunks.flat[0].text, "Text");
        assert_eq!(chunks.tree.len(), 1);
        assert_eq!(chunks.tree[0].text, "Root > Child\nText");
    }
}
