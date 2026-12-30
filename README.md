# Structure-aware search in C++23

[![Tests](https://github.com/cleveralbatraoz/hw1-structure-aware-search/actions/workflows/tests.yml/badge.svg?branch=main)](https://github.com/cleveralbatraoz/hw1-structure-aware-search/actions/workflows/tests.yml)

ITMO · Solution Architecture & AI System Design · HW1

Compare three search methods on 30 [questions](data/questions).
Run each comparison with one model, first [BGE-M3](https://huggingface.co/BAAI/bge-m3), then [multilingual-e5-small](https://huggingface.co/intfloat/multilingual-e5-small).
Use chapters 11 and 12 of [C++23 (N4950)](https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2023/n4950.pdf).
The [HTML](https://timsong-cpp.github.io/cppwp/n4950/) supplies the text.
The program checks all [97 headings](data/outline.md) against the PDF (printed pages 267–363).

## Methods

- **Flat.** Split the full text into 96-word chunks. Give each source section the best cosine score of its chunks.
- **Tree.** Split each section separately at the same word limit. Keep the best chunk score.
  From the leaves up, raise each parent score to at least 90% of the mean of its two best child scores.
- **Tree + headings.** Add the full heading path before each tree chunk. Use the same rule for parent scores.

## Results

### bge-m3

Hit@5 / MRR@10

| Type | Questions | Flat | Tree | Tree + headings |
| --- | ---: | ---: | ---: | ---: |
| All | 30 | 0.867 / 0.805 | 0.933 / 0.789 | 1.000 / 0.915 |
| Local | 10 | 0.900 / 0.800 | 0.900 / 0.767 | 1.000 / 0.950 |
| Hierarchical | 10 | 0.800 / 0.827 | 0.900 / 0.835 | 1.000 / 0.920 |
| Cross-reference | 10 | 0.900 / 0.789 | 1.000 / 0.767 | 1.000 / 0.875 |

### multilingual-e5-small

Hit@5 / MRR@10

| Type | Questions | Flat | Tree | Tree + headings |
| --- | ---: | ---: | ---: | ---: |
| All | 30 | 0.967 / 0.828 | 0.900 / 0.833 | 1.000 / 0.896 |
| Local | 10 | 1.000 / 0.792 | 0.700 / 0.664 | 1.000 / 0.870 |
| Hierarchical | 10 | 1.000 / 0.825 | 1.000 / 0.933 | 1.000 / 0.933 |
| Cross-reference | 10 | 0.900 / 0.867 | 1.000 / 0.900 | 1.000 / 0.883 |

With headings, both models found a correct section in the first five results for all 30 questions.
Without headings, tree search did this for 28 questions with BGE-M3 and 27 with E5.

## Chunk size

The [extra runs](data/sweep) use 32, 96, 192 and 500 words per chunk.
Heading paths increased tree MRR@10 in all eight runs.
The `truncated` column counts chunks that exceed the model token limit.
At 500 words, E5 cut all 88 flat chunks and 78 of 133 chunks in each tree method.

## Run

Install [rustup](https://rustup.rs/) and Git LFS. Run these commands in the project directory.

```sh
git lfs install --local
git lfs pull
cargo run --locked
```

The first run downloads the sources. Git LFS supplies [all eight vector files](data/vectors).
Run `cargo run --locked --bin sweep` to repeat all sizes without the models.
See `data/runs/<model>/` for the rankings and `metrics.csv`.

To test new sizes, edit `sweep_words` in `experiment.toml`.
Run `cargo run --locked --features model --bin sweep` to build only missing or invalid vectors.
After an interruption, repeat the command. It saves each batch of 32 texts in `data/checkpoints/`.
Run `cargo verify --model` to check the code and reproduce all scores.
