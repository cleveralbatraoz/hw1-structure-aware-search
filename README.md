# Structure-aware search in C++23

[![Tests](https://github.com/cleveralbatraoz/hw1-structure-aware-search/actions/workflows/tests.yml/badge.svg?branch=main)](https://github.com/cleveralbatraoz/hw1-structure-aware-search/actions/workflows/tests.yml)

ITMO · Solution Architecture & AI System Design · HW1

Compare two search methods on 30 [questions](data/questions).
Both methods use BGE-M3 and chapters 11 and 12 of [C++23 (N4950)](https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2023/n4950.pdf).
The [HTML](https://timsong-cpp.github.io/cppwp/n4950/) supplies the text.
The program checks all [97 headings](data/outline.md) against the PDF (printed pages 267–363).

## Methods

- **Flat.** Split the full text into 96-word chunks. Give each source section the best cosine score of its chunks.
- **Tree.** Split each section separately. Add its heading path. Keep the best chunk score.
  From the leaves up, raise each parent score to at least 90% of the mean of its two best child scores.

## Results

| Type | Questions | Flat Hit@5 | Tree Hit@5 | Flat MRR@10 | Tree MRR@10 |
| --- | ---: | ---: | ---: | ---: | ---: |
| All | 30 | 0.867 | 1.000 | 0.805 | 0.915 |
| Local | 10 | 0.900 | 1.000 | 0.800 | 0.950 |
| Hierarchical | 10 | 0.800 | 1.000 | 0.827 | 0.920 |
| Cross-reference | 10 | 0.900 | 1.000 | 0.789 | 0.875 |

Tree search found a correct section in the first five results for all 30 questions.
Flat search did this for 26. Both methods found **all** the required sections for only 6 of 10 hierarchical questions.

## Run

Install [rustup](https://rustup.rs/) and Git LFS. Run these commands in the project directory.

```sh
git lfs install --local
git lfs pull
cargo run --locked
```

The first run downloads the sources. Git LFS supplies the vectors.
Use `cargo run --locked --features model --bin embed` to rebuild the vectors with ONNX Runtime.
Each search evaluation prints the metrics and saves the rankings in `data/runs/rankings.json`.
Run `cargo verify` to check the project. Add `--model` to check the model tools too.
