use std::{env, fs, path::Path};

use anyhow::{Result, ensure};
use section_search::{comparison, corpus, model::MODELS};

fn export_chapters(data: &Path, args: impl Iterator<Item = String>) -> Result<()> {
    let mut chapters: Vec<usize> = args.map(|s| s.parse()).collect::<Result<_, _>>()?;
    chapters.sort_unstable();
    let name = chapters
        .iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join("-");
    let sections = corpus::build(data, &chapters)?;
    corpus::save(&data.join("runs").join(name), &sections)?;
    println!(
        "Verified {} section headings against N4950.",
        sections.len()
    );
    Ok(())
}

fn main() -> Result<()> {
    let data = Path::new("data");
    let mut args = env::args().skip(1);
    if let Some(flag) = args.next() {
        ensure!(
            flag == "--chapters",
            "Use --chapters followed by chapter numbers"
        );
        export_chapters(data, args)
    } else {
        let results = comparison::evaluate(data, &MODELS)?;
        fs::write(data.join("runs").join("metrics.csv"), results.csv)?;
        println!("Hit@5 / MRR@10\n\n{}", results.table);
        Ok(())
    }
}
