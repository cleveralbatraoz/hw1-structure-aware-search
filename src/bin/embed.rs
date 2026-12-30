use anyhow::Result;
use section_search::{cache::Cache, experiment::Experiment, model};
use std::{env, path::Path};

fn main() -> Result<()> {
    let data = Path::new("data");
    let names: Vec<_> = env::args().skip(1).collect();
    let models = model::select(&names)?;
    let experiments = Experiment::load_all(data)?;
    for model in models {
        let mut cache = Cache::new(data, model);
        for run in experiments.iter().flat_map(Experiment::runs) {
            cache.get(&run)?;
        }
    }
    Ok(())
}
