use section_search::{
    chunks::{Chunk, Chunks, Span},
    domain::Section,
    evaluation::Question,
    experiment::Experiment,
    retrieval,
};

#[test]
fn keep_reference_labels_out_of_search() {
    let sections: Vec<_> = ["a", "b"]
        .into_iter()
        .map(|id| Section {
            section_id: id.into(),
            ..Default::default()
        })
        .collect();
    let chunks = || {
        sections
            .iter()
            .map(|s| Chunk {
                text: s.section_id.clone(),
                spans: vec![Span {
                    section_id: s.section_id.clone(),
                    start: 0,
                    words: 1,
                }],
            })
            .collect()
    };
    let mut run = Experiment {
        chunks: Chunks {
            flat: chunks(),
            tree: chunks(),
        },
        sections,
        questions: vec![Question {
            id: "test".into(),
            kind: "local".into(),
            question: "Example?".into(),
            gold: vec!["a".into()],
            evidence: vec![],
            parent: None,
            source: None,
        }],
        parent_weight: 0.9,
    };
    let vectors = [vec![1.0], vec![0.5], vec![0.5], vec![1.0], vec![1.0]];
    assert!(retrieval::run(&run, &vectors[..4]).is_err());
    let first = retrieval::run(&run, &vectors).unwrap();
    run.questions[0].gold = vec!["b".into()];
    run.questions[0].kind = "cross-reference".into();
    let second = retrieval::run(&run, &vectors).unwrap();
    assert_eq!(first[0].baseline, ["a", "b"]);
    assert_eq!(first[0].structured, ["b", "a"]);
    assert_eq!(first[0].baseline, second[0].baseline);
    assert_eq!(first[0].structured, second[0].structured);
}
