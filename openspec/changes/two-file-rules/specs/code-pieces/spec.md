## ADDED Requirements

### Requirement: The pair file of a test
For a piece checked by a two-file rule, the pair file SHALL be found by file name conventions, never by the model, and SHALL be the first of its candidate files that exists:

| Language | Test file | Candidate pair files |
|---|---|---|
| Java | `FooTest.java`, `FooTests.java`, `FooIT.java` | `Foo.java` in the same folder; the same path with a `src/test/` part read as `src/main/` |
| Go | `foo_test.go` | `foo.go` in the same folder |
| Python | `test_foo.py`, `foo_test.py` | `foo.py` in the same folder; in the parent folder when the test is in a folder named `tests` or `test`; under `src/` with the rest of the path |
| TypeScript | `foo.test.ts`, `foo.spec.ts` (and `.tsx`) | `foo.ts`, then `foo.tsx`, in the same folder; in the parent folder when the test is in a folder named `__tests__` |
| Rust | `foo_test.rs` | `foo.rs` in the same folder |
| Rust | any other file | the file itself |

A file of another form SHALL have no candidate pair file, except in Rust.

#### Scenario: The pair file is found in each language
- **GIVEN** a git repository with a test file and its source file for each of the five languages, named by the conventions of that language
- **AND** a two-file rule for all five languages that fits each test method
- **WHEN** the user asks for a dry run of every file
- **THEN** each test method is listed with the method of the source file of its language as its pair

#### Scenario: A Java test under the test sources finds the main sources
- **GIVEN** a git repository with a Java test class under the test source folder and the class it tests under the main source folder, at the same package path
- **AND** a two-file rule for Java that fits the test method
- **WHEN** the user asks for a dry run of every file
- **THEN** the test method is listed with the tested method of the main source folder as its pair

#### Scenario: A Rust test in a tests module pairs with its own file
- **GIVEN** a git repository with a Rust file that holds a function and a tests module whose test calls that function
- **AND** a two-file rule for Rust that fits the test function
- **WHEN** the user asks for a dry run of every file
- **THEN** the test function is listed with the function of the same file as its pair

### Requirement: The tested method of a test
The pair piece SHALL be one method of the pair file, found without the model: a method that the test piece calls by its name, other than the test piece itself and other than a test: a Java method with a test annotation, a Go function whose name starts with Test, a Python function whose name starts with test, a Rust function with a test attribute, a TypeScript test callback. When the test calls several, the pair SHALL be the one whose name the test's name holds, ignoring case and underscores; when several or none of them are held, the one with the longest name; when still tied, the first in the file. When the test calls no method of the pair file, the test SHALL have no pair.

#### Scenario: The called method is the pair
- **GIVEN** a git repository with a Go source file of the methods Parse and Format and a test file whose test calls Parse only
- **AND** a two-file rule for Go that fits the test
- **WHEN** the user asks for a dry run of every file
- **THEN** the test is listed with Parse as its pair

#### Scenario: The test name picks among called methods
- **GIVEN** a git repository with a Python source file of the functions parse_date and normalize and a test test_parse_date that calls both
- **AND** a two-file rule for Python that fits the test
- **WHEN** the user asks for a dry run of every file
- **THEN** the test is listed with parse_date as its pair

### Requirement: A test with no pair is not checked
A piece that a two-file rule fits but that has no pair file or no tested method SHALL not be checked with that rule and SHALL cost no model call; a dry run SHALL list it with a mark that no pair was found and SHALL not count it as a pair.

#### Scenario: A test whose source file is missing
- **GIVEN** a git repository with a Go test file and no Go file of the same name
- **AND** a two-file rule for Go that fits its test
- **WHEN** the user asks for a dry run of every file
- **THEN** the output lists the test with the rule and a mark that no pair was found
- **AND** the summary line counts no pair and no model call for it

### Requirement: Pair paths of a project
A language set of a two-file rule MAY name its own pair paths: candidate pair files written as patterns of the test file's folder, its name stem with the language's test marks taken away, and its extension. When a language set names pair paths, they SHALL replace the built-in candidates of that language, in their order.

#### Scenario: A project's own layout
- **GIVEN** a git repository with a Go test file in a folder named spec and its source file of the same stem in a sibling folder named impl
- **AND** a two-file rule for Go whose pair paths name the sibling impl folder
- **WHEN** the user asks for a dry run of every file
- **THEN** the test is listed with the tested method of the impl folder as its pair

### Requirement: The pair file is read from the working tree
A pair file SHALL be taken from the changed files of the run when it is one of them, and otherwise SHALL be read from the working tree of the repository, whatever the check mode. A pair file read from the working tree SHALL have no changed lines.

#### Scenario: A changed test with an unchanged source file
- **GIVEN** a git repository whose last commit changes only a Go test file
- **AND** a two-file rule for Go that fits its test
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the test is listed with its tested method from the unchanged source file as its pair

### Requirement: Dry run shows the pair
For a pair of a two-file rule, the dry run line SHALL be followed by one line with the pair file's path, the tested method's line range and its name.

#### Scenario: The pair line follows the pair
- **GIVEN** a git repository with a Go test file and its source file
- **AND** a two-file rule for Go that fits the test
- **WHEN** the user asks for a dry run of every file
- **THEN** the line of the test and the rule is followed by a line with the source file's path, the tested method's line range and its name

### Requirement: A TypeScript test callback is a method piece
In TypeScript, a call of `it` or `test` whose last argument is a function SHALL be cut as a method piece, named by its first argument's text without quotes, from the call's first line to its last line.

#### Scenario: Test callbacks are method pieces
- **GIVEN** a git repository whose last commit changes a TypeScript test file with two test callbacks inside a describe block
- **WHEN** the user asks for a dry run of the last commit with a method rule for TypeScript
- **THEN** the output lists each test callback as a method piece named by its title
