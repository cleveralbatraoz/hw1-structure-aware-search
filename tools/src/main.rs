use std::{env, process::Command};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

#[derive(Deserialize)]
struct LfsFile {
    name: String,
    checkout: bool,
    downloaded: bool,
}

#[derive(Deserialize)]
struct LfsList {
    files: Vec<LfsFile>,
}

fn check_files() -> Result<()> {
    let output = Command::new("git")
        .args(["lfs", "ls-files", "--json"])
        .output()
        .context("Install Git LFS")?;
    ensure!(output.status.success(), "Cannot list the Git LFS files");
    let list: LfsList = serde_json::from_slice(&output.stdout)?;
    ensure!(
        list.files
            .iter()
            .any(|file| file.name == "data/vectors.bin"),
        "Git LFS must track the vectors"
    );
    for file in list.files {
        ensure!(
            file.downloaded && file.checkout,
            "Run `git lfs pull` for {}",
            file.name
        );
        println!("Checked {}", file.name);
    }
    Ok(())
}

fn cargo(args: &[&str]) -> Result<()> {
    println!("cargo {}", args.join(" "));
    let output = Command::new("cargo").args(args).output()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    print!("{stdout}");
    eprint!("{stderr}");
    ensure!(output.status.success(), "Cargo check failed");
    let warning = |line: &str| line.starts_with("warning:") || line.starts_with("warning[");
    ensure!(
        !stdout.lines().chain(stderr.lines()).any(warning),
        "Cargo reported a warning"
    );
    Ok(())
}

fn main() -> Result<()> {
    check_files()?;
    cargo(&["fmt", "--all", "--", "--check"])?;
    cargo(&[
        "clippy",
        "--locked",
        "--workspace",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ])?;
    cargo(&["doc", "--locked", "--no-deps"])?;
    cargo(&["test", "--locked", "--", "--include-ignored"])?;
    if env::args().skip(1).any(|arg| arg == "--model") {
        cargo(&[
            "clippy",
            "--locked",
            "--all-targets",
            "--all-features",
            "--",
            "-D",
            "warnings",
        ])?;
        cargo(&["build", "--locked", "--all-features", "--bins"])?;
    }
    Ok(())
}
