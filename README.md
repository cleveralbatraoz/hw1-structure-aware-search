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
- **Tree.** Split each section separately. Score the sections in two passes.
- **Tree + headings.** Add the full heading path to each tree chunk before encoding. Use the same two passes.

**Upward pass.** Start at the leaves. Let $D(s)$ be the highest cosine score of the chunks in section $s$.
Let $M(s)$ be the mean of the two highest $U$ scores of its immediate children.
If only one child has a score, use that score.

$$
U(s) = \max\left(D(s),\; 0.90 \times M(s)\right)
$$

Omit $D(s)$ for sections without text. Omit the second term if $M(s)$ is missing or nonpositive.
Skip sections with no score.

**Downward pass.** Set $S(s) = U(s)$ at each root or if the parent has no score.
Then use the updated score of each parent $p$ to calculate the final score of its child $s$.

$$
S(s) = 0.80 \times U(s) + 0.20 \times S(p)
$$

Each method returns ten unique `section_id` values in descending score order.

## Results

Each corpus has equal weight in the [mean scores](data/metrics/mean.csv).
Hit@5 counts a hit if a correct section is in the top five.
MRR@10 averages the reciprocal rank of the first correct section. A miss in the top ten counts as zero.

| Words | Model | Flat Hit@5 | Flat MRR@10 | Tree Hit@5 | Tree MRR@10 | Tree + headings Hit@5 | Tree + headings MRR@10 |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 32 | BGE-M3 | 0.856 | 0.669 | 0.878 | 0.713 | 0.900 | 0.810 |
| 32 | E5 Small | 0.867 | 0.704 | 0.867 | 0.684 | 0.933 | 0.804 |
| 96 | BGE-M3 | 0.844 | 0.711 | 0.922 | 0.761 | 0.922 | 0.816 |
| 96 | E5 Small | 0.867 | 0.715 | 0.889 | 0.758 | 0.933 | 0.848 |
| 192 | BGE-M3 | 0.878 | 0.714 | 0.922 | 0.768 | 0.867 | 0.785 |
| 192 | E5 Small | 0.800 | 0.667 | 0.889 | 0.697 | 0.900 | 0.761 |
| 500 | BGE-M3 | 0.733 | 0.533 | 0.922 | 0.771 | 0.911 | 0.761 |
| 500 | E5 Small | 0.644 | 0.467 | 0.878 | 0.701 | 0.867 | 0.713 |

E5 Small with headings and 96 words had the highest MRR@10 (0.848).
It tied with the same method at 32 words for the highest Hit@5 (84/90).
Headings increased MRR@10 in 20 of 24 comparisons.
At 500 words, E5 truncated 230 of 231 flat chunks. BGE-M3 kept all 231.

### Effect of aggregation

Section boundaries and headings gave most of the gain. Mean MRR@10 was 0.648 for Flat, 0.729 for sections alone and 0.782 for sections with headings.
All 64 parent sections lack text. The upward pass alone moved the first correct result in the top ten only once, from rank 8 to 9.
Across 1,440 searches with and without headings, the downward pass added 15 hits and lost 8.
Mean Hit@5 rose from 0.895 to 0.900. Mean MRR@10 rose from 0.755 to 0.759.

Run `cargo run --locked --bin aggregation` to compare zero, one and two passes on the same vectors.
See the scores and rankings in `data/runs/aggregation/`.

## Error analysis

### [classes-local-07](data/questions/classes/local.json#L44-L50) · Heading context

Which member functions can match a pointer to a member function when I take the address of an overload?

**Correct section** [12.3, paragraph 4](https://timsong-cpp.github.io/cppwp/n4950/over.over#4) · BGE-M3 · 96 words · [Full rankings](tests/fixtures/classes/bge-m3/96.json#L260-L302)

| Method | Rank |
| --- | ---: |
| Flat | Miss |
| Tree | 4 |
| Tree + headings | 1 |

Flat split the key sentence between “member” and “functions”.
Tree kept the sentence in one chunk. The heading path increased its cosine score from 0.589 to 0.709 before aggregation.

**Possible improvement.** Test a small overlap between adjacent chunks to keep sentences intact at chunk boundaries.

### [templates-local-05](data/questions/templates/local.json#L30-L36) · Token limit

Can a member function template participate in virtual dispatch directly or through a specialization that matches a virtual function of a base class?

**Correct section** [13.7.3, paragraphs 3 and 4](https://timsong-cpp.github.io/cppwp/n4950/temp.mem#3) · multilingual-e5-small · 500 words · [Full rankings](tests/fixtures/templates/multilingual-e5-small/500.json#L174-L216)

| Method | Rank |
| --- | ---: |
| Flat | 10 |
| Tree | Miss |
| Tree + headings | Miss |

The first two paragraphs exceeded the E5 limit of 512 tokens.
For both tree methods, E5 truncated the first chunk before the rules in paragraphs 3 and 4.
The best flat chunk for this section started two words into paragraph 3.
E5 kept the rest of paragraph 3 and the rule in paragraph 4.
At [192 words](tests/fixtures/templates/multilingual-e5-small/192.json#L174-L216), all three methods ranked section 13.7.3 first.

**Possible improvement.** Split the text by token count. Allow space for headings, the model prefix and special tokens.

### [concurrency-cross-reference-07](data/questions/concurrency/cross-reference.json#L50-L57) · Cross-reference

What exception guarantees must a custom mutex provide for `lock()` and `unlock()` when used with `lock_guard`?

**Correct section** [33.2.5.2, paragraphs 2 and 5](https://timsong-cpp.github.io/cppwp/n4950/thread.req.lockable.basic#2) · BGE-M3 · 96 words · [Full rankings](tests/fixtures/concurrency/bge-m3/96.json#L1131-L1173)

| Method | Rank |
| --- | ---: |
| Flat | Miss |
| Tree | Miss |
| Tree + headings | Miss |

All three methods ranked [section 33.6.5.2 on `lock_guard`](https://timsong-cpp.github.io/cppwp/n4950/thread.lock.guard#1) first.
Its only internal reference points to section 33.2.5.2, which contains both exception rules.
None of the methods use this reference to calculate scores.

**Possible improvement.** Add cross-references to the section tree to form a graph.
Use the score of each top result to increase the scores of the sections it cites.

### [templates-cross-reference-05](data/questions/templates/cross-reference.json#L34-L41) · Equal scores

The constraint check for a class template name depends on whether its arguments are dependent. Is a non-type argument dependent if its type is fixed but its constant expression is value-dependent?

**Correct section** [13.8.3.5, paragraph 2](https://timsong-cpp.github.io/cppwp/n4950/temp.dep.temp#2) · Both models gave the same ranks.

| Words | Flat rank | Tree rank | Tree + headings rank | Full rankings |
| ---: | ---: | ---: | ---: | --- |
| 96 | 1 | 1 | 1 | [BGE-M3](tests/fixtures/templates/bge-m3/96.json#L1045-L1087) · [E5 Small](tests/fixtures/templates/multilingual-e5-small/96.json#L1045-L1087) |
| 192 | 2 | 1 | 1 | [BGE-M3](tests/fixtures/templates/bge-m3/192.json#L1045-L1087) · [E5 Small](tests/fixtures/templates/multilingual-e5-small/192.json#L1045-L1087) |

At both sizes, the best flat chunk contained the same 68 words from section 13.8.3.5, including the full rule.
The number of words from section 13.8.3.4 increased from 28 to 124.
Flat gave both sections the same score and ranked the section with more words in the chunk first.

**Possible improvement.** For equal scores, compare the question with each section's part of the chunk separately.

## Run

```sh
git lfs install --local
git lfs pull
cargo run --locked
```
