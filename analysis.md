# Error analysis

Each case uses the same model and chunk size for all three methods.
The rank is the position of the correct section. A miss means the section is outside the first ten results.

## L07 · Heading context

Which member functions can match a pointer to a member function when I take the address of an overload?

**Correct section** [12.3, paragraph 4](https://timsong-cpp.github.io/cppwp/n4950/over.over#4) · BGE-M3 · 96 words · [Full rankings](tests/fixtures/classes/bge-m3/96.json#L260-L302)

| Method | First result | Second result | Rank |
| --- | --- | --- | ---: |
| Flat | 12.2.2.2.2 | 11.4.1 | Miss |
| Tree | 12.5 | 12.2.2.1 | 6 |
| Tree + headings | **12.3** | 12.4.6 | 1 |

Flat ranked a function call first. The question asks about the address of a function.
Both tree methods selected the same chunk as the best match in section 12.3.
The heading path includes *Address of an overload set*.
It increased the cosine score of this chunk from 0.59 to 0.71.

**Possible improvement.** Test headings with Flat. If a chunk spans two sections, score it separately with each heading path.

## t-L05 · Token limit

Can a member function template be virtual? Can one of its specializations override a virtual function of a base class?

**Correct section** [13.7.3, paragraphs 3 and 4](https://timsong-cpp.github.io/cppwp/n4950/temp.mem#3) · multilingual-e5-small · 500 words · [Full rankings](tests/fixtures/templates/multilingual-e5-small/500.json#L174-L216)

| Method | First result | Second result | Rank |
| --- | --- | --- | ---: |
| Flat | 13.7.4 | **13.7.3** | 2 |
| Tree | 13.7.7.2 | 13.9.4 | Miss |
| Tree + headings | 13.7.7.2 | 13.7.2.2 | Miss |

The first two paragraphs exceed the E5 limit of 512 tokens.
Both tree methods lost paragraphs 3 and 4 when E5 cut the text.
The best [flat chunk](data/chunks/templates/500.json#L293-L306) starts two words into paragraph 3. Both rules fit within the limit.
Sections 13.7.3 and 13.7.4 share its score. Section 13.7.4 ranks first because it has more words in the chunk.
At [192 words](tests/fixtures/templates/multilingual-e5-small/192.json#L174-L216), all three methods ranked 13.7.3 first.

**Possible improvement.** Split the text by token count. Reserve space for the heading path, model prefix and special tokens.

## c-C07 · Cross-reference

I use a custom mutex with `lock_guard`. If its `lock()` throws, can it leave the caller with the lock? Can its `unlock()` throw?

**Correct section** [33.2.5.2, paragraphs 2 and 5](https://timsong-cpp.github.io/cppwp/n4950/thread.req.lockable.basic#2) · BGE-M3 · 96 words · [Full rankings](tests/fixtures/concurrency/bge-m3/96.json#L1131-L1173)

| Method | First result | Second result | Rank |
| --- | --- | --- | ---: |
| Flat | 33.7.4 | 33.6.5.2 | Miss |
| Tree | 33.7.4 | 33.6.5.2 | Miss |
| Tree + headings | 33.6.5.2 | 33.7.4 | Miss |

All three methods found [the section on `lock_guard`](https://timsong-cpp.github.io/cppwp/n4950/thread.lock.guard#1) in the first two results.
Its first paragraph refers to the `Cpp17BasicLockable` requirements in section 33.2.5.2.
That section contains both exception rules. None of the methods use cross-references to calculate scores.

**Possible improvement.** Increase the scores of sections that the first two results cite. Then rank the sections again.
