use section_search::{corpus, dataset, evaluation};
use std::path::Path;

#[test]
#[ignore = "Requires the N4950 sources and Poppler"]
fn verify_all_questions() {
    let data = Path::new("data");
    let config: toml::Value = toml::from_str(include_str!("../experiment.toml")).unwrap();
    let chapters: Vec<usize> = config["chapters"].clone().try_into().unwrap();
    let sections = corpus::build(data, &chapters).unwrap();
    let questions = dataset::load(&data.join("questions")).unwrap();
    evaluation::validate(&questions, &sections).unwrap();
}
