use std::{env, path::Path};

use anyhow::Result;
use section_search::{comparison, model};

fn main() -> Result<()> {
    let names: Vec<_> = env::args().skip(1).collect();
    let models = model::select(&names)?;
    print!(
        "{}",
        comparison::evaluate(Path::new("data"), &models)?.csv()
    );
    Ok(())
}
