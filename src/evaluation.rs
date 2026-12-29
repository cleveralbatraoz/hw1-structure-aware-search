use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};

use crate::domain::{Block, Section};

const TYPES: [(&str, &str); 3] = [
    ("local", "Local"),
    ("hierarchical", "Hierarchical"),
    ("cross-reference", "Cross-reference"),
];

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Question {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub question: String,
    pub gold: Vec<String>,
    pub evidence: Vec<String>,
    pub source: Option<String>,
    pub parent: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Prediction {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub gold: Vec<String>,
    pub baseline: Vec<String>,
    pub structured: Vec<String>,
}

type Sections<'a> = BTreeMap<&'a str, &'a Section>;

fn paragraph<'a>(sections: &Sections<'a>, location: &str) -> Result<(&'a str, &'a Block)> {
    let (id, number) = location
        .split_once('/')
        .context("Expected section/paragraph")?;
    let section = sections
        .get(id)
        .with_context(|| format!("Unknown section {id}"))?;
    let number = number.parse()?;
    let block = section
        .blocks
        .iter()
        .find(|b| b.kind == "para" && b.number == Some(number))
        .with_context(|| format!("Unknown paragraph {location}"))?;
    Ok((&section.section_id, block))
}

fn check_question(q: &Question, sections: &Sections) -> Result<()> {
    let mut evidence = BTreeSet::new();
    for location in &q.evidence {
        evidence.insert(paragraph(sections, location)?.0);
    }
    let gold: BTreeSet<_> = q.gold.iter().map(String::as_str).collect();
    ensure!(
        !gold.is_empty() && gold.len() == q.gold.len(),
        "Missing or duplicate section"
    );
    ensure!(
        gold == evidence,
        "The evidence must cover exactly the correct sections"
    );

    match (q.kind.as_str(), q.parent.as_deref(), q.source.as_deref()) {
        ("local", None, None) => ensure!(gold.len() == 1, "Expected one correct section"),
        ("hierarchical", Some(parent), None) => {
            ensure!(sections.contains_key(parent), "Unknown parent {parent}");
            let prefix = format!("{parent}.");
            ensure!(
                gold.len() >= 2
                    && gold
                        .iter()
                        .all(|&id| id == parent || id.starts_with(&prefix)),
                "Expected multiple sections in the tree of {parent}"
            );
        }
        ("cross-reference", None, Some(source)) => {
            let (id, block) = paragraph(sections, source)?;
            ensure!(
                !gold.contains(id)
                    && q.gold
                        .iter()
                        .all(|target| block.references.contains(target)),
                "Check the links from {source} to the correct sections"
            );
        }
        _ => bail!("Check the question type, parent, and source"),
    }
    Ok(())
}

pub fn validate(questions: &[Question], sections: &[Section]) -> Result<()> {
    let sections = sections
        .iter()
        .map(|s| (s.section_id.as_str(), s))
        .collect();
    let mut ids = BTreeSet::new();
    let mut texts = BTreeSet::new();
    for q in questions {
        ensure!(
            !q.id.trim().is_empty() && ids.insert(&q.id),
            "Missing or duplicate ID {}",
            q.id
        );
        let text = q.question.trim();
        ensure!(
            !text.is_empty() && texts.insert(text),
            "Missing or duplicate question {}",
            q.id
        );
        check_question(q, &sections).with_context(|| format!("Check question {}", q.id))?;
    }
    for (kind, _) in TYPES {
        ensure!(
            questions.iter().filter(|q| q.kind == kind).count() >= 10,
            "Expected at least 10 questions of type {kind}"
        );
    }
    Ok(())
}

pub fn score(gold: &[String], ranking: &[String]) -> (bool, f64) {
    match ranking.iter().take(10).position(|id| gold.contains(id)) {
        Some(i) => (i < 5, 1.0 / (i + 1) as f64),
        None => (false, 0.0),
    }
}

fn means(rows: &[&Prediction], ranking: fn(&Prediction) -> &[String]) -> (f64, f64) {
    let mut hits = 0;
    let mut sum = 0.0;
    for row in rows {
        let (hit, rr) = score(&row.gold, ranking(row));
        hits += usize::from(hit);
        sum += rr;
    }
    let n = rows.len().max(1) as f64;
    (hits as f64 / n, sum / n)
}

pub fn report(rows: &[Prediction]) -> String {
    let mut table = String::from(
        "| Type | Questions | Flat Hit@5 | Tree Hit@5 | Flat MRR@10 | Tree MRR@10 |\n\
         | --- | ---: | ---: | ---: | ---: | ---: |\n",
    );
    for (kind, label) in std::iter::once(("", "All")).chain(TYPES) {
        let group: Vec<_> = rows
            .iter()
            .filter(|r| kind.is_empty() || r.kind == kind)
            .collect();
        let (fh, fr) = means(&group, |r| &r.baseline);
        let (th, tr) = means(&group, |r| &r.structured);
        table.push_str(&format!(
            "| {label} | {} | {fh:.3} | {th:.3} | {fr:.3} | {tr:.3} |\n",
            group.len()
        ));
    }
    table
}
