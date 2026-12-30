use std::{collections::BTreeSet, fs, path::Path};

use section_search::{
    chunks,
    evaluation::{self, Prediction},
    experiment::{Experiment, Settings},
    model::MODELS,
    retrieval,
    sweep::{self, MethodCounts},
    vectors,
};

fn check_json(name: &Path, actual: &impl serde::Serialize) {
    let saved: serde_json::Value = serde_json::from_slice(&fs::read(name).unwrap()).unwrap();
    assert!(
        saved == serde_json::to_value(actual).unwrap(),
        "The run does not match {}",
        name.display()
    );
}

fn check_rankings(ids: &BTreeSet<&String>, rows: &[Prediction]) {
    for row in rows {
        for ranking in [&row.baseline, &row.without_headings, &row.structured] {
            let distinct: BTreeSet<_> = ranking.iter().collect();
            assert_eq!(ranking.len(), 10);
            assert_eq!(distinct.len(), 10);
            assert!(distinct.is_subset(ids));
        }
    }
}

#[test]
#[ignore = "Requires the N4950 sources and Git LFS"]
fn reproduce_all_chunk_sizes_from_saved_vectors() {
    let data = Path::new("data");
    let settings = Settings::load().unwrap();
    let mut run = Experiment::from_settings(data, &settings).unwrap();
    let ids: BTreeSet<_> = run.sections.iter().map(|s| &s.section_id).collect();
    check_json(&data.join("chunks.json"), &run.chunks);
    let readme = fs::read_to_string("README.md").unwrap();
    assert!(settings.sweep_words.contains(&settings.words_per_chunk));
    for model in MODELS {
        let mut csv = sweep::HEADER.to_owned();
        let mut queries = None;
        for &width in &settings.sweep_words {
            run.chunks = chunks::build(&run.sections, width);
            let path = model.vector_path(data, width);
            let saved = vectors::read(&path, model, &run.texts(model)).unwrap();
            let current = run.split(&saved.vectors).unwrap().questions;
            let first = queries.get_or_insert_with(|| current.to_vec());
            assert_eq!(current, first.as_slice());
            let rows = retrieval::run(&run, &saved.vectors).unwrap();
            check_rankings(&ids, &rows);
            if width == settings.words_per_chunk {
                let fixture = Path::new("tests/fixtures").join(format!("{}.json", model.id()));
                check_json(&fixture, &rows);
                assert!(readme.contains(&evaluation::model_report(model.id(), &rows)));
            }
            let counts = MethodCounts::from(run.split(&saved.truncated).unwrap());
            csv.push_str(&sweep::rows(model.id(), width, &rows, &counts));
        }
        let report = data.join("sweep").join(format!("{}.csv", model.id()));
        assert_eq!(csv, fs::read_to_string(report).unwrap());
    }
}
