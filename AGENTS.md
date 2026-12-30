# Project rules

## Language

- Use ASD-STE100 English for all project text.
- Use UTF-8 for all text files.
- Keep the original text of each source.
- Do not write comments in code.
- Keep the README short enough to read in one minute.
- Include the task, sources, procedure, results, and errors in the README.

## Rust design

- Put code in `src/` and data in `data/`.
- Put unit tests in the same file as the code they test.
- Use `#[cfg(test)]` on each unit test module.
- Put integration tests in `tests/`.
- Apply the SOLID principles.
- Give each module one responsibility.
- Keep each public interface small.
- Pass dependencies as arguments. Use a trait when implementations can change.
- Keep file access, network access, and model calls outside the search and scoring functions.
- Keep the main function small. Use it to connect the components.

## Functional programming

- Prefer small, pure functions. The same inputs must give the same result.
- Combine functions that transform data in steps.
- Prefer immutable values and shared references.
- Keep changes to state local. Do not use shared mutable global state.
- Use iterators when they make the operation clear.
- Use `Option` for missing values and `Result` for errors.
- Test each calculation without files, network access, or a model.

## Portability

- Write platform-independent code.
- Use the same build, run, and test commands on Linux, macOS, and Windows.
- Use Rust libraries for file access, downloads, and PDF processing.
- Use `Path` and `PathBuf` to build paths.
- Do not require a specific shell or an operating system utility.
- Keep the model runtime optional.

## Experiment

- Keep the source files unchanged.
- Select complete chapters in the configuration.
- Include all three corpora in each standard run.
- Use chapters 11 and 12 together. Use chapters 13 and 33 as separate corpora.
- Use 10 local, 10 hierarchical, and 10 cross-reference questions per corpus.
- Keep each corpus, its questions, and its vectors separate.
- Give each corpus the same weight. Calculate the mean before you round the scores.
- Run all three search methods with BGE-M3 and multilingual-e5-small.
- Test 32, 96, 192, and 500 words per chunk with each model.
- Report each model and chunk size separately. Use the same questions in each comparison.
- Set the questions, correct sections, and parameters before the test.
- Do not use test results to adjust the methods.

## Quality

- Accept no warnings or errors in local builds or in GitHub Actions.
- Run GitHub Actions on Linux only.
- Run `cargo verify` in both environments.
- Fix the cause of each warning. Do not suppress warnings.
- Pin the toolchain, dependencies, model files, and test environment.
- Use the committed lock file for each build and test.

## Git

- Use Git LFS for binary files.
- Use only the Git identity of the repository owner.
- Make one small, complete change per commit.
- Run the tests before each commit.
- Make sure each commit works after application or removal.
- Write only a subject line.
- Start with a verb in the imperative form.
- Use an initial capital letter.
- Omit the final period.
- Use 50 characters or fewer when possible.
- Do not exceed 80 characters.
