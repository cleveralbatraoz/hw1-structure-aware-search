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

pub fn rows(
    model: &str,
    width: NonZeroUsize,
    predictions: &[Prediction],
    counts: &MethodCounts,
) -> String {
    let methods: [(&str, Ranking, &Counts); 3] = [
        ("flat", |r| &r.baseline, &counts.flat),
        ("tree", |r| &r.without_headings, &counts.without_headings),
        (
            "tree_with_headings",
            |r| &r.structured,
            &counts.with_headings,
        ),
    ];
    let mut csv = String::new();
    for (group, subset) in evaluation::groups(predictions) {
        for (method, ranking, counts) in methods {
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
    use super::{Counts, MethodCounts, rows};
    use crate::evaluation::Prediction;

    #[test]
    fn report_the_scores_and_truncation_count_for_each_method() {
        let row = Prediction {
            id: "1".into(),
            kind: "local".into(),
            gold: vec!["a".into()],
            baseline: vec!["b".into()],
            without_headings: vec!["b".into(), "a".into()],
            structured: vec!["a".into()],
        };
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
        let csv = rows("example", 32.try_into().unwrap(), &[row], &counts);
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
