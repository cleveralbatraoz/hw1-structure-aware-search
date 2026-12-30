use section_search::{
    experiment::{Experiment, Settings},
    model::MODELS,
};
use std::{collections::BTreeSet, path::Path};

#[test]
fn include_each_corpus_in_the_standard_run() {
    let config = Settings::load().unwrap();
    assert_eq!(config.aggregation.upward, 0.90);
    assert_eq!(config.aggregation.downward, 0.20);
    let corpora: Vec<_> = config
        .corpora
        .iter()
        .map(|c| (c.id.as_str(), c.chapters.as_slice()))
        .collect();
    for corpus in [
        ("classes", &[11, 12][..]),
        ("templates", &[13][..]),
        ("concurrency", &[33][..]),
    ] {
        assert!(corpora.contains(&corpus));
    }
    for size in [32, 96, 192, 500] {
        assert!(config.words_per_chunk.iter().any(|n| n.get() == size));
    }
    for id in ["bge-m3", "multilingual-e5-small"] {
        assert!(MODELS.iter().any(|model| model.id() == id));
    }
}

#[test]
fn verify_all_questions() {
    let experiments = Experiment::load_all(Path::new("data")).unwrap();
    let mut ids = BTreeSet::new();
    let mut texts = BTreeSet::new();
    for experiment in experiments {
        assert_eq!(experiment.questions.len(), 30);
        for question in experiment.questions {
            let prefix = format!("{}-{}", experiment.id, question.kind);
            assert!(
                (1..=10).any(|n| question.id == format!("{prefix}-{n:02}")),
                "Invalid question ID {}",
                question.id
            );
            assert!(ids.insert(question.id));
            assert!(texts.insert(question.question));
        }
    }
}
