use std::{env, path::Path};

use anyhow::{Result, ensure};
use section_search::{
    cache::Cache,
    encoder::Encoder,
    experiment::{Experiment, Settings},
    model::MODELS,
    retrieval::Index,
};

fn main() -> Result<()> {
    let questions: Vec<_> = env::args().skip(1).collect();
    ensure!(
        !questions.is_empty() && questions.iter().all(|q| !q.trim().is_empty()),
        "Supply at least one question"
    );
    let data = Path::new("data");
    let settings = Settings::load()?;
    let run = Experiment::from_settings(data, &settings)?;
    for model in MODELS {
        let saved = Cache::new(data, model).get(&run, settings.words_per_chunk, None)?;
        let index = Index::new(&run, &saved.vectors)?;
        let texts: Vec<_> = questions.iter().map(|q| model.query(q)).collect();
        println!("{}", model.id());
        for (text, query) in questions.iter().zip(Encoder::load(model)?.encode(&texts)?) {
            let ranks = index.rank(&query);
            println!("{text}\nFlat  {}", ranks.flat.join(" "));
            println!("Tree  {}", ranks.without_headings.join(" "));
            println!("Tree + headings  {}", ranks.with_headings.join(" "));
        }
    }
    Ok(())
}
