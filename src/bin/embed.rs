use anyhow::Result;
use section_search::{
    cache::Cache,
    experiment::{Experiment, Settings},
    model,
};
use std::{env, path::Path};

fn main() -> Result<()> {
    let data = Path::new("data");
    let names: Vec<_> = env::args().skip(1).collect();
    let models = model::select(&names)?;
    let config = Settings::load()?;
    let run = Experiment::from_settings(data, &config)?;
    for model in models {
        Cache::new(data, model).get(&run, config.words_per_chunk, None)?;
    }
    Ok(())
}
