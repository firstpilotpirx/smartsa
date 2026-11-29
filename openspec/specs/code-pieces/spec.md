# code-pieces Specification

## Purpose
What smartsa checks in each mode: which files and lines count as changed, how changed code is cut into pieces, which rules are picked for each piece, and how a dry run lists the result without asking the model.

## Requirements

### Requirement: Changed lines per mode
The check mode SHALL decide which files and lines count as changed: the commits of the branch since it left the base, the diff between two refs, staged and unstaged changes, only staged, only unstaged, the last commit, a ready unified diff from a file or standard input, or every file of the working tree that git does not ignore, with all its lines. The code that is cut SHALL be the version the mode checks: the commit at the end of the diff, the staged text, or the working tree.

#### Scenario: The branch is checked against its base
- **GIVEN** a git repository whose branch left the base branch main and then changed one method in a new commit
- **AND** an uncommitted change to another method
- **WHEN** the user asks for a dry run with no check mode
- **THEN** the output lists the method changed in the commit
- **AND** the output does not list the method changed only in the working tree

#### Scenario: Two refs are checked
- **GIVEN** a git repository with three commits, each changing a different method
- **WHEN** the user asks for a dry run of the range from the first commit to the third
- **THEN** the output lists the methods changed by the second and third commits
- **AND** the output does not list the method changed by the first commit

#### Scenario: Uncommitted changes are checked
- **GIVEN** a git repository with one staged change and one unstaged change, each to a different method
- **WHEN** the user asks for a dry run of the uncommitted changes
- **THEN** the output lists both methods

#### Scenario: Staged changes are checked alone
- **GIVEN** a git repository with one staged change and one unstaged change, each to a different method
- **WHEN** the user asks for a dry run of the staged changes
- **THEN** the output lists only the method with the staged change

#### Scenario: Unstaged changes are checked alone
- **GIVEN** a git repository with one staged change and one unstaged change, each to a different method
- **WHEN** the user asks for a dry run of the unstaged changes
- **THEN** the output lists only the method with the unstaged change

#### Scenario: The last commit is checked
- **GIVEN** a git repository whose last two commits each change a different method
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists only the method changed by the last commit

#### Scenario: A ready diff file is checked
- **GIVEN** a git repository and a unified diff file that changes one method of a file in the working tree
- **WHEN** the user asks for a dry run of that diff file
- **THEN** the output lists that method

#### Scenario: A diff from standard input is checked
- **GIVEN** a git repository and a unified diff that changes one method of a file in the working tree
- **WHEN** the user asks for a dry run with that diff on standard input
- **THEN** the output lists that method

#### Scenario: Every file is checked
- **GIVEN** a git repository with no changes and two tracked files of one method each
- **WHEN** the user asks for a dry run of every file
- **THEN** the output lists both methods

#### Scenario: Every file includes an untracked file
- **GIVEN** a git repository with one tracked file of one method
- **AND** an untracked file of one method that git does not ignore
- **WHEN** the user asks for a dry run of every file
- **THEN** the output lists both methods

#### Scenario: Every file skips a file deleted from the working tree
- **GIVEN** a git repository with two tracked files of one method each
- **AND** one of them deleted from the working tree but not from the index
- **WHEN** the user asks for a dry run of every file
- **THEN** the output lists only the method of the other file

### Requirement: A deletion marks the line above it
A change that only removes lines SHALL count the line above the removed lines as changed, or the first line when the removal is at the top of the file, so the code that lost the lines is still checked.

#### Scenario: A removed line marks its method
- **GIVEN** a git repository whose last commit only removed one line from inside a method
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists that method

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

### Requirement: Pieces at four scopes
Changed code SHALL be cut into pieces at four scopes, besides the change, class change and package pieces: a method piece for every function or method that holds a changed line and is not inside another function; a class piece for every outermost type declaration that holds one; a file piece for every changed file; a diff piece for every run of adjacent changed lines. A piece SHALL keep its file, first and last line, name and changed lines.

#### Scenario: A changed method is cut whole in each language
- **GIVEN** a git repository with one Java, Go, Rust, Python and TypeScript file, each with two methods
- **AND** a commit that changes one line inside the first method of each file
- **WHEN** the user asks for a dry run of the last commit with a method rule for all five languages
- **THEN** the output lists the first method of each file from its first line to its last line
- **AND** the output lists no second method

#### Scenario: A changed class and file are pieces
- **GIVEN** a git repository whose last commit changes one line inside a method of a Java class
- **WHEN** the user asks for a dry run of the last commit with a class rule and a file rule for Java
- **THEN** the output lists the class from its first line to its last line with the class rule
- **AND** the output lists the whole file with the file rule

#### Scenario: Adjacent changed lines make one diff piece
- **GIVEN** a git repository whose last commit changes lines 4 to 6 and line 20 of a Python file
- **WHEN** the user asks for a dry run of the last commit with a diff rule for Python
- **THEN** the output lists a diff piece of lines 4 to 6 and a diff piece of line 20

#### Scenario: A nested function belongs to its method
- **GIVEN** a git repository whose last commit changes a line inside a Python function nested in another function
- **WHEN** the user asks for a dry run of the last commit with a method rule for Python
- **THEN** the output lists the outer function as the only method piece

### Requirement: A piece holds its doc comment and annotations
A method or class piece SHALL start at the first line of the doc comments, comments, annotations, attributes or decorators that stand directly above it with no blank line between, so the name, body and skip regexes see them.

#### Scenario: An annotation starts the piece
- **GIVEN** a git repository whose last commit changes a Java method that has a doc comment and an annotation above it
- **WHEN** the user asks for a dry run of the last commit with a method rule for Java
- **THEN** the method piece starts at the first line of the doc comment

#### Scenario: A skip regex sees the annotation
- **GIVEN** a method rule for Java whose skip regex matches the annotation Cacheable
- **AND** a git repository whose last commit changes a Java method with that annotation above it
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists no pair of that method with the rule

### Requirement: Every-file mode cuts everything
In the every-file mode every line of every file that git does not ignore, tracked or untracked, SHALL count as changed, so every method, outermost type and file is a piece; this mode SHALL make no diff pieces.

#### Scenario: Every-file mode makes no diff pieces
- **GIVEN** a git repository with one tracked Rust file of two functions
- **WHEN** the user asks for a dry run of every file with a method rule and a diff rule for Rust
- **THEN** the output lists both functions with the method rule
- **AND** the output lists no pair with the diff rule

### Requirement: A rule fits a piece only when every filter passes
A rule SHALL be paired with a piece only when every filter passes: the rule is on for the run; its scope is the piece's scope; it needs no commit message or the piece has one; one of its language sets holds the piece's language and that set's paths are empty or one matches the file; the piece's line count is within the rule's size limit, else the shared one, or for a class or class change piece its short form's line count is; the name and body regexes are empty or find the piece's name and text; and the skip regex is empty or does not find the text.

#### Scenario: A disabled rule is not paired
- **GIVEN** a git repository whose last commit changes a Go method
- **AND** an available method rule for Go that the settings do not turn on
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists no pair with that rule

#### Scenario: A rule of another language set is not paired
- **GIVEN** a git repository whose last commit changes a Go method
- **AND** a method rule whose only language set is Python
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists no pair with that rule

#### Scenario: A rule outside its paths is not paired
- **GIVEN** a git repository whose last commit changes a Go method in the folder cmd
- **AND** a method rule for Go whose paths hold only the folder internal
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists no pair with that rule

#### Scenario: A piece outside the size limit is not paired
- **GIVEN** a git repository whose last commit changes a Go method of 2 lines
- **AND** a method rule for Go with a size limit of 3 to 120 lines
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists no pair with that rule

#### Scenario: The name regex picks the method
- **GIVEN** a git repository whose last commit changes the Go methods GetUser and SaveUser
- **AND** a method rule for Go whose name regex matches names that start with Get
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output pairs the rule with GetUser only

#### Scenario: The body regex picks the method
- **GIVEN** a git repository whose last commit changes two TypeScript methods, one of which calls fetch
- **AND** a method rule for TypeScript whose body regex matches fetch
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output pairs the rule with the method that calls fetch only

#### Scenario: A rule that needs a message is not paired without one
- **GIVEN** a git repository with an uncommitted change to a Go method
- **AND** a change rule for Go that needs a commit message
- **WHEN** the user asks for a dry run of the uncommitted changes
- **THEN** the output lists no pair with that rule

### Requirement: Rules chosen for the run
When the user names rules to run, by id or by prefix, only the available rules they match SHALL be paired, in place of the rules the settings turn on; a rule the user turns off for the run, by id or by prefix, SHALL not be paired.

#### Scenario: Only the named rule runs
- **GIVEN** a git repository whose last commit changes a Go method that two turned-on method rules fit
- **WHEN** the user asks for a dry run of the last commit with only the first rule
- **THEN** the output pairs the method with the first rule only

#### Scenario: A skipped rule does not run
- **GIVEN** a git repository whose last commit changes a Go method that two turned-on method rules fit
- **WHEN** the user asks for a dry run of the last commit and turns the first rule off
- **THEN** the output pairs the method with the second rule only

#### Scenario: A named prefix runs its group
- **GIVEN** a git repository whose last commit changes a Go method that the method rules P01, P02 and Q01 fit
- **AND** settings that turn on only the rule Q01
- **WHEN** the user asks for a dry run of the last commit with only the prefix P
- **THEN** the output pairs the method with P01 and P02 only

### Requirement: Dry run output
A dry run SHALL write the mode line, then the pairs under each file path, or folder path for a package piece, in path order, one line per pair (line range, scope, name, rule id, rule name), then a summary line with the numbers of pairs, model calls, pieces and files. A two-file pair SHALL be followed by a line with its pair piece; a piece with no pair SHALL be listed with a mark and counted as neither a pair nor a call; a pair of a short form SHALL end with a short-form mark. Each pair SHALL count its rule's votes as calls. A dry run SHALL ask no model and exit with code 0.

#### Scenario: The pairs and the call count are listed
- **GIVEN** a git repository whose last commit changes one Go method
- **AND** two method rules for Go that fit it, the second with 3 votes
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists the file path, then one line per rule with the method's line range and name
- **AND** the summary line reads 2 pairs, 4 model calls, 5 pieces and 1 file
- **AND** the run exits with code 0

#### Scenario: Nothing changed
- **GIVEN** a git repository with no uncommitted changes
- **WHEN** the user asks for a dry run of the uncommitted changes
- **THEN** the summary line reads 0 pairs, 0 model calls, 0 pieces and 0 files
- **AND** the run exits with code 0

#### Scenario: A short-form pair is marked
- **GIVEN** a git repository whose last commit changes a method of a Java class over a class rule's size limit whose short form fits it
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the class's pair line ends with the short-form mark

### Requirement: Dry run colour
The dry run output SHALL be coloured only when the standard output is a terminal and colour is not turned off; the colour setting `always` SHALL force colour, and `never`, the no-colour option or a non-empty `NO_COLOR` variable SHALL turn it off.

#### Scenario: Piped dry run output has no colour
- **GIVEN** a git repository whose last commit changes one Go method
- **WHEN** the user asks for a dry run of the last commit with the output sent to a file
- **THEN** the output holds no colour codes

#### Scenario: Dry run colour can be forced
- **GIVEN** a git repository whose last commit changes one Go method
- **WHEN** the user asks for a dry run of the last commit with colour set to always and the output sent to a file
- **THEN** the output holds colour codes

### Requirement: A dry run that cannot read the code fails
A dry run SHALL fail as a failed run, with exit code 2 and an error and a hint line, when a mode that reads git runs outside a git repository, when a ref of the mode is unknown, when a diff cannot be read or names a file missing from the working tree, or when a rule's regex or glob, or a glob of the excluded paths, does not compile; the error SHALL name the ref, file, or rule and key at fault (`settings.exclude_paths[N]` for an excluded-path glob).

#### Scenario: Outside a git repository the dry run fails
- **GIVEN** a folder with a valid settings file that is not a git repository
- **WHEN** the user asks for a dry run
- **THEN** the run fails with exit code 2
- **AND** the error output says the folder is not a git repository and has a hint line

#### Scenario: A diff file needs no git repository
- **GIVEN** a folder with a valid settings file that is not a git repository
- **AND** a unified diff file that changes one method of a file in that folder
- **WHEN** the user asks for a dry run of that diff file
- **THEN** the output lists that method
- **AND** the run exits with code 0

#### Scenario: An unknown base fails
- **GIVEN** a git repository with no branch named develop
- **WHEN** the user asks for a dry run of the branch against develop
- **THEN** the run fails with exit code 2
- **AND** the error output names develop and has a hint line

#### Scenario: A bad regex fails
- **GIVEN** a git repository whose settings file holds a rule N01 with a name regex that does not compile
- **WHEN** the user asks for a dry run
- **THEN** the run fails with exit code 2
- **AND** the error output names the rule N01 and its name regex key and has a hint line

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

### Requirement: A piece knows where it stands
Every piece SHALL carry, from the parser and the file path alone and never from the model, its path, package, class, function, signature, scope, first and last line and changed lines. The class SHALL be the chain of the types that hold it, outermost first. The signature SHALL be the declaration without body, doc comments, annotations, attributes or decorators, its white space collapsed. A fact the language or scope does not have SHALL be empty.

#### Scenario: A method's facts in each language
- **GIVEN** a git repository with one Java, Go, Rust, Python and TypeScript file, each holding a method of a type
- **AND** a commit that changes one line inside that method in each file
- **WHEN** the user checks the last commit with a method rule for all five languages
- **THEN** for each method the model receives its path, its package, its type as the class, its name as the function and its signature

#### Scenario: A nested class gives the full chain
- **GIVEN** a Java method total inside the class Inner nested in the class Outer
- **WHEN** a changed line in total is cut
- **THEN** the method piece's class is Outer.Inner and its function is total

### Requirement: The package of a piece per language
The package SHALL be the Java package declaration, the Go package clause, the Rust module path built from the file path below `src/`, the Python module built from the file path below a leading `src/`, and the TypeScript file path without its extension; a config file SHALL have no package. A package piece SHALL have its own name as its package.

#### Scenario: Package per language
- **GIVEN** a Java file declaring the package com.acme.billing, a Go file declaring the package billing, a Rust file at src/billing/order.rs, a Python file at src/acme/billing/order.py and a TypeScript file at src/billing/order.ts
- **WHEN** a changed method of each file is cut
- **THEN** the packages are com.acme.billing, billing, billing::order, acme.billing.order and src/billing/order

### Requirement: Class and function per scope
A method piece SHALL have its enclosing type chain as its class and its own name as its function; a Go method SHALL have its receiver type as its class. A class piece and a class change piece SHALL have their own chain as their class and no function or signature. A file piece SHALL have no class, function or signature. A package piece SHALL have its name as its package and no class, function or signature. A diff piece SHALL take the class, function and signature of the innermost method or class that holds its first line.

#### Scenario: A diff piece takes its method's facts
- **GIVEN** a changed line inside the Java method total of the class Order
- **WHEN** the diff piece of that line is cut
- **THEN** its class is Order, its function is total and its signature is the signature of total

#### Scenario: A Go method's class is its receiver
- **GIVEN** a Go method Total with the receiver (o *Order)
- **WHEN** a changed line in Total is cut
- **THEN** the method piece's class is Order and its signature is func (o *Order) Total() int

#### Scenario: A file piece has no class or function
- **GIVEN** a changed Java file with one class
- **WHEN** the file piece is cut
- **THEN** its path and package are set and its class, function and signature are empty

#### Scenario: A package piece has only its package
- **GIVEN** a changed Java file of the package com.acme.billing
- **WHEN** the package piece is cut
- **THEN** its path is the file's folder, its package is com.acme.billing and its class, function and signature are empty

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

### Requirement: Change pieces
Changed code SHALL also be cut into change pieces: one for every method piece whose method is found, by name, among the outermost methods of the file before the change; methods of one name SHALL be matched in file order. A change piece SHALL keep the method piece's file, lines, name, code and changed lines, and SHALL also carry the method's code before the change. A method with no match, a file with no version before the change and the every-file mode SHALL make no change piece.

#### Scenario: A changed method is a change piece in each language
- **GIVEN** a git repository with one Java, Go, Rust, Python and TypeScript file, each with two methods
- **AND** a commit that changes one line inside the first method of each file
- **WHEN** the user asks for a dry run of the last commit with a change rule for all five languages
- **THEN** the output lists a change piece of the first method of each file, from its first line to its last line
- **AND** the output lists no change piece of a second method

#### Scenario: A new method is not a change piece
- **GIVEN** a git repository whose last commit adds a new Go method to a file that already has another method
- **WHEN** the user asks for a dry run of the last commit with a change rule for Go
- **THEN** the output lists no pair with the change rule

#### Scenario: A new file has no change piece
- **GIVEN** a git repository whose last commit adds a new Python file of one function
- **WHEN** the user asks for a dry run of the last commit with a change rule for Python
- **THEN** the output lists no pair with the change rule

#### Scenario: Every-file mode makes no change pieces
- **GIVEN** a git repository with one tracked Rust file of one function
- **WHEN** the user asks for a dry run of every file with a change rule for Rust
- **THEN** the output lists no pair with the change rule

### Requirement: Code before the change
The code before the change SHALL be the version the mode compares against: the merge base for the branch, the first ref for a range, the parent of the last commit, the last commit for uncommitted and for staged changes, and the staged text for unstaged changes. For a ready diff it SHALL be rebuilt from the checked text and the diff's removed and added lines. A renamed file SHALL be read at its old path.

#### Scenario: The last commit is compared with its parent
- **GIVEN** a git repository whose last commit changes the return value of a Go method
- **AND** a change rule for Go and a stub model server
- **WHEN** smartsa checks the last commit
- **THEN** the model is asked with the method's code before the commit and its code after it

#### Scenario: Unstaged changes are compared with the staged text
- **GIVEN** a git repository with a staged change and then an unstaged change to one Java method
- **AND** a change rule for Java and a stub model server
- **WHEN** smartsa checks the unstaged changes
- **THEN** the model is asked with the staged code of the method as the code before the change

#### Scenario: A ready diff gives the code before it
- **GIVEN** a folder and a unified diff file that changes one line of a TypeScript method in that folder
- **AND** a change rule for TypeScript and a stub model server
- **WHEN** smartsa checks that diff file
- **THEN** the model is asked with the method's code before the diff, holding the removed line

### Requirement: Commit message of a change piece
A change piece SHALL carry the full messages of the mode's commits that change its file, oldest first, separated by a blank line: the commits of the branch since its base, the commits of a range, or the last commit. The working-tree modes and a ready diff SHALL give no message.

#### Scenario: The branch gives every message that touches the file
- **GIVEN** a git repository whose branch left main and then made two commits that change one Go method and one commit that changes another file
- **AND** a change rule for Go and a stub model server
- **WHEN** smartsa checks the branch against main
- **THEN** the model is asked with the messages of the two commits that change the method's file, oldest first
- **AND** the model is not asked with the message of the other commit

#### Scenario: Uncommitted changes have no message
- **GIVEN** a git repository with an uncommitted change to a Go method
- **AND** a change rule for Go that does not need a message and a stub model server
- **WHEN** smartsa checks the uncommitted changes
- **THEN** the model is asked with an empty commit message

### Requirement: The pair file of a test
For a piece checked by a two-file rule, the pair file SHALL be found by the file name conventions of the piece's language, never by the model: the first of the test file's candidate pair files that exists. A file that does not have the test form of its language SHALL have no candidate pair file, except in Rust.

#### Scenario: The pair file is found in each language
- **GIVEN** a git repository with a test file and its source file for each of the five languages, named by the conventions of that language
- **AND** a two-file rule for all five languages that fits each test method
- **WHEN** the user asks for a dry run of every file
- **THEN** each test method is listed with the method of the source file of its language as its pair

### Requirement: Pair files of Java and Go tests
A Java test file named `FooTest.java`, `FooTests.java` or `FooIT.java` SHALL have the candidates `Foo.java` in the same folder, then the same path with its `src/test/` part read as `src/main/`. A Go test file `foo_test.go` SHALL have the candidate `foo.go` in the same folder.

#### Scenario: A Java test under the test sources finds the main sources
- **GIVEN** a git repository with a Java test class under the test source folder and the class it tests under the main source folder, at the same package path
- **AND** a two-file rule for Java that fits the test method
- **WHEN** the user asks for a dry run of every file
- **THEN** the test method is listed with the tested method of the main source folder as its pair

### Requirement: Pair files of Python and TypeScript tests
A Python test file `test_foo.py` or `foo_test.py` SHALL have the candidates `foo.py` in the same folder, then in the parent folder when the test is in a folder named `tests` or `test`, then the same path under `src/`. A TypeScript test file `foo.test.ts` or `foo.spec.ts` (or `.tsx`) SHALL have the candidates `foo.ts`, then `foo.tsx`, in the same folder, then in the parent folder when the test is in a folder named `__tests__`.

#### Scenario: A Python test in a tests folder finds its parent folder
- **GIVEN** a git repository with a Python source file and its test file in a tests folder below it
- **AND** a two-file rule for Python that fits the test
- **WHEN** the user asks for a dry run of every file
- **THEN** the test is listed with the tested function of the parent folder as its pair

### Requirement: Pair files of Rust tests
A Rust test file `foo_test.rs` SHALL have the candidate `foo.rs` in the same folder; any other Rust file SHALL have itself as its candidate.

#### Scenario: A Rust test in a tests module pairs with its own file
- **GIVEN** a git repository with a Rust file that holds a function and a tests module whose test calls that function
- **AND** a two-file rule for Rust that fits the test function
- **WHEN** the user asks for a dry run of every file
- **THEN** the test function is listed with the function of the same file as its pair

### Requirement: The tested method of a test
The pair piece SHALL be one method of the pair file, found without the model, that the test piece calls by its name. When the test calls several, the pair SHALL be the one whose name the test's name holds, ignoring case and underscores; when several or none of them are held, the one with the longest name; when still tied, the first in the file. When the test calls no method of the pair file, the test SHALL have no pair.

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

### Requirement: A test is never the pair
The pair piece SHALL never be the test piece itself or another test: a Java method with a test annotation, a Go function whose name starts with Test, a Python function whose name starts with test, a Rust function with a test attribute, a TypeScript test callback.

#### Scenario: A called test is not the pair
- **GIVEN** a git repository with a Go test file whose test TestTotal calls a helper test TestSetup and the method Total of its source file
- **AND** a two-file rule for Go that fits TestTotal
- **WHEN** the user asks for a dry run of every file
- **THEN** TestTotal is listed with Total as its pair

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

### Requirement: Package pieces
Changed code SHALL also be cut into package pieces: one per folder and code language that holds a changed, added, deleted or renamed (new or old path) code file; in the every-file mode, one per folder of the files. A file that matches a glob of the excluded paths SHALL neither start a package piece nor be listed in one. Its path SHALL be the folder; its lines, numbered from 1, SHALL all count as changed. A config file SHALL give none.

#### Scenario: A changed class gives the package piece of its folder
- **GIVEN** a git repository with two Java files of the package com.acme.billing in one folder, each holding one class
- **AND** a commit that changes one line inside a method of the first class
- **WHEN** the user asks for a dry run of the last commit with a package rule for Java
- **THEN** the output lists one package piece com.acme.billing under the folder's path with the package rule
- **AND** the model would receive both file names and both class declaration lines

#### Scenario: A deleted file gives the package piece of its folder
- **GIVEN** a git repository with two Go files of the package billing in one folder
- **AND** a commit that deletes one of them
- **WHEN** the user asks for a dry run of the last commit with a package rule for Go
- **THEN** the output lists the package piece billing of that folder, listing only the file that is left

#### Scenario: A rename alone gives the package pieces of both folders
- **GIVEN** a git repository whose last commit only moves a Python file from the folder src/acme/billing to the folder src/acme/orders, with no change to its content
- **WHEN** the user asks for a dry run of the last commit with a package rule for Python
- **THEN** the output lists the package pieces acme.billing and acme.orders

#### Scenario: A config file gives no package piece
- **GIVEN** a git repository whose last commit changes a YAML file
- **AND** a package rule for YAML
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists no pair with the package rule

#### Scenario: An excluded file is left out of the package piece
- **GIVEN** a git repository whose settings exclude the files named Generated.java
- **AND** a folder of the Java files Invoice.java and Generated.java, and a commit that changes Invoice.java
- **WHEN** the user asks for a dry run of the last commit with a package rule for Java
- **THEN** the package piece lists Invoice.java and not Generated.java

### Requirement: The name and text of a package piece
A package piece SHALL be named by its package: the Java package or the Go package clause of the folder's first file in path order, else the module path of the folder (Rust below `src/`, Python below a leading `src/`, TypeScript the folder path). Its text SHALL hold, for each code file of its language directly in the folder in the working tree, in path order (in a git mode only the files git does not ignore), the file name and then the declaration line of each outermost class and function.

#### Scenario: Package names per language
- **GIVEN** a Go file declaring the package billing in the folder internal/bill, a Rust file at src/billing/order.rs, a Python file at src/acme/billing/order.py and a TypeScript file at src/billing/order.ts
- **WHEN** a changed method of each file is cut
- **THEN** the package pieces are named billing, billing, acme.billing and src/billing

### Requirement: Class change pieces
Changed code SHALL also be cut into class change pieces: one for every class piece whose class is found, by name and then in file order, among the outermost classes of the file before the change. A class change piece SHALL keep the class piece's facts and code and SHALL also carry the class's code before the change and the commit messages of a change piece. A class with no match, a file with no version before the change and the every-file mode SHALL make none; a change rule SHALL get none.

#### Scenario: A changed class is a class change piece
- **GIVEN** a git repository whose last commit changes one line inside a method of a Java class
- **WHEN** the user asks for a dry run of the last commit with a class change rule and a change rule for Java
- **THEN** the output lists a class change piece of the class with the class change rule
- **AND** the output lists a change piece of the method only with the change rule

#### Scenario: A new class is not a class change piece
- **GIVEN** a git repository whose last commit adds a new Java file of one class
- **WHEN** the user asks for a dry run of the last commit with a class change rule for Java
- **THEN** the output lists no pair with the class change rule

### Requirement: The short form of a large class
When a class piece or a class change piece is over a rule's size limit, the rule SHALL be paired with the piece's short form when the short form is within that limit: the class's declaration line and the first line of each direct member of its body, each with its own file line number, for the code before the change as well. A short form within the limit SHALL be paired in place of the dropped piece, and the dry run SHALL mark its pair line as a short form.

#### Scenario: A large class is checked in its short form
- **GIVEN** a git repository whose last commit changes a method of a Java class of 300 lines with 12 members
- **AND** a class rule for Java with a size limit of 1 to 200 lines
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output pairs the class with the rule, marked as a short form

#### Scenario: A short form over the limit is not paired
- **GIVEN** a git repository whose last commit changes a method of a Java class of 300 lines with 40 members
- **AND** a class rule for Java with a size limit of 1 to 20 lines
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists no pair with that rule

### Requirement: A moved class is a changed class
A changed line that is the package declaration of a Java file or the package clause of a Go file SHALL count every outermost class of the file as changed, so it gives a class piece and, with a version before the change, a class change piece.

#### Scenario: A class moved to another package is a class piece
- **GIVEN** a git repository whose last commit moves a Java file to another folder and changes only its package declaration
- **WHEN** the user asks for a dry run of the last commit with a class rule and a package rule for Java
- **THEN** the output lists the class piece of its class with the class rule
- **AND** the output lists the package pieces of the old and the new folder with the package rule
