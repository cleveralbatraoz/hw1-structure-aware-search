use std::{collections::BTreeSet, fs, path::Path};

use section_search::{evaluation, experiment::Experiment, retrieval, vectors};

#[test]
#[ignore = "Requires the N4950 sources, Poppler, and Git LFS"]
fn reproduce_the_reference_run() {
    let run = Experiment::load(Path::new("data")).unwrap();
    let inputs = run.texts();
    let vectors = vectors::read(Path::new("data/vectors.bin"), &inputs).unwrap();
    let rows = retrieval::run(&run, &vectors).unwrap();
    let ids: BTreeSet<_> = run.sections.iter().map(|s| &s.section_id).collect();
    for row in &rows {
        for ranking in [&row.baseline, &row.structured] {
            let distinct: BTreeSet<_> = ranking.iter().collect();
            assert_eq!(ranking.len(), 10);
            assert_eq!(distinct.len(), 10);
            assert!(distinct.is_subset(&ids));
        }
    }
    for (name, value) in [
        (
            "data/chunks.json",
            serde_json::to_value(&run.chunks).unwrap(),
        ),
        (
            "results/rankings.json",
            serde_json::to_value(&rows).unwrap(),
        ),
    ] {
        let saved: serde_json::Value = serde_json::from_slice(&fs::read(name).unwrap()).unwrap();
        assert!(saved == value, "The run does not match {name}");
    }
    let table = evaluation::report(&rows);
    assert_eq!(table, fs::read_to_string("results/metrics.md").unwrap());
    assert!(fs::read_to_string("README.md").unwrap().contains(&table));
}
