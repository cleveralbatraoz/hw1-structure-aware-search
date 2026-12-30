use std::{collections::BTreeSet, fs, path::Path};

use section_search::{
    comparison, evaluation::Prediction, experiment::Experiment, model::MODELS, report, vectors,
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
    let experiment = Experiment::load(data).unwrap();
    let runs: Vec<_> = experiment.runs().collect();
    let ids: BTreeSet<_> = experiment.sections.iter().map(|s| &s.section_id).collect();
    let out = tempfile::tempdir().unwrap();
    let results = comparison::compare(data, out.path(), &runs, &MODELS).unwrap();
    assert!(include_str!("../README.md").contains(&results.table));
    for run in &runs {
        let file = data.join("chunks").join(format!("{}.json", run.width));
        check_json(&file, &run.chunks);
    }
    let mut expected = report::HEADER.to_owned();
    for model in MODELS {
        let dir = out.path().join(model.id());
        let metrics = data.join("metrics").join(format!("{}.csv", model.id()));
        let csv = fs::read_to_string(metrics).unwrap();
        assert_eq!(csv, fs::read_to_string(dir.join("metrics.csv")).unwrap());
        expected.push_str(csv.strip_prefix(report::HEADER).unwrap());
        let mut queries = None;
        for run in &runs {
            let path = model.vector_path(data, run.width);
            let saved = vectors::read(&path, model, &run.texts(model)).unwrap();
            let current = run.split(&saved.vectors).unwrap().questions;
            let first = queries.get_or_insert_with(|| current.to_vec());
            assert_eq!(current, first.as_slice());
            let file = format!("{}.json", run.width);
            let rows: Vec<Prediction> =
                serde_json::from_slice(&fs::read(dir.join(&file)).unwrap()).unwrap();
            check_rankings(&ids, &rows);
            let fixture = Path::new("tests/fixtures").join(model.id()).join(file);
            check_json(&fixture, &rows);
        }
    }
    assert_eq!(results.csv, expected);
}
