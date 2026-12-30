# Structure-aware search in C++23

[![Tests](https://github.com/cleveralbatraoz/hw1-structure-aware-search/actions/workflows/tests.yml/badge.svg?branch=main)](https://github.com/cleveralbatraoz/hw1-structure-aware-search/actions/workflows/tests.yml)

ITMO · Solution Architecture & AI System Design · HW1

Compare three search methods with [BGE-M3](https://huggingface.co/BAAI/bge-m3) and [multilingual-e5-small](https://huggingface.co/intfloat/multilingual-e5-small).
Test each model at 32, 96, 192 and 500 words per chunk.

## Corpora

The program reads [C++23 in HTML](https://timsong-cpp.github.io/cppwp/n4950/) and checks the headings against [N4950](https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2023/n4950.pdf).
Each corpus has a separate index and 30 [questions](data/questions). Each set has 10 local, 10 hierarchical and 10 cross-reference questions.

| Corpus | Chapters | Pages | Sections | Scores by question type |
| --- | --- | --- | ---: | --- |
| [Classes and overloading](data/outlines/classes.md) | 11–12 | 267–363 | 97 | [Classes](data/metrics/classes.csv) |
| [Templates](data/outlines/templates.md) | 13 | 364–451 | 71 | [Templates](data/metrics/templates.csv) |
| [Concurrency](data/outlines/concurrency.md) | 33 | 1787–1880 | 156 | [Concurrency](data/metrics/concurrency.csv) |

## Methods

- **Flat.** Split the full text at the word limit. Give each section the highest cosine score of its chunks.
- **Tree.** Split each section separately. Calculate section scores from the leaves to the root.
- **Tree + headings.** Add the full heading path to each tree chunk before encoding.

Both tree methods use the same [aggregation rule](src/search.rs).
For section $s$, let $D(s)$ be the highest cosine score of its own chunks.
Let $M(s)$ be the mean of the two highest scores among its immediate children.
If only one child has a score, use that score.

$$
S(s) = \max\left(D(s),\; 0.90 \times M(s)\right)
$$

Omit $D(s)$ if the section has no chunks. Omit the second term if $M(s)$ is missing or nonpositive.
Skip sections with no score.

Each method returns ten unique `section_id` values in descending score order.

## Results

Each corpus has equal weight in the [mean scores](data/metrics/mean.csv).
Only the first correct section counts. A question with no correct section in the first ten results gets zero.

| Words | Model | Flat Hit@5 | Flat MRR@10 | Tree Hit@5 | Tree MRR@10 | Tree + headings Hit@5 | Tree + headings MRR@10 |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 32 | BGE-M3 | 0.856 | 0.669 | 0.878 | 0.715 | 0.900 | 0.807 |
| 32 | E5 Small | 0.867 | 0.704 | 0.867 | 0.684 | 0.922 | 0.797 |
| 96 | BGE-M3 | 0.844 | 0.711 | 0.911 | 0.750 | 0.933 | 0.821 |
| 96 | E5 Small | 0.867 | 0.715 | 0.867 | 0.758 | 0.922 | 0.840 |
| 192 | BGE-M3 | 0.878 | 0.714 | 0.911 | 0.773 | 0.878 | 0.781 |
| 192 | E5 Small | 0.800 | 0.667 | 0.889 | 0.692 | 0.889 | 0.751 |
| 500 | BGE-M3 | 0.733 | 0.533 | 0.911 | 0.762 | 0.911 | 0.749 |
| 500 | E5 Small | 0.644 | 0.467 | 0.867 | 0.694 | 0.867 | 0.712 |

Tree + headings gave the best results at 96 words per chunk.
BGE-M3 had the highest Hit@5 (0.933). E5 Small had the highest MRR@10 (0.840).
Headings increased tree MRR@10 in 19 of 24 comparisons.
At 500 words, E5 truncated 230 of 231 flat chunks. BGE-M3 kept all 231.

## Error analysis

### [classes-local-07](data/questions/classes/local.json#L44-L50) · Heading context

Which member functions can match a pointer to a member function when I take the address of an overload?

**Correct section** [12.3, paragraph 4](https://timsong-cpp.github.io/cppwp/n4950/over.over#4) · BGE-M3 · 96 words · [Full rankings](tests/fixtures/classes/bge-m3/96.json#L260-L302)

| Method | Rank |
| --- | ---: |
| Flat | Miss |
| Tree | 6 |
| Tree + headings | 1 |

### [templates-local-05](data/questions/templates/local.json#L30-L36) · Token limit

Can a member function template participate in virtual dispatch directly or through a specialization that matches a virtual function of a base class?

**Correct section** [13.7.3, paragraphs 3 and 4](https://timsong-cpp.github.io/cppwp/n4950/temp.mem#3) · multilingual-e5-small · 500 words · [Full rankings](tests/fixtures/templates/multilingual-e5-small/500.json#L174-L216)

| Method | Rank |
| --- | ---: |
| Flat | 10 |
| Tree | Miss |
| Tree + headings | Miss |

### [concurrency-cross-reference-07](data/questions/concurrency/cross-reference.json#L50-L57) · Cross-reference

What exception guarantees must a custom mutex provide for `lock()` and `unlock()` when used with `lock_guard`?

**Correct section** [33.2.5.2, paragraphs 2 and 5](https://timsong-cpp.github.io/cppwp/n4950/thread.req.lockable.basic#2) · BGE-M3 · 96 words · [Full rankings](tests/fixtures/concurrency/bge-m3/96.json#L1131-L1173)

| Method | Rank |
| --- | ---: |
| Flat | Miss |
| Tree | Miss |
| Tree + headings | Miss |

## Run

Install [rustup](https://rustup.rs/) and Git LFS. Run these commands in the project directory.

```sh
git lfs install --local
git lfs pull
cargo run --locked
```

The first run downloads the sources. Git LFS supplies all [24 vector files](data/vectors).
See `data/runs/metrics.csv` for all 72 comparisons and `data/runs/<corpus>/<model>/<words>.json` for the rankings.
Run `cargo verify --model` to check the code and results.

To add sizes, edit `words_per_chunk` in [experiment.toml](experiment.toml).
Run `cargo run --locked --features model` to build missing or invalid vectors.
Repeat the command after an interruption. The program saves each batch of 32 texts.
