# Structure-aware search in C++23

[![Tests](https://github.com/cleveralbatraoz/hw1-structure-aware-search/actions/workflows/tests.yml/badge.svg?branch=main)](https://github.com/cleveralbatraoz/hw1-structure-aware-search/actions/workflows/tests.yml)

Compare flat search with search that uses the section tree. Use the same
BGE-M3 model and the same questions for both methods.

## Source

Use chapters 11 and 12 of the [C++23 working draft N4950](https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2023/n4950.pdf).
The [HTML edition](https://timsong-cpp.github.io/cppwp/n4950/) supplies the text and links.
The program checks each heading against the PDF.

| Chapter | Printed pages | Sections | Paragraphs |
| --- | ---: | ---: | ---: |
| 11 Classes | 267–328 | 56 | 306 |
| 12 Overloading | 329–363 | 41 | 165 |
| Total | 97 pages | 97 | 471 |

## Build the corpus

Install Rust with [rustup](https://rustup.rs/), curl, and Poppler. Run these commands in the project directory.

```sh
cargo run --locked
tests/check.sh
```

The first run downloads the sources and checks their [file hashes](data/sources.sha256).
See the [section tree](data/outline.md) and `data/sections.json`.
Use `cargo run --locked -- --chapters 10 13` for a separate check. This keeps the test corpus intact.

## Test plan

Use 10 questions of each type. Measure Hit@5 and MRR@10 for each type and for all 30 questions.
