# Experiment

## Inputs

Use the [N4950 index](https://timsong-cpp.github.io/cppwp/n4950/) and the complete [PDF](https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2023/n4950.pdf).
Check the [source hashes](sources.sha256). Keep the original files in `data/raw/`.

| Chapter | Printed pages | Sections | Numbered paragraphs |
| --- | ---: | ---: | ---: |
| [11 Classes](https://timsong-cpp.github.io/cppwp/n4950/class) | 267–328 | 56 | 306 |
| [12 Overloading](https://timsong-cpp.github.io/cppwp/n4950/over) | 329–363 | 41 | 165 |

Match the number, label, title, and order of each section with the PDF.
Keep paragraphs, examples, grammar, and footnotes in their source sections.
Keep links to other chapters as references. Exclude their targets from the index.
For a separate corpus check, run `cargo run --locked -- --chapters 10 13`.
This writes to `data/runs/10-13/`.

## Index and search

The [parameters](../experiment.toml) and [questions](questions) were fixed before the test.

1. Split the text at white space. Use up to 96 words per chunk. Do not overlap chunks.
2. For flat search, read the sections in document order. This gives 458 chunks.
   For tree search, start again at each section. This gives 493 chunks.
   Add the path of titles to each tree chunk after the split.
3. Save the [source spans](chunks.json). Each span gives the section ID, zero-based word offset, and word count.
4. Encode each chunk and question once. Use the dot product of unit vectors for cosine similarity.
   Give each section the highest score of all chunks that contain its text.
5. For tree search, visit parents from the bottom up.
   Take the mean of the two best child scores. Use the only score if there is just one.
   If the mean is positive, multiply it by 0.90. Keep the larger of this value and the direct score.
6. Return ten distinct section IDs. For equal scores, prefer the longer source span. Then use document order.

## Evaluation

Each group has ten questions. Local questions have one correct section.
Hierarchical questions have several correct sections under a common heading.
For a cross-reference, the linked target contains the answer.
The source paragraph identifies the link. The search uses only the question text.

- Hit@5 is the fraction of questions with at least one correct section in the first five results.
- MRR@10 is the mean reciprocal rank of the first correct section. Use zero if the first ten contain none.

These measures do not check whether the search found all parts of an answer.

## Reproduction

[Rust](../rust-toolchain.toml) and [Cargo.lock](../Cargo.lock) fix the compiler and library versions.
The [workflow](../.github/workflows/tests.yml) fixes the Linux image, packages, and checkout action.
The [model manifest](model.toml) fixes the BGE-M3 revision and the SHA-256 hash of each file.

The [vectors](vectors.bin) contain 1,024 values per row. The file starts with a hash of the manifest and ordered input texts.
Use the saved vectors for an exact comparison. A new CPU run can give small numerical differences.
To regenerate the vectors, use a shell with `HF_HOME` unset. The first download needs about 2.3 GB.

```sh
cargo run --locked --bin embed
cargo run --locked
```

To test a separate question, run the following command. This keeps the test results intact.

```sh
cargo run --locked --bin query -- "Can a destructor be virtual?"
```
