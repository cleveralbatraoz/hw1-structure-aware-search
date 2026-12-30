# Structure-aware search in C++23

[![Tests](https://github.com/cleveralbatraoz/hw1-structure-aware-search/actions/workflows/tests.yml/badge.svg?branch=main)](https://github.com/cleveralbatraoz/hw1-structure-aware-search/actions/workflows/tests.yml)

ITMO · Solution Architecture & AI System Design · HW1

Compare three search methods with [BGE-M3](https://huggingface.co/BAAI/bge-m3) and [multilingual-e5-small](https://huggingface.co/intfloat/multilingual-e5-small).
Test each model at 32, 96, 192 and 500 words per chunk. Use the same 30 [questions](data/questions) in all 24 tests.

The text comes from chapters 11 and 12 of [C++23](https://timsong-cpp.github.io/cppwp/n4950/).
The program checks all [97 headings](data/outlines/classes.md) against [N4950](https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2023/n4950.pdf), pages 267–363.

## Methods

- **Flat.** Split the full text at the word limit. Give each source section the best cosine score of its chunks.
- **Tree.** Split each section separately at the same word limit. Keep the best chunk score.
  From the leaves up, raise each parent score to at least 90% of the mean of its two best child scores.
- **Tree + headings.** Add the full heading path before each tree chunk. Use the same rule for parent scores.

## Results

Each cell shows Hit@5 / MRR@10. The [full results](data/metrics) include scores for each question type.

| Words | Model | Flat | Tree | Tree + headings |
| ---: | --- | ---: | ---: | ---: |
| 32 | BGE-M3 | 0.933 / 0.672 | 0.867 / 0.779 | 0.933 / 0.865 |
| 32 | E5 Small | 0.933 / 0.793 | 0.900 / 0.672 | 0.967 / 0.883 |
| 96 | BGE-M3 | 0.867 / 0.805 | 0.933 / 0.789 | 1.000 / 0.915 |
| 96 | E5 Small | 0.967 / 0.828 | 0.900 / 0.833 | 1.000 / 0.896 |
| 192 | BGE-M3 | 0.867 / 0.737 | 0.967 / 0.776 | 0.933 / 0.836 |
| 192 | E5 Small | 0.833 / 0.711 | 0.900 / 0.734 | 0.967 / 0.844 |
| 500 | BGE-M3 | 0.800 / 0.629 | 0.933 / 0.723 | 0.967 / 0.821 |
| 500 | E5 Small | 0.767 / 0.535 | 0.867 / 0.724 | 0.967 / 0.820 |

Headings increased tree MRR@10 in all eight comparisons.
All three methods gave the highest MRR@10 at 96 words with both models.
At 500 words, E5 truncated all 88 flat chunks and 78 of 133 chunks in each tree method.
BGE-M3 kept the full text at all four sizes.

## Run

Install [rustup](https://rustup.rs/) and Git LFS. Run these commands in the project directory.

```sh
git lfs install --local
git lfs pull
cargo run --locked
```

The first run downloads the sources. Git LFS supplies all [eight vector files](data/vectors).
See `data/runs/metrics.csv` for all scores and `data/runs/<corpus>/<model>/<words>.json` for the rankings.
Run `cargo verify --model` to check the code and results.

To add sizes, edit `words_per_chunk` in [experiment.toml](experiment.toml).
Run `cargo run --locked --features model` to build missing or invalid vectors.
Repeat the command after an interruption. The program saves each batch of 32 texts.
