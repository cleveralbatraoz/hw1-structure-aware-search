use serde::{Deserialize, Serialize};

pub const HTML: &str = "https://timsong-cpp.github.io/cppwp/n4950/";
pub const PDF: &str = "https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2023/n4950.pdf";

#[derive(Default, Debug, Clone, PartialEq)]
pub struct Heading {
    pub section_id: String,
    pub label: String,
    pub title: String,
    pub page: usize,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Block {
    pub kind: String,
    pub number: Option<usize>,
    pub anchor: Option<String>,
    pub text: String,
    pub references: Vec<String>,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Section {
    pub section_id: String,
    pub label: String,
    pub title: String,
    pub parent_id: Option<String>,
    pub children: Vec<String>,
    pub url: String,
    pub blocks: Vec<Block>,
    pub page: usize,
    pub internal_refs: Vec<String>,
    pub external_refs: Vec<String>,
}
