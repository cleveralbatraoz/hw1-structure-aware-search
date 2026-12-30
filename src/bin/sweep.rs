use std::{env, fs, path::Path};

use anyhow::Result;
use section_search::{
    cache::Cache,
    chunks,
    experiment::{Experiment, Settings},
    files,
    model::{self, EmbeddingModel},
    retrieval, sweep,
    vectors::Embeddings,
};

fn run_model(data: &Path, model: &dyn EmbeddingModel, config: &Settings) -> Result<()> {
    let mut run = Experiment::from_settings(data, config)?;
    let mut cache = Cache::new(data, model);
    let reference = cache.get(&run, config.words_per_chunk, None)?;
    let out = data.join("runs").join(model.id());
    fs::create_dir_all(&out)?;
    let mut csv = sweep::HEADER.to_owned();
    for &width in &config.sweep_words {
        run.chunks = chunks::build(&run.sections, width);
        let extra: Embeddings;
        let saved = if width == config.words_per_chunk {
            &reference
        } else {
            extra = cache.get(&run, width, Some(&reference))?;
            &extra
        };
        let predictions = retrieval::run(&run, &saved.vectors)?;
        let counts = sweep::MethodCounts::from(run.split(&saved.truncated)?);
        files::write_json(&out.join(format!("{width}.json")), &predictions)?;
        let result = sweep::rows(model.id(), width, &predictions, &counts);
        print!("{result}");
        csv.push_str(&result);
        fs::write(out.join("metrics.csv"), &csv)?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let config = Settings::load()?;
    let names: Vec<_> = env::args().skip(1).collect();
    for model in model::select(&names)? {
        run_model(Path::new("data"), model, &config)?;
    }
    Ok(())
}
