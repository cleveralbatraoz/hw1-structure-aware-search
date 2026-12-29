use section_search::domain::{Block, Section};
use section_search::evaluation::{Prediction, Question, report, score, validate};

#[test]
fn check_rank_limits() {
    let ranking: Vec<_> = (1..=11).map(|i| i.to_string()).collect();
    let result = |id: &str| score(&[id.into()], &ranking);
    assert_eq!(result("1"), (true, 1.0));
    assert_eq!(result("5"), (true, 0.2));
    assert_eq!(result("6"), (false, 1.0 / 6.0));
    assert_eq!(result("10"), (false, 0.1));
    assert_eq!(result("11"), (false, 0.0));
    assert_eq!(result("unknown"), (false, 0.0));
    assert_eq!(score(&["8".into(), "2".into()], &ranking), (true, 0.5));
}

#[test]
fn count_each_question_once() {
    let prediction = |kind: &str, id: &str| Prediction {
        id: id.into(),
        kind: kind.into(),
        gold: vec![id.into()],
        baseline: vec!["a".into(), "b".into()],
        structured: vec!["b".into()],
    };
    let table = report(&[
        prediction("local", "a"),
        prediction("hierarchical", "b"),
        prediction("cross-reference", "c"),
    ]);
    assert!(table.contains("| All | 3 | 0.667 | 0.333 | 0.500 | 0.333 |"));
    assert!(table.contains("| Local | 1 | 1.000 | 0.000 | 1.000 | 0.000 |"));
    assert!(table.contains("| Hierarchical | 1 | 1.000 | 1.000 | 0.500 | 1.000 |"));
    assert!(table.contains("| Cross-reference | 1 | 0.000 | 0.000 | 0.000 | 0.000 |"));
}

#[test]
fn check_the_evidence_and_links() {
    let section = |id: &str| Section {
        section_id: id.into(),
        blocks: vec![Block {
            kind: "para".into(),
            number: Some(1),
            references: vec!["1.2".into()],
            ..Default::default()
        }],
        ..Default::default()
    };
    let mut sections = [section("1"), section("1.1"), section("1.2")];
    let mut questions = Vec::new();
    for i in 0..10 {
        for kind in ["local", "hierarchical", "cross-reference"] {
            let mut q = Question {
                id: format!("{kind}-{i}"),
                kind: kind.into(),
                question: format!("What is the rule for {kind} case {i}?"),
                gold: vec!["1.2".into()],
                evidence: vec!["1.2/1".into()],
                source: None,
                parent: None,
            };
            if kind == "hierarchical" {
                q.parent = Some("1".into());
                q.gold.push("1.1".into());
                q.evidence.push("1.1/1".into());
            } else if kind == "cross-reference" {
                q.source = Some("1.1/1".into());
            }
            questions.push(q);
        }
    }
    validate(&questions, &sections).unwrap();
    assert!(validate(&questions[1..], &sections).is_err());
    let mut missing = questions.clone();
    missing[0].evidence = vec!["1.2/2".into()];
    assert!(validate(&missing, &sections).is_err());
    let mut unrelated = questions.clone();
    unrelated[1].parent = Some("1.1".into());
    assert!(validate(&unrelated, &sections).is_err());
    sections[1].blocks[0].references.clear();
    assert!(validate(&questions, &sections).is_err());
}
