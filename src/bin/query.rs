use std::{env, path::Path};

use anyhow::{Result, ensure};
use section_search::{experiment::Experiment, retrieval::Index, vectors};

fn main() -> Result<()> {
    let questions: Vec<_> = env::args().skip(1).collect();
    ensure!(
        !questions.is_empty() && questions.iter().all(|q| !q.trim().is_empty()),
        "Supply at least one question"
    );
    let data = Path::new("data");
    let run = Experiment::load(data)?;
    let saved = vectors::read(&data.join("vectors.bin"), &run.texts())?;
    let (index, _) = Index::split(&run, &saved)?;
    let texts: Vec<_> = questions.iter().map(String::as_str).collect();
    for (text, query) in texts.iter().zip(vectors::compute(&texts)?) {
        let ranks = index.rank(&query);
        println!("{text}\nFlat  {}", ranks.flat.join(" "));
        println!("Tree  {}", ranks.without_headings.join(" "));
        println!("Tree + headings  {}", ranks.with_headings.join(" "));
    }
    Ok(())
}
