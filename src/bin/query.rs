use std::{env, path::Path};

use anyhow::{Result, ensure};
use section_search::{
    encoder::Encoder, experiment::Experiment, model::MODELS, retrieval::Index, vectors,
};

fn main() -> Result<()> {
    let questions: Vec<_> = env::args().skip(1).collect();
    ensure!(
        !questions.is_empty() && questions.iter().all(|q| !q.trim().is_empty()),
        "Supply at least one question"
    );
    let data = Path::new("data");
    let run = Experiment::load(data)?;
    for model in MODELS {
        let saved = vectors::read(&model.vector_path(data), model, &run.texts(model))?;
        let (index, _) = Index::split(&run, &saved)?;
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
