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
Use `cargo run --locked --bin embed` to rebuild the vectors locally.
Each search evaluation prints the metrics and saves the rankings in `data/runs/rankings.json`.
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

<details>
<summary>Error analysis for four questions</summary>

The table gives the rank of each correct section. A dash means the section was outside the first ten.
Select a question ID to see both lists of results.

| Question | Correct section | Flat rank | Tree rank |
| --- | --- | ---: | ---: |
| [L07 · Member function pointers](tests/fixtures/rankings.json#L189) | [12.3](https://timsong-cpp.github.io/cppwp/n4950/over.over#4) | — | 1 |
| [H06 · Call candidates](tests/fixtures/rankings.json#L476) | [12.2.2.2.1](https://timsong-cpp.github.io/cppwp/n4950/over.match.call.general) | — | — |
| H06 | [12.2.2.2.2](https://timsong-cpp.github.io/cppwp/n4950/over.call.func) | 7 | — |
| H06 | [12.2.2.2.3](https://timsong-cpp.github.io/cppwp/n4950/over.call.object) | 6 | 1 |
| [C01 · Virtual assignment](tests/fixtures/rankings.json#L642) | [12.4.3.2](https://timsong-cpp.github.io/cppwp/n4950/over.ass#3) | 1 | 2 |
| [C05 · Inherited constructors](tests/fixtures/rankings.json#L766) | [11.9.4](https://timsong-cpp.github.io/cppwp/n4950/class.inhctor.init#1) | 7 | 4 |

- **L07.** Flat ranked a function call first. Tree included the heading *Address of an overload set* with the pointer rule.
  Test the same heading context for both methods.
- **H06.** One flat chunk combined two rules. Tree ranked the function pointer example first but missed the other two sections.
  Search for each case separately and combine the results.
- **C01.** Tree ranked the [source paragraph](https://timsong-cpp.github.io/cppwp/n4950/class.copy.assign#8) first.
  Its title mentions copy assignment. Follow the link and score the rule at the target.
- **C05.** One flat chunk had 38 words from section 11.9.4 and 58 from section 11.9.5.
  The longer part won the tie. Tree kept the sections separate.
  Test a query that focuses on the time of initialization.

All 18 parent sections contain only headings. None is a correct answer.
Removing parents from the saved lists kept the first correct rank for all 30 questions.
The test does not separate the effects of section boundaries and headings.
Use a separate set of questions to test the proposed changes.

</details>

[Method and versions](data/README.md) · [Reference rankings](tests/fixtures/rankings.json)
