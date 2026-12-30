use std::num::NonZeroUsize;

use crate::evaluation::{self, Prediction};
use crate::experiment::Inputs;

pub const HEADER: &str =
    "model,words_per_chunk,method,chunks,truncated,group,questions,hit_at_5,mrr_at_10\n";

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

pub struct Summary {
    model: String,
    width: NonZeroUsize,
    scores: [(f64, f64); METHODS.len()],
}

impl Summary {
    pub fn new(model: &str, width: NonZeroUsize, rows: &[Prediction]) -> Self {
        let all: Vec<_> = rows.iter().collect();
        Self {
            model: model.to_owned(),
            width,
            scores: METHODS.map(|(_, ranking)| evaluation::means(&all, ranking)),
        }
    }
}

pub fn table(results: &[Summary]) -> String {
    let mut sorted: Vec<_> = results.iter().collect();
    sorted.sort_by_key(|row| row.width);
    let mut text = String::from(
        "| Words | Model | Flat | Tree | Tree + headings |\n\
         | ---: | --- | ---: | ---: | ---: |\n",
    );
    for row in sorted {
        text.push_str(&format!("| {} | {} |", row.width, row.model));
        for (hit, mrr) in row.scores {
            text.push_str(&format!(" {hit:.3} / {mrr:.3} |"));
        }
        text.push('\n');
    }
    text
}

pub fn rows(
    model: &str,
    width: NonZeroUsize,
    predictions: &[Prediction],
    counts: &MethodCounts,
) -> String {
    let counts = [
        &counts.flat,
        &counts.without_headings,
        &counts.with_headings,
    ];
    let mut csv = String::new();
    for (group, subset) in evaluation::groups(predictions) {
        for ((method, ranking), counts) in METHODS.into_iter().zip(counts) {
            let (hit, mrr) = evaluation::means(&subset, ranking);
            let Counts { chunks, truncated } = counts;
            let n = subset.len();
            csv.push_str(&format!(
                "{model},{width},{method},{chunks},{truncated},{group},{n},{hit:.8},{mrr:.8}\n"
            ));
        }
    }
    csv
}

#[cfg(test)]
mod tests {
    use super::{Counts, MethodCounts, Summary, rows, table};
    use crate::evaluation::Prediction;

    fn example() -> Prediction {
        Prediction {
            id: "1".into(),
            kind: "local".into(),
            gold: vec!["a".into()],
            baseline: vec!["b".into()],
            without_headings: vec!["b".into(), "a".into()],
            structured: vec!["a".into()],
        }
    }

    #[test]
    fn keep_the_model_order_for_each_chunk_size() {
        let summary =
            |model, width: usize| Summary::new(model, width.try_into().unwrap(), &[example()]);
        let results = [
            summary("Z", 96),
            summary("Z", 32),
            summary("A", 96),
            summary("A", 32),
        ];
        assert_eq!(
            table(&results),
            "| Words | Model | Flat | Tree | Tree + headings |\n\
             | ---: | --- | ---: | ---: | ---: |\n\
             | 32 | Z | 0.000 / 0.000 | 1.000 / 0.500 | 1.000 / 1.000 |\n\
             | 32 | A | 0.000 / 0.000 | 1.000 / 0.500 | 1.000 / 1.000 |\n\
             | 96 | Z | 0.000 / 0.000 | 1.000 / 0.500 | 1.000 / 1.000 |\n\
             | 96 | A | 0.000 / 0.000 | 1.000 / 0.500 | 1.000 / 1.000 |\n"
        );
    }

    #[test]
    fn report_the_scores_and_truncation_count_for_each_method() {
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
        let csv = rows("example", 32.try_into().unwrap(), &[example()], &counts);
        assert_eq!(
            csv.lines().take(3).collect::<Vec<_>>(),
            [
                "example,32,flat,3,2,All,1,0.00000000,0.00000000",
                "example,32,tree,4,0,All,1,1.00000000,0.50000000",
                "example,32,tree_with_headings,4,1,All,1,1.00000000,1.00000000",
            ]
        );
    }
}
