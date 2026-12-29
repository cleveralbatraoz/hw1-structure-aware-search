use anyhow::{Result, ensure};
use section_search::corpus;
use serde::Deserialize;
use std::{env, fs, path::Path};

#[derive(Deserialize)]
struct Experiment {
    chapters: Vec<usize>,
}

fn main() -> Result<()> {
    let data = Path::new("data");
    let config: Experiment = toml::from_str(&fs::read_to_string("experiment.toml")?)?;
    let mut args = env::args().skip(1);
    let (chapters, folder) = if let Some(flag) = args.next() {
        ensure!(
            flag == "--chapters",
            "Use --chapters followed by chapter numbers"
        );
        let mut numbers: Vec<usize> = args.map(|s| s.parse()).collect::<Result<_, _>>()?;
        numbers.sort_unstable();
        let name = numbers
            .iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join("-");
        (numbers, data.join("runs").join(name))
    } else {
        (config.chapters, data.to_owned())
    };
    let sections = corpus::build(data, &chapters)?;
    corpus::save(&folder, &sections)?;
    println!(
        "Verified {} section headings against N4950.",
        sections.len()
    );
    Ok(())
}
