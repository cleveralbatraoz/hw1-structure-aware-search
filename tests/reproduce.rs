use std::{collections::BTreeSet, fs, path::Path};

use section_search::{
    comparison, evaluation::Prediction, experiment::Experiment, model::MODELS, report, vectors,
};

fn check_files(actual: &Path, expected: &Path) {
    let output = fs::read(actual).unwrap();
    let reference = fs::read(expected).unwrap();
    assert!(
        output == reference,
        "The run does not match {}",
        expected.display()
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

fn check_corpus(data: &Path, out: &Path, experiment: &Experiment) {
    let ids: BTreeSet<_> = experiment.sections.iter().map(|s| &s.section_id).collect();
    let id = &experiment.id;
    let run_dir = out.join("runs").join(id);
    let outline = Path::new("outlines").join(format!("{id}.md"));
    check_files(&out.join(&outline), &data.join(&outline));
    check_files(
        &run_dir.join("metrics.csv"),
        &data.join("metrics").join(format!("{id}.csv")),
    );
    let runs: Vec<_> = experiment.runs().collect();
    for run in &runs {
        let chunks = Path::new("chunks")
            .join(id)
            .join(format!("{}.json", run.width));
        check_files(&out.join(&chunks), &data.join(&chunks));
    }
    for model in MODELS {
        let mut queries = None;
        for run in &runs {
            let path = model.vector_path(data, id, run.width);
            let saved = vectors::read(&path, model, &run.texts(model)).unwrap();
            let current = run.split(&saved.vectors).unwrap().questions;
            let first = queries.get_or_insert_with(|| current.to_vec());
            assert_eq!(current, first.as_slice());
            let file = Path::new(model.id()).join(format!("{}.json", run.width));
            let actual = run_dir.join(&file);
            let expected = Path::new("tests/fixtures").join(id).join(&file);
            check_files(&actual, &expected);
            let rows: Vec<Prediction> = serde_json::from_slice(&fs::read(actual).unwrap()).unwrap();
            assert_eq!(rows.len(), experiment.questions.len());
            for (row, question) in rows.iter().zip(&experiment.questions) {
                assert_eq!(row.id, question.id);
                assert_eq!(row.kind, question.kind);
                assert_eq!(row.gold, question.gold);
            }
            check_rankings(&ids, &rows);
        }
    }
}

#[test]
#[ignore = "Requires the N4950 sources and Git LFS"]
fn reproduce_all_corpora_and_sizes_from_saved_vectors() {
    let data = Path::new("data");
    let experiments = Experiment::load_all(data).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let out = temp.path();
    let results = comparison::compare(data, out, &experiments, &MODELS).unwrap();
    results.save(&out.join("runs")).unwrap();
    let readme = include_str!("../README.md");
    assert!(readme.contains(&report::table(&results.mean)));
    check_files(&out.join("runs/mean.csv"), &data.join("metrics/mean.csv"));
    let mut expected = format!("corpus,{}", report::HEADER);
    for experiment in &experiments {
        check_corpus(data, out, experiment);
        let id = &experiment.id;
        let metrics = data.join("metrics").join(format!("{id}.csv"));
        for line in fs::read_to_string(metrics).unwrap().lines().skip(1) {
            expected.push_str(&format!("{id},{line}\n"));
        }
    }
    assert_eq!(
        fs::read_to_string(out.join("runs/metrics.csv")).unwrap(),
        expected
    );
}
