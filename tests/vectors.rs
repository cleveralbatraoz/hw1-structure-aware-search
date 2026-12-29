use section_search::vectors;
use std::fs;

#[test]
fn reject_an_incompatible_vector_file() {
    let path = std::env::temp_dir().join(format!("section-search-{}.bin", std::process::id()));
    let mut row = vec![0.0; 1024];
    row[2] = 1.0;
    let input = vec![row];
    vectors::write(&path, &["one"], &input).unwrap();
    assert_eq!(vectors::read(&path, &["one"]).unwrap(), input);
    assert!(vectors::read(&path, &["two"]).is_err());
    assert!(vectors::read(&path, &["one", "two"]).is_err());
    fs::remove_file(path).unwrap();
}
