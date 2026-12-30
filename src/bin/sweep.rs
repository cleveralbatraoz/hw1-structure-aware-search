use std::{env, fs, path::Path};

use anyhow::Result;
use section_search::{
    chunks,
    encoder::Encoder,
    experiment::{Experiment, Inputs, Settings},
    files,
    model::{self, EmbeddingModel},
    retrieval,
    sweep::{self, Counts},
    vectors,
};

fn counts(encoder: &Encoder, inputs: Inputs<String>) -> Result<sweep::MethodCounts> {
    let count = |texts: &[String]| -> Result<_> {
        Ok(Counts {
            chunks: texts.len(),
            truncated: encoder.truncated(texts)?,
        })
    };
    Ok(sweep::MethodCounts {
        flat: count(inputs.flat)?,
        without_headings: count(inputs.without_headings)?,
        with_headings: count(inputs.with_headings)?,
    })
}

fn run_model(data: &Path, model: &dyn EmbeddingModel, config: &Settings) -> Result<()> {
    let mut run = Experiment::from_settings(data, config)?;
    let saved = vectors::read(&model.vector_path(data), model, &run.texts(model))?;
    let questions = run.split(&saved)?.questions;
    let out = data.join("runs").join(model.id());
    fs::create_dir_all(&out)?;
    let cache = data.join("vectors").join(model.id());
    fs::create_dir_all(&cache)?;
    let mut encoder = Encoder::load(model)?;
    let mut csv = sweep::HEADER.to_owned();
    for &width in &config.sweep_words {
        eprintln!("{}: {width} words per chunk.", model.id());
        run.chunks = chunks::build(&run.sections, width);
        let texts = run.texts(model);
        let counts = counts(&encoder, run.split(&texts)?)?;
        let predictions = if width == config.words_per_chunk {
            retrieval::run(&run, &saved)?
        } else {
            let mut vectors = encoder.encode(&texts[..texts.len() - questions.len()])?;
            vectors.extend_from_slice(questions);
            vectors::write(&cache.join(format!("{width}.bin")), model, &texts, &vectors)?;
            retrieval::run(&run, &vectors)?
        };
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
