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
    pub corpora: Vec<(String, Vec<Summary>)>,
    pub mean: Vec<Summary>,
}

impl Results {
    pub fn csv(&self) -> String {
        let mut csv = format!("corpus,{}", report::HEADER);
        for (id, rows) in &self.corpora {
            for line in report::csv(rows).lines().skip(1) {
                csv.push_str(&format!("{id},{line}\n"));
            }
        }
        csv
    }

    pub fn save(&self, out: &Path) -> Result<()> {
        fs::write(out.join("metrics.csv"), self.csv())?;
        fs::write(out.join("mean.csv"), report::csv(&self.mean))?;
        for (id, rows) in &self.corpora {
            fs::write(out.join(id).join("metrics.csv"), report::csv(rows))?;
        }
        Ok(())
    }
}

pub fn evaluate(data: &Path, models: &[&dyn EmbeddingModel]) -> Result<Results> {
    let experiments = Experiment::load_all(data)?;
    compare(data, data, &experiments, models)
}

pub fn compare(
    data: &Path,
    output: &Path,
    experiments: &[Experiment],
    models: &[&dyn EmbeddingModel],
) -> Result<Results> {
    let reports = experiments
        .iter()
        .map(|experiment| compare_corpus(data, output, experiment, models))
        .collect::<Result<Vec<_>>>()?;
    let mean = report::average(&reports)?;
    let corpora = experiments
        .iter()
        .map(|exp| exp.id.clone())
        .zip(reports)
        .collect();
    Ok(Results { corpora, mean })
}

fn compare_corpus(
    data: &Path,
    output: &Path,
    experiment: &Experiment,
    models: &[&dyn EmbeddingModel],
) -> Result<Vec<Summary>> {
    let runs: Vec<_> = experiment.runs().collect();
    let out = output.join("runs").join(&experiment.id);
    fs::create_dir_all(&out)?;
    files::write_json(&out.join("sections.json"), &experiment.sections)?;
    save_structure(output, experiment, &runs)?;
    let mut summaries = Vec::new();
    for &model in models {
        let folder = out.join(model.id());
        fs::create_dir_all(&folder)?;
        let mut cache = Cache::new(data, model);
        for run in &runs {
            let saved = cache.get(run)?;
            let predictions = retrieval::run(run, &saved.vectors)?;
            let counts = MethodCounts::from(run.split(&saved.truncated)?);
            summaries.extend(report::summaries(model, run.width, &predictions, &counts));
            files::write_json(&folder.join(format!("{}.json", run.width)), &predictions)?;
        }
    }
    Ok(summaries)
}

fn save_structure(output: &Path, experiment: &Experiment, runs: &[Run<'_>]) -> Result<()> {
    let id = &experiment.id;
    let outlines = output.join("outlines");
    fs::create_dir_all(&outlines)?;
    fs::write(
        outlines.join(format!("{id}.md")),
        corpus::outline(&experiment.sections),
    )?;
    let chunks = output.join("chunks").join(id);
    fs::create_dir_all(&chunks)?;
    for run in runs {
        files::write_json(&chunks.join(format!("{}.json", run.width)), &run.chunks)?;
    }
    Ok(())
}
