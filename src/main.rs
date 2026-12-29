use std::{env, fs, path::Path};

use anyhow::{Result, ensure};
use section_search::{corpus, evaluation, experiment::Experiment, files, retrieval, vectors};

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

fn evaluate(data: &Path, output: &Path) -> Result<()> {
    let run = Experiment::load(data)?;
    corpus::save(data, &run.sections)?;
    files::write_json(&data.join("chunks.json"), &run.chunks)?;
    let texts = run.texts();
    let cache = data.join("vectors.bin");
    let vectors = if cache.is_file() {
        vectors::read(&cache, &texts)?
    } else {
        let fresh = vectors::compute(&texts)?;
        vectors::write(&cache, &texts, &fresh)?;
        fresh
    };
    let rows = retrieval::run(&run, &vectors)?;
    let table = evaluation::report(&rows);
    fs::create_dir_all(output)?;
    files::write_json(&output.join("rankings.json"), &rows)?;
    fs::write(output.join("metrics.md"), &table)?;
    print!("{table}");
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
        evaluate(data, Path::new("results"))
    }
}
