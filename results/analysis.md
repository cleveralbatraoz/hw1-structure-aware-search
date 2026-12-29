# Error analysis

The lists show the first ten section IDs in rank order. Bold text identifies a correct section.
The [questions](../data/questions) give the paragraph numbers for each answer.

## L07 · Address of an overloaded member function

Which functions match a pointer to a member function?

- Correct section — [12.3](https://timsong-cpp.github.io/cppwp/n4950/over.over#4)
- Flat — 12.2.2.2.2, 11.4.1, 11.4.2, 11.4.6, 12.2.2.2.1, 12.2.2.1, 12.2.1, 12.1, 11.10.4, 11.4.3
- Tree — **12.3**, 12.4.6, 12.2.2.1, 12.5, 12.2.2.2.2, 12.2.2.3, 12.4.2, 12.4.3.1, 12.2.2.2.3, 12

The best flat match describes a call to a named function.
The best tree match contains the pointer rule and the title *Address of an overload set*.
The correct section moved from outside the first ten to rank 1.

**Possible improvement.** Compare both splits with identical titles to measure the effect of the split alone.

## H06 · Candidates for a call

How does the candidate set change if the name in `f(x)` refers to a function or a class object?

- Correct sections — [12.2.2.2.1](https://timsong-cpp.github.io/cppwp/n4950/over.match.call.general), [12.2.2.2.2](https://timsong-cpp.github.io/cppwp/n4950/over.call.func), [12.2.2.2.3](https://timsong-cpp.github.io/cppwp/n4950/over.call.object)
- Flat — 12.2.2.1, 12.3, 12.2.1, 12.2.3, 12.2.2.3, **12.2.2.2.3**, **12.2.2.2.2**, 12.2.2.4, 11.4.8.1, 11.4.6
- Tree — **12.2.2.2.3**, 12.2.2.3, 12.2.2.1, 12.2.4.2.1, 12.2.2.5, 11.4.8.3, 12.2.2.4, 12.2.4.1, 12.2.3, 12.2.4.3

One flat chunk contains 20 words from the named function rule and 76 from the class object rule.
These sections share a score and occur at ranks 7 and 6.
The first tree result contains a function pointer example. The other two required sections are missing from the first ten.

**Possible improvement.** Search for each case separately. Merge the results and check coverage of all required sections.

## C01 · Hiding and overriding

Does a derived copy assignment operator override a virtual base copy assignment operator?

- Correct section — [12.4.3.2](https://timsong-cpp.github.io/cppwp/n4950/over.ass#3)
- Flat — **12.4.3.2**, 11.4.6, 11.4.5.3, 12.4.4, 11.7.3, 11.7.1, 11.8.3, 11.2, 11.1, 11.7.4
- Tree — 11.4.6, **12.4.3.2**, 11.7.2, 11.7.3, 11.4.5.3, 11.7.1, 11.4, 11.4.8.3, 11.8.3, 11.2

The tree ranks the [source paragraph](https://timsong-cpp.github.io/cppwp/n4950/class.copy.assign#8) first.
Its title and text match the words about copy assignment and hiding.
The linked section gives the rule for virtual assignment. The flat method ranks it first.

**Possible improvement.** Follow links from the best matches and compare each target with the question.

## C05 · Inherited constructors

When does the program initialize the parameters of an inherited constructor?

- Correct section — [11.9.4](https://timsong-cpp.github.io/cppwp/n4950/class.inhctor.init#1)
- Flat — 12.2.2.8, 12.2.2.4, 12.2.2.3, 12.2.2.7, 11.4.5.3, 11.9.5, **11.9.4**, 11.9.3, 12.2.2.5, 12.2.4.2.6
- Tree — 12.2.2.4, 12.2.2.8, 12.2.1, **11.9.4**, 12.2.4.2.1, 12.2.2.5, 12.2.4.2.6, 12.2.2.7, 12.2.2.1, 12.2.2

Both methods rank constructor selection above the time of initialization.
The best flat chunk for 11.9.4 contains 38 words from that section and 58 from 11.9.5.
The latter section gets the higher rank in the tie. The tree keeps the two sections separate.

**Possible improvement.** Give the question about time more weight than the introductory sentence.

## Limits

All 18 parent sections contain headings only. The correct sections all contain text.
Parent sections occupy 10 of the 150 places in the first five tree results.
Parent promotion alone cannot improve the first correct rank on this test.
The two methods also differ in chunk boundaries and heading context.

Each method returned all required sections in the first five results for 6 of the 10 hierarchical questions.
A hit can therefore represent an incomplete answer. The results apply to these 30 questions only.
The proposed changes need a separate development set.
