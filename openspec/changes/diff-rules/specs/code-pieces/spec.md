## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Pieces at four scopes
Changed code SHALL be cut into pieces at four scopes, besides the change pieces: a method piece for every function or method that holds a changed line and is not inside another function; a class piece for every outermost type declaration that holds one; a file piece for every changed file; a diff piece for every run of adjacent changed lines. A piece SHALL keep its file, first and last line, name and changed lines.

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

### Requirement: A rule fits a piece only when every filter passes
A rule SHALL be paired with a piece only when the rule is turned on for the run; its scope equals the piece's scope; the rule does not need a commit message or the piece has one; one of its language sets holds the piece's language; that set's paths are empty or one matches the file; the piece's line count is within the rule's size limit, or the shared one when the rule has none; the name regex is empty or finds the piece's name; the body regex is empty or finds the piece's text; and the skip regex is empty or does not find it.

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
