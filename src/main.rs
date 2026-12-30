use std::{env, fs, path::Path};

use anyhow::{Result, ensure};
use section_search::{
    corpus, evaluation, experiment::Experiment, files, model::MODELS, retrieval, vectors,
};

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

fn evaluate(data: &Path) -> Result<()> {
    let run = Experiment::load(data)?;
    corpus::save(data, &run.sections)?;
    files::write_json(&data.join("chunks.json"), &run.chunks)?;
    let output = data.join("runs");
    fs::create_dir_all(&output)?;
    for model in MODELS {
        let vectors = vectors::read(&model.vector_path(data), model, &run.texts(model))?;
        let rows = retrieval::run(&run, &vectors)?;
        files::write_json(&output.join(format!("{}.json", model.id())), &rows)?;
        println!("{}", evaluation::model_report(model.id(), &rows));
    }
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
        evaluate(data)
    }
}
