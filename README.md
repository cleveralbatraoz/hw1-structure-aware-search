# Structure-aware search in C++23

[![Tests](https://github.com/cleveralbatraoz/hw1-structure-aware-search/actions/workflows/tests.yml/badge.svg?branch=main)](https://github.com/cleveralbatraoz/hw1-structure-aware-search/actions/workflows/tests.yml)

ITMO · Solution Architecture & AI System Design · HW1

Compare two search methods on 30 [questions](data/questions).
Both methods use BGE-M3 and chapters 11 and 12 of the [C++23 working draft N4950](https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2023/n4950.pdf).
The [HTML](https://timsong-cpp.github.io/cppwp/n4950/) supplies the text.
The program checks all [97 headings](data/outline.md) against the PDF (printed pages 267–363).

## Run

Install [rustup](https://rustup.rs/), Git LFS, curl, and Poppler. Run these commands in the project directory.

```sh
git lfs install --local
git lfs pull
cargo run --locked
```

The first run downloads the sources. Git LFS supplies the vectors.
Use `cargo run --locked --bin embed` to rebuild them locally.
Run `tests/check.sh` for the same checks as GitHub Actions.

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

[Method and versions](data/README.md) · [Top 10 per question](results/rankings.json) · [Error analysis](results/analysis.md)
