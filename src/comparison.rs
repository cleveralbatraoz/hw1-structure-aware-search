use std::{fs, path::Path};

use anyhow::Result;

use crate::{
    cache::Cache,
    corpus,
    experiment::{Experiment, Run},
    files,
    model::EmbeddingModel,
    report::{self, MethodCounts, Summary},
    retrieval,
};

pub struct Results {
    pub table: String,
    pub csv: String,
}

pub fn evaluate(data: &Path, models: &[&dyn EmbeddingModel]) -> Result<Results> {
    let experiment = Experiment::load(data)?;
    corpus::save(data, &experiment.sections)?;
    let runs: Vec<_> = experiment.runs().collect();
    let chunks = data.join("chunks");
    fs::create_dir_all(&chunks)?;
    for run in &runs {
        files::write_json(&chunks.join(format!("{}.json", run.width)), &run.chunks)?;
    }

    compare(data, &data.join("runs"), &runs, models)
}

pub fn compare(
    data: &Path,
    output: &Path,
    runs: &[Run<'_>],
    models: &[&dyn EmbeddingModel],
) -> Result<Results> {
    let mut summaries = Vec::new();
    let mut csv = report::HEADER.to_owned();
    for &model in models {
        let out = output.join(model.id());
        fs::create_dir_all(&out)?;
        let mut cache = Cache::new(data, model);
        let mut metrics = String::new();
        for run in runs {
            let saved = cache.get(run)?;
            let predictions = retrieval::run(run, &saved.vectors)?;
            let counts = MethodCounts::from(run.split(&saved.truncated)?);
            summaries.push(Summary::new(model.label(), run.width, &predictions));
            metrics.push_str(&report::rows(model.id(), run.width, &predictions, &counts));
            files::write_json(&out.join(format!("{}.json", run.width)), &predictions)?;
        }
        fs::write(
            out.join("metrics.csv"),
            format!("{}{metrics}", report::HEADER),
        )?;
        csv.push_str(&metrics);
    }
    Ok(Results {
        table: report::table(&summaries),
        csv,
    })
}
