use section_search::experiment::Experiment;
use std::{collections::BTreeSet, path::Path};

#[test]
#[ignore = "Requires the N4950 sources"]
fn verify_all_questions() {
    let experiments = Experiment::load_all(Path::new("data")).unwrap();
    let mut ids = BTreeSet::new();
    let mut texts = BTreeSet::new();
    for experiment in experiments {
        for question in experiment.questions {
            assert!(ids.insert(question.id));
            assert!(texts.insert(question.question));
        }
    }
}
