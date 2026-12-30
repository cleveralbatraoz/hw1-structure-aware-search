use std::{collections::BTreeSet, fs, path::Path};

use section_search::{
    evaluation,
    experiment::{Experiment, Settings},
    model::MODELS,
    retrieval,
    sweep::{self, Counts, MethodCounts},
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

#[test]
#[ignore = "Requires the N4950 sources and Git LFS"]
fn reproduce_the_reference_runs() {
    let data = Path::new("data");
    let settings = Settings::load().unwrap();
    let run = Experiment::from_settings(data, &settings).unwrap();
    let ids: BTreeSet<_> = run.sections.iter().map(|s| &s.section_id).collect();
    check_json(&data.join("chunks.json"), &run.chunks);
    let readme = fs::read_to_string("README.md").unwrap();
    let full = |chunks| Counts {
        chunks,
        truncated: 0,
    };
    let counts = MethodCounts {
        flat: full(run.chunks.flat.len()),
        without_headings: full(run.chunks.tree.len()),
        with_headings: full(run.chunks.tree.len()),
    };
    for model in MODELS {
        let vectors = vectors::read(&model.vector_path(data), model, &run.texts(model)).unwrap();
        let rows = retrieval::run(&run, &vectors).unwrap();
        for row in &rows {
            for ranking in [&row.baseline, &row.without_headings, &row.structured] {
                let distinct: BTreeSet<_> = ranking.iter().collect();
                assert_eq!(ranking.len(), 10);
                assert_eq!(distinct.len(), 10);
                assert!(distinct.is_subset(&ids));
            }
        }
        let fixture = Path::new("tests/fixtures").join(format!("{}.json", model.id()));
        check_json(&fixture, &rows);
        assert!(readme.contains(&evaluation::model_report(model.id(), &rows)));
        let report = data.join("sweep").join(format!("{}.csv", model.id()));
        let csv = fs::read_to_string(report).unwrap();
        assert!(csv.starts_with(sweep::HEADER));
        let reference = sweep::rows(model.id(), settings.words_per_chunk, &rows, &counts);
        assert!(csv.contains(&reference));
        for width in &settings.sweep_words {
            let prefix = format!("{},{width},", model.id());
            let matches = csv.lines().filter(|line| line.starts_with(&prefix));
            assert_eq!(matches.count(), reference.lines().count());
        }
    }
}
