use crate::files::fetch;
use anyhow::{Result, ensure};
use serde::Deserialize;
use std::{collections::BTreeMap, env, fs, path::PathBuf};

pub const MANIFEST: &str = include_str!("../data/model.toml");

#[derive(Deserialize)]
struct Snapshot {
    model: String,
    revision: String,
    files: BTreeMap<String, String>,
}

pub fn prepare() -> Result<PathBuf> {
    let cache = PathBuf::from("data/model");
    ensure!(
        env::var_os("HF_HOME").is_none(),
        "Unset HF_HOME to use the project model cache"
    );
    let snapshot: Snapshot = toml::from_str(MANIFEST)?;
    let name = snapshot.model;
    let revision = snapshot.revision;
    let root = cache.join(format!("models--{}", name.replace('/', "--")));
    let dir = root.join("snapshots").join(&revision);
    for (file, hash) in snapshot.files {
        let url = format!("https://huggingface.co/{name}/resolve/{revision}/{file}");
        fetch(&dir.join(&file), &url, Some(&hash))?;
    }
    fs::create_dir_all(root.join("refs"))?;
    fs::write(root.join("refs/main"), revision)?;
    Ok(cache)
}
