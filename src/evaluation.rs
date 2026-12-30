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
    pub without_headings: Vec<String>,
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

pub fn means(rows: &[&Prediction], ranking: fn(&Prediction) -> &[String]) -> (f64, f64) {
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

pub fn model_report(model: &str, rows: &[Prediction]) -> String {
    format!("### {model}\n\nHit@5 / MRR@10\n\n{}", report(rows))
}

pub fn groups(rows: &[Prediction]) -> impl Iterator<Item = (&'static str, Vec<&Prediction>)> {
    std::iter::once(("", "All"))
        .chain(TYPES)
        .map(move |(kind, label)| {
            let group = rows
                .iter()
                .filter(|r| kind.is_empty() || r.kind == kind)
                .collect();
            (label, group)
        })
}

fn report(rows: &[Prediction]) -> String {
    let mut table = String::from(
        "| Type | Questions | Flat | Tree | Tree + headings |\n\
         | --- | ---: | ---: | ---: | ---: |\n",
    );
    for (label, group) in groups(rows) {
        let (fh, fr) = means(&group, |r| &r.baseline);
        let (th, tr) = means(&group, |r| &r.without_headings);
        let (hh, hr) = means(&group, |r| &r.structured);
        table.push_str(&format!(
            "| {label} | {} | {fh:.3} / {fr:.3} | {th:.3} / {tr:.3} | {hh:.3} / {hr:.3} |\n",
            group.len()
        ));
    }
    table
}

#[cfg(test)]
mod tests {
    use super::{Prediction, Question, report, score, validate};
    use crate::domain::{Block, Section};

    #[test]
    fn check_rank_limits() {
        let ranking: Vec<_> = (1..=11).map(|i| i.to_string()).collect();
        let result = |id: &str| score(&[id.into()], &ranking);
        assert_eq!(result("1"), (true, 1.0));
        assert_eq!(result("5"), (true, 0.2));
        assert_eq!(result("6"), (false, 1.0 / 6.0));
        assert_eq!(result("10"), (false, 0.1));
        assert_eq!(result("11"), (false, 0.0));
        assert_eq!(result("unknown"), (false, 0.0));
        assert_eq!(score(&["8".into(), "2".into()], &ranking), (true, 0.5));
    }

    #[test]
    fn count_each_question_once() {
        let prediction = |kind: &str, id: &str| Prediction {
            id: id.into(),
            kind: kind.into(),
            gold: vec![id.into()],
            baseline: vec!["a".into(), "b".into()],
            structured: vec!["b".into()],
            without_headings: vec!["c".into(), "a".into(), "b".into()],
        };
        let table = report(&[
            prediction("local", "a"),
            prediction("hierarchical", "b"),
            prediction("cross-reference", "c"),
        ]);
        assert!(table.contains("| All | 3 | 0.667 / 0.500 | 1.000 / 0.611 | 0.333 / 0.333 |"));
        assert!(table.contains("| Local | 1 | 1.000 / 1.000 | 1.000 / 0.500 | 0.000 / 0.000 |"));
        assert!(
            table.contains("| Hierarchical | 1 | 1.000 / 0.500 | 1.000 / 0.333 | 1.000 / 1.000 |")
        );
        assert!(
            table.contains(
                "| Cross-reference | 1 | 0.000 / 0.000 | 1.000 / 1.000 | 0.000 / 0.000 |"
            )
        );
    }

    #[test]
    fn check_the_evidence_and_links() {
        let section = |id: &str| Section {
            section_id: id.into(),
            blocks: vec![Block {
                kind: "para".into(),
                number: Some(1),
                references: vec!["1.2".into()],
                ..Default::default()
            }],
            ..Default::default()
        };
        let mut sections = [section("1"), section("1.1"), section("1.2")];
        let mut questions = Vec::new();
        for i in 0..10 {
            for kind in ["local", "hierarchical", "cross-reference"] {
                let mut q = Question {
                    id: format!("{kind}-{i}"),
                    kind: kind.into(),
                    question: format!("What is the rule for {kind} case {i}?"),
                    gold: vec!["1.2".into()],
                    evidence: vec!["1.2/1".into()],
                    source: None,
                    parent: None,
                };
                if kind == "hierarchical" {
                    q.parent = Some("1".into());
                    q.gold.push("1.1".into());
                    q.evidence.push("1.1/1".into());
                } else if kind == "cross-reference" {
                    q.source = Some("1.1/1".into());
                }
                questions.push(q);
            }
        }
        validate(&questions, &sections).unwrap();
        assert!(validate(&questions[1..], &sections).is_err());
        let mut missing = questions.clone();
        missing[0].evidence = vec!["1.2/2".into()];
        assert!(validate(&missing, &sections).is_err());
        let mut unrelated = questions.clone();
        unrelated[1].parent = Some("1.1".into());
        assert!(validate(&unrelated, &sections).is_err());
        sections[1].blocks[0].references.clear();
        assert!(validate(&questions, &sections).is_err());
    }
}
