use std::{env, path::Path};

use anyhow::{Result, ensure};
use section_search::{
    cache::Cache, encoder::Encoder, experiment::Experiment, model::MODELS, retrieval::Index,
};

fn main() -> Result<()> {
    let questions: Vec<_> = env::args().skip(1).collect();
    ensure!(
        !questions.is_empty() && questions.iter().all(|q| !q.trim().is_empty()),
        "Supply at least one question"
    );
    let data = Path::new("data");
    let experiments = Experiment::load_all(data)?;
    for model in MODELS {
        let texts: Vec<_> = questions.iter().map(|q| model.query(q)).collect();
        let queries = Encoder::load(model)?.encode(&texts)?;
        let mut cache = Cache::new(data, model);
        for run in experiments.iter().flat_map(Experiment::runs) {
            let saved = cache.get(&run)?;
            let index = Index::new(&run, &saved.vectors)?;
            println!("{} · {} · {} words", run.corpus, model.label(), run.width);
            for (text, query) in questions.iter().zip(&queries) {
                let ranks = index.rank(query);
                println!("{text}\nFlat  {}", ranks.flat.join(" "));
                println!("Tree  {}", ranks.without_headings.join(" "));
                println!("Tree + headings  {}", ranks.with_headings.join(" "));
            }
        }
    }
    Ok(())
}
