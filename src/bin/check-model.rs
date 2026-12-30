use anyhow::{Result, ensure};
use section_search::{encoder::Encoder, model::MODELS, vectors::dot};

fn main() -> Result<()> {
    for model in MODELS {
        let v = Encoder::load(model)?.encode(&[
            model.query("How can I return a book to the library?"),
            model.passage("Put the borrowed volume in the library return box."),
            model.passage("Add tomatoes to the soup and cook for ten minutes."),
        ])?;
        let related = dot(&v[0], &v[1]);
        let other = dot(&v[0], &v[2]);
        println!(
            "{}. Dimensions: {}. Library: {related:.4}. Soup: {other:.4}.",
            model.id(),
            v[0].len()
        );
        ensure!(related > other, "The model did not select the related text");
    }
    Ok(())
}
