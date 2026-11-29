## MODIFIED Requirements

### Requirement: Files that are not checked
A file SHALL yield no pieces when it matches a glob of the excluded paths, when it was deleted, when it is binary, or when neither its extension nor its name names one of the five code languages or the eight config languages. The code languages are Java (`.java`), Go (`.go`), Rust (`.rs`), Python (`.py`) and TypeScript (`.ts`, `.tsx`, `.mts`, `.cts`).

#### Scenario: An excluded file is dropped
- **GIVEN** a git repository whose settings exclude the folder generated
- **AND** a commit that changes a method in a file under generated and a method in another file
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists only the method in the other file

#### Scenario: A file of another language is dropped
- **GIVEN** a git repository whose last commit changes a Kotlin file and a Go file
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists only pieces of the Go file

#### Scenario: A deleted file is dropped
- **GIVEN** a git repository whose last commit deletes a Java file
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists no piece of that file

#### Scenario: A file with no known extension or name is dropped
- **GIVEN** a git repository whose last commit changes a Markdown file and a YAML file
- **AND** a file rule for YAML
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists the file piece of the YAML file
- **AND** the summary line counts 1 file

### Requirement: Untracked files in the uncommitted mode
The uncommitted mode SHALL also check every untracked file that git does not ignore, with every line of the file counted as changed, read from the working tree. The unstaged mode, the staged mode, the last-commit mode, the range mode and the branch mode SHALL NOT check untracked files. An untracked file SHALL still be dropped when it matches a glob of the excluded paths, when it is binary, or when neither its extension nor its name names a code or config language.

#### Scenario: An untracked file is checked with the uncommitted changes
- **GIVEN** a git repository with one unstaged change to a method of a tracked file
- **AND** an untracked Go file of one function
- **WHEN** the user asks for a dry run of the uncommitted changes
- **THEN** the output lists the changed method and the function of the untracked file

#### Scenario: Every line of an untracked file is changed
- **GIVEN** a git repository with an untracked Python file of two functions
- **WHEN** the user asks for a dry run of the uncommitted changes with a method rule and a diff rule for Python
- **THEN** the output lists both functions with the method rule
- **AND** the output lists one diff piece from the first line of the file to its last line

#### Scenario: An ignored untracked file is not checked
- **GIVEN** a git repository whose .gitignore names the folder build
- **AND** an untracked Go file under build and an untracked Go file outside it
- **WHEN** the user asks for a dry run of the uncommitted changes
- **THEN** the output lists only the function of the file outside build

#### Scenario: An excluded untracked file is not checked
- **GIVEN** a git repository whose settings exclude the folder generated
- **AND** an untracked Go file under generated and an untracked Go file outside it
- **WHEN** the user asks for a dry run of the uncommitted changes
- **THEN** the output lists only the function of the file outside generated

#### Scenario: The unstaged mode does not check an untracked file
- **GIVEN** a git repository with one unstaged change to a method of a tracked file
- **AND** an untracked Go file of one function
- **WHEN** the user asks for a dry run of the unstaged changes
- **THEN** the output lists only the changed method

#### Scenario: The staged mode does not check an untracked file
- **GIVEN** a git repository with one staged change to a method of a tracked file
- **AND** an untracked Go file of one function
- **WHEN** the user asks for a dry run of the staged changes
- **THEN** the output lists only the changed method

#### Scenario: The last-commit mode does not check an untracked file
- **GIVEN** a git repository whose last commit changes one method
- **AND** an untracked Go file of one function
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists only the method changed by the last commit

#### Scenario: The branch mode does not check an untracked file
- **GIVEN** a git repository whose branch left the base branch main and then changed one method in a new commit
- **AND** an untracked Go file of one function
- **WHEN** the user asks for a dry run with no check mode
- **THEN** the output lists only the method changed in the commit

## ADDED Requirements

### Requirement: Config languages
A file SHALL have a config language found by its extension: `toml` (`.toml`), `yaml` (`.yaml`, `.yml`), `json` (`.json`), `xml` (`.xml`), `gradle` (`.gradle`, `.gradle.kts`), `sql` (`.sql`), `dockerfile` (`.dockerfile`); or, when no extension names a language, by its name: `dockerfile` for `Dockerfile`, `Containerfile` and a name that starts with `Dockerfile.`, and `gomod` for `go.mod`. A rule's language set SHALL name a config language by that id.

#### Scenario: A config file is read by its extension
- **GIVEN** a git repository whose last commit changes a TOML file, a YAML file, a JSON file, an XML file, a Gradle Kotlin script and a SQL file
- **AND** a file rule for the six config languages of those files
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists the file piece of each of the six files with that rule

#### Scenario: A config file is read by its name
- **GIVEN** a git repository whose last commit changes a Dockerfile, a Dockerfile named for its worker stage, a Containerfile and a Go module file
- **AND** a file rule for the Dockerfile and Go module languages
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists the file piece of each of the four files with that rule

#### Scenario: A rule of a code language does not reach a config file
- **GIVEN** a git repository whose last commit changes a YAML file
- **AND** a file rule whose only language set is Go
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists no pair with that rule

### Requirement: A config file gives file and diff pieces
A file of a config language SHALL give a file piece and, outside the every-file mode, a diff piece for every run of adjacent changed lines, named by the file's base name; it SHALL give no method piece and no class piece.

#### Scenario: A changed config file gives a file piece and a diff piece
- **GIVEN** a git repository whose last commit changes lines 3 to 4 of a YAML file
- **AND** a method rule, a class rule, a file rule and a diff rule for YAML
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists the whole file with the file rule
- **AND** the output lists a diff piece of lines 3 to 4 with the diff rule
- **AND** the output lists no pair with the method rule or the class rule

### Requirement: A long config file is not checked
A config file piece SHALL be paired with a file rule only when the file's line count is within the rule's size limit, or the shared one when the rule has none, so a config file longer than the limit is not checked.

#### Scenario: A config file over the size limit is not paired
- **GIVEN** a git repository whose last commit changes a YAML file of 30 lines
- **AND** a file rule for YAML with a size limit of 1 to 20 lines
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists no pair with that rule
