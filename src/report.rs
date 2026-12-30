use std::{collections::BTreeMap, num::NonZeroUsize};

use anyhow::{Context, Result, ensure};

use crate::evaluation::{self, Prediction};
use crate::experiment::Inputs;
use crate::model::EmbeddingModel;

pub const HEADER: &str =
    "model,words_per_chunk,method,chunks,truncated,group,questions,hit_at_5,mrr_at_10\n";

#[derive(Clone, Copy, Debug)]
pub struct Counts {
    pub chunks: usize,
    pub truncated: usize,
}

pub struct MethodCounts {
    pub flat: Counts,
    pub without_headings: Counts,
    pub with_headings: Counts,
}

impl From<Inputs<'_, bool>> for MethodCounts {
    fn from(inputs: Inputs<'_, bool>) -> Self {
        let count = |flags: &[bool]| Counts {
            chunks: flags.len(),
            truncated: flags.iter().filter(|&&flag| flag).count(),
        };
        Self {
            flat: count(inputs.flat),
            without_headings: count(inputs.without_headings),
            with_headings: count(inputs.with_headings),
        }
    }
}

type Ranking = fn(&Prediction) -> &[String];

const METHODS: [(&str, Ranking); 3] = [
    ("flat", |r| &r.baseline),
    ("tree", |r| &r.without_headings),
    ("tree_with_headings", |r| &r.structured),
];

#[derive(Clone, Copy, Debug)]
pub struct Summary {
    model: &'static str,
    label: &'static str,
    width: NonZeroUsize,
    group: &'static str,
    questions: usize,
    counts: [Counts; METHODS.len()],
    scores: [(f64, f64); METHODS.len()],
}

impl Summary {
    fn key(&self) -> (&'static str, NonZeroUsize, &'static str) {
        (self.model, self.width, self.group)
    }

    fn add(&mut self, other: &Self) {
        self.questions += other.questions;
        for (total, count) in self.counts.iter_mut().zip(other.counts) {
            total.chunks += count.chunks;
            total.truncated += count.truncated;
        }
        for ((hit, mrr), (h, r)) in self.scores.iter_mut().zip(other.scores) {
            *hit += h;
            *mrr += r;
        }
    }
}

pub fn summaries(
    model: &dyn EmbeddingModel,
    width: NonZeroUsize,
    predictions: &[Prediction],
    counts: &MethodCounts,
) -> Vec<Summary> {
    evaluation::groups(predictions)
        .map(|(group, subset)| Summary {
            model: model.id(),
            label: model.label(),
            width,
            group,
            questions: subset.len(),
            counts: [counts.flat, counts.without_headings, counts.with_headings],
            scores: METHODS.map(|(_, ranking)| evaluation::means(&subset, ranking)),
        })
        .collect()
}

pub fn average(reports: &[Vec<Summary>]) -> Result<Vec<Summary>> {
    let (first, rest) = reports.split_first().context("No reports to compare")?;
    ensure!(!first.is_empty(), "Empty report");
    ensure!(
        reports.iter().flatten().all(|row| row.questions > 0),
        "Empty question group"
    );
    let mut positions = BTreeMap::new();
    for (i, row) in first.iter().enumerate() {
        ensure!(positions.insert(row.key(), i).is_none(), "Duplicate result");
    }
    let mut totals = first.clone();
    for report in rest {
        ensure!(report.len() == first.len(), "Different result counts");
        let mut remaining = positions.clone();
        for row in report {
            let i = remaining
                .remove(&row.key())
                .context("Unexpected or duplicate result")?;
            totals[i].add(row);
        }
    }
    for row in &mut totals {
        for (hit, mrr) in &mut row.scores {
            *hit /= reports.len() as f64;
            *mrr /= reports.len() as f64;
        }
    }
    Ok(totals)
}

pub fn csv(results: &[Summary]) -> String {
    let mut text = HEADER.to_owned();
    for row in results {
        let Summary {
            model,
            width,
            group,
            questions,
            counts,
            scores,
            ..
        } = *row;
        for (((method, _), count), (hit, mrr)) in METHODS.into_iter().zip(counts).zip(scores) {
            let Counts { chunks, truncated } = count;
            text.push_str(&format!(
                "{model},{width},{method},{chunks},{truncated},{group},{questions},{hit:.8},{mrr:.8}\n"
            ));
        }
    }
    text
}

pub fn table(results: &[Summary]) -> String {
    let mut sorted: Vec<_> = results.iter().filter(|r| r.group == "All").collect();
    sorted.sort_by_key(|row| row.width);
    let mut text = String::from(
        "| Words | Model | Flat Hit@5 | Flat MRR@10 | Tree Hit@5 | Tree MRR@10 | Tree + headings Hit@5 | Tree + headings MRR@10 |\n\
         | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |\n",
    );
    for row in sorted {
        text.push_str(&format!("| {} | {} |", row.width, row.label));
        for (hit, mrr) in row.scores {
            text.push_str(&format!(" {hit:.3} | {mrr:.3} |"));
        }
        text.push('\n');
    }
    text
}

#[cfg(test)]
mod tests {
    use super::{Counts, HEADER, MethodCounts, Summary, average, csv, summaries, table};
    use crate::evaluation::Prediction;
    use crate::model::{BgeM3, EmbeddingModel, MultilingualE5Small};

    fn example(kind: &str, answer: &str) -> Prediction {
        Prediction {
            id: "1".into(),
            kind: kind.into(),
            gold: vec![answer.into()],
            baseline: vec!["b".into()],
            without_headings: vec!["b".into(), "a".into()],
            structured: vec!["a".into()],
        }
    }

    fn report(model: &dyn EmbeddingModel, width: usize, local: &[&str]) -> Vec<Summary> {
        let mut rows: Vec<_> = local.iter().map(|id| example("local", id)).collect();
        rows.push(example("hierarchical", "a"));
        rows.push(example("cross-reference", "a"));
        let counts = MethodCounts {
            flat: Counts {
                chunks: 3,
                truncated: 2,
            },
            without_headings: Counts {
                chunks: 4,
                truncated: 0,
            },
            with_headings: Counts {
                chunks: 4,
                truncated: 1,
            },
        };
        summaries(model, width.try_into().unwrap(), &rows, &counts)
    }

    #[test]
    fn show_only_the_totals_in_model_order_for_each_size() {
        let results = [
            report(&MultilingualE5Small, 96, &["a"]),
            report(&MultilingualE5Small, 32, &["a"]),
            report(&BgeM3, 96, &["a"]),
            report(&BgeM3, 32, &["a"]),
        ]
        .concat();
        assert_eq!(
            table(&results),
            "| Words | Model | Flat Hit@5 | Flat MRR@10 | Tree Hit@5 | Tree MRR@10 | Tree + headings Hit@5 | Tree + headings MRR@10 |\n\
             | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |\n\
             | 32 | E5 Small | 0.000 | 0.000 | 1.000 | 0.500 | 1.000 | 1.000 |\n\
             | 32 | BGE-M3 | 0.000 | 0.000 | 1.000 | 0.500 | 1.000 | 1.000 |\n\
             | 96 | E5 Small | 0.000 | 0.000 | 1.000 | 0.500 | 1.000 | 1.000 |\n\
             | 96 | BGE-M3 | 0.000 | 0.000 | 1.000 | 0.500 | 1.000 | 1.000 |\n"
        );
    }

    #[test]
    fn give_each_corpus_equal_weight_and_sum_counts() {
        let small = report(&BgeM3, 32, &["a"]);
        let mut large = report(&BgeM3, 32, &["a", "b", "b"]);
        large.reverse();
        let means = average(&[small, large]).unwrap();
        assert_eq!(means[1].scores[0].0, 1.0 / 3.0);
        let text = csv(&means);
        assert!(text.starts_with(HEADER));
        assert_eq!(
            text.lines().skip(4).take(3).collect::<Vec<_>>(),
            [
                "bge-m3,32,flat,6,4,Local,4,0.33333333,0.33333333",
                "bge-m3,32,tree,8,0,Local,4,1.00000000,0.66666667",
                "bge-m3,32,tree_with_headings,8,2,Local,4,0.66666667,0.66666667",
            ]
        );
    }

    #[test]
    fn reject_empty_incomplete_and_duplicate_reports() {
        let rows = report(&BgeM3, 32, &["a"]);
        let mut duplicate = rows.clone();
        duplicate[0] = duplicate[1];
        assert!(average(&[]).is_err());
        assert!(average(&[vec![]]).is_err());
        assert!(average(&[report(&BgeM3, 32, &[])]).is_err());
        assert!(average(&[rows.clone(), rows[1..].to_vec()]).is_err());
        assert!(average(&[rows.clone(), duplicate]).is_err());
        assert!(average(&[rows, report(&BgeM3, 96, &["a"])]).is_err());
    }
}
