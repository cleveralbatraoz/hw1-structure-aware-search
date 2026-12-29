use std::{fs, path::Path};

use crate::evaluation::Question;
use anyhow::{Context, Result};

pub fn load(folder: &Path) -> Result<Vec<Question>> {
    let mut questions = Vec::new();
    for kind in ["local", "hierarchical", "cross-reference"] {
        let path = folder.join(format!("{kind}.json"));
        let group: Vec<Question> = serde_json::from_slice(&fs::read(&path)?)
            .with_context(|| format!("Check {}", path.display()))?;
        questions.extend(group);
    }
    Ok(questions)
}
