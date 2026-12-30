use std::{collections::BTreeMap, fmt::Write, fs, path::Path};

use anyhow::Result;
use section_search::{
    evaluation::{Question, score},
    experiment::{Experiment, Run},
    model::{EmbeddingModel, MODELS},
    search::{self, Aggregation},
    vectors,
};

#[derive(Default)]
struct Mean {
    corpora: usize,
    questions: usize,
    hits: f64,
    reciprocal_rank: f64,
}

impl Mean {
    fn add(&mut self, questions: usize, hits: f64, reciprocal_rank: f64) {
        self.corpora += 1;
        self.questions += questions;
        self.hits += hits;
        self.reciprocal_rank += reciprocal_rank;
    }

    fn scores(&self) -> (f64, f64) {
        let n = self.corpora as f64;
        (self.hits / n, self.reciprocal_rank / n)
    }
}

#[derive(Default)]
struct Report {
    metrics: String,
    rankings: String,
    means: BTreeMap<String, Mean>,
}

impl Report {
    fn record(
        &mut self,
        corpus: &str,
        key: &str,
        questions: &[Question],
        rankings: &[Vec<String>],
    ) -> Result<()> {
        assert_eq!(questions.len(), rankings.len());
        let mut hits = 0;
        let mut sum = 0.0;
        for (question, ids) in questions.iter().zip(rankings) {
            let (hit, rr) = score(&question.gold, ids);
            hits += usize::from(hit);
            sum += rr;
            let rank = ids
                .iter()
                .position(|id| question.gold.contains(id))
                .map_or_else(|| "Miss".to_owned(), |i| (i + 1).to_string());
            writeln!(
                self.rankings,
                "{corpus},{key},{},{},{rank},{}",
                question.id,
                question.kind,
                ids.join(" ")
            )?;
        }
        let n = questions.len();
        let hit = hits as f64 / n as f64;
        let mrr = sum / n as f64;
        self.means
            .entry(key.to_owned())
            .or_default()
            .add(n, hit, mrr);
        writeln!(self.metrics, "{corpus},{key},{n},{hit:.8},{mrr:.8}")?;
        Ok(())
    }

    fn save(&self, dir: &Path) -> Result<()> {
        fs::create_dir_all(dir)?;
        let keys = "model,words_per_chunk,headings,aggregation";
        let header = format!("{keys},questions,hit_at_5,mrr_at_10\n");
        let mut means = header.clone();
        for (key, mean) in &self.means {
            let (hit, mrr) = mean.scores();
            writeln!(means, "{key},{},{hit:.8},{mrr:.8}", mean.questions)?;
        }
        fs::write(dir.join("mean.csv"), means)?;
        fs::write(
            dir.join("metrics.csv"),
            format!("corpus,{header}{}", self.metrics),
        )?;
        fs::write(
            dir.join("rankings.csv"),
            format!(
                "corpus,{keys},question_id,group,rank,section_ids\n{}",
                self.rankings
            ),
        )?;
        Ok(())
    }
}

fn variants(parent_weight: f32) -> [(&'static str, Aggregation); 3] {
    [
        ("direct", Aggregation::Direct),
        ("upward", Aggregation::Upward),
        (
            "bidirectional",
            Aggregation::Bidirectional { parent_weight },
        ),
    ]
}

fn evaluate(
    data: &Path,
    run: &Run<'_>,
    model: &dyn EmbeddingModel,
    report: &mut Report,
) -> Result<()> {
    let path = model.vector_path(data, run.corpus, run.width);
    let saved = vectors::read(&path, model, &run.texts(model))?;
    let inputs = run.split(&saved.vectors)?;
    for (headings, passages) in [
        (false, inputs.without_headings),
        (true, inputs.with_headings),
    ] {
        for (method, aggregation) in variants(run.parent_weight) {
            let rankings: Vec<_> = inputs
                .questions
                .iter()
                .map(|query| {
                    search::tree(
                        run.sections,
                        &run.chunks.tree,
                        passages,
                        query,
                        aggregation,
                        10,
                    )
                })
                .collect();
            let key = format!("{},{},{headings},{method}", model.id(), run.width);
            report.record(run.corpus, &key, run.questions, &rankings)?;
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    let data = Path::new("data");
    let mut report = Report::default();
    for experiment in Experiment::load_all(data)? {
        for run in experiment.runs() {
            for model in MODELS {
                evaluate(data, &run, model, &mut report)?;
            }
        }
    }
    let out = data.join("runs/aggregation");
    report.save(&out)?;
    println!("See the scores and rankings in {}.", out.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Aggregation, Mean, variants};

    #[test]
    fn use_the_parent_weight_only_in_the_downward_pass() {
        let methods = variants(0.25);
        assert_eq!(
            methods,
            [
                ("direct", Aggregation::Direct),
                ("upward", Aggregation::Upward),
                (
                    "bidirectional",
                    Aggregation::Bidirectional {
                        parent_weight: 0.25
                    }
                ),
            ]
        );
    }

    #[test]
    fn give_each_corpus_the_same_weight() {
        let mut mean = Mean::default();
        mean.add(30, 0.8, 0.5);
        mean.add(60, 0.2, 0.0);
        assert_eq!(mean.scores(), (0.5, 0.25));
        assert_eq!(mean.questions, 90);
    }
}
