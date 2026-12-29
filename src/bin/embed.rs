use anyhow::Result;
use section_search::{experiment::Experiment, vectors};
use std::path::Path;

fn main() -> Result<()> {
    let data = Path::new("data");
    let run = Experiment::load(data)?;
    let texts = run.texts();
    let vectors = vectors::compute(&texts)?;
    vectors::write(&data.join("vectors.bin"), &texts, &vectors)
}
