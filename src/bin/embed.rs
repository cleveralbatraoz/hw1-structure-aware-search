use anyhow::Result;
use section_search::{encoder::Encoder, experiment::Experiment, model, vectors};
use std::{env, fs, path::Path};

fn main() -> Result<()> {
    let data = Path::new("data");
    let names: Vec<_> = env::args().skip(1).collect();
    let models = model::select(&names)?;
    let run = Experiment::load(data)?;
    fs::create_dir_all(data.join("vectors"))?;
    for model in models {
        eprintln!("Build vectors for {}.", model.id());
        let texts = run.texts(model);
        let vectors = Encoder::load(model)?.encode(&texts)?;
        vectors::write(&model.vector_path(data), model, &texts, &vectors)?;
    }
    Ok(())
}
