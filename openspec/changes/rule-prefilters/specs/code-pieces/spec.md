## MODIFIED Requirements

### Requirement: A rule fits a piece only when every filter passes
A rule SHALL be paired with a piece only when every filter passes: the rule is on for the run; its scope is the piece's scope; it needs no commit message or the piece has one; one of its language sets holds the piece's language and that set's paths are empty or one matches the file; the piece's line count is within the rule's size limit, else the shared one; the name and body regexes are empty or find the piece's name and text; the skip regex is empty or does not find the text; the set does not need repeated lines or the piece has them; and the set's node kinds are empty or the piece holds one of them.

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

#### Scenario: A node kind picks the method
- **GIVEN** a git repository whose last commit changes two Java methods, one that throws an exception and one whose comment and string hold the word throw
- **AND** a method rule for Java whose node kinds hold throw
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output pairs the rule with the method that throws only

### Requirement: Dry run output
A dry run SHALL write the mode line, then the pairs under each file path in path order, one line per pair (line range, scope, name, rule id, rule name), then, when a filter skipped a pair, one line per rule with a skipped pair, in rule order, with the rule id and the number of its skipped pairs, then a summary line with the numbers of pairs, model calls, pieces, files and skipped pairs. A pair SHALL count as skipped when the piece has the rule's scope and a language of one of its language sets but another filter of the rule fit turns it away (the commit message, the paths, the size limit, the name, body or skip regex, the repeated lines or the node kinds). A two-file pair SHALL be followed by a line with its pair piece; a piece with no pair SHALL be listed with a mark and counted as neither a pair nor a call. Each pair SHALL count its rule's votes as calls. A dry run SHALL ask no model and exit with code 0.

#### Scenario: The pairs and the call count are listed
- **GIVEN** a git repository whose last commit changes one Go method
- **AND** two method rules for Go that fit it, the second with 3 votes
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists the file path, then one line per rule with the method's line range and name
- **AND** the summary line reads 2 pairs, 4 model calls, 4 pieces, 1 file and 0 skipped
- **AND** the run exits with code 0

#### Scenario: Nothing changed
- **GIVEN** a git repository with no uncommitted changes
- **WHEN** the user asks for a dry run of the uncommitted changes
- **THEN** the summary line reads 0 pairs, 0 model calls, 0 pieces, 0 files and 0 skipped
- **AND** the run exits with code 0

#### Scenario: The skipped pairs are counted per rule
- **GIVEN** a git repository whose last commit changes the Go methods GetUser, GetName and SaveUser
- **AND** a method rule P01 for Go whose name regex matches names that start with Get
- **AND** a method rule P02 for Python
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output pairs P01 with GetUser and GetName
- **AND** a skipped line names P01 with 1 skipped pair
- **AND** no skipped line names P02
- **AND** the summary line reads 1 skipped

### Requirement: Rules chosen for the run
When the user names rules to run, by id or by prefix, only the available rules they match SHALL be paired, in place of the rules the settings or the chosen rule set turn on; a rule the user turns off for the run, by id or by prefix, SHALL not be paired.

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

#### Scenario: A chosen rule set runs its rules
- **GIVEN** a git repository whose last commit changes a Go method that the method rules P01 and P02 fit
- **AND** settings that turn on only the rule P01 and hold a rule set nightly with P01 and P02
- **WHEN** the user asks for a dry run of the last commit with the rule set nightly
- **THEN** the output pairs the method with P01 and P02

## ADDED Requirements

### Requirement: Repeated lines of a piece
A piece SHALL have repeated lines when two of its lines have the same shape and differ in text. The shape of a line SHALL be its text with outer blanks removed, every name, number and string or character literal replaced by a mark of its kind, and inner blanks removed. A line whose shape holds fewer than two names or fewer than six signs SHALL have no shape.

#### Scenario: Repeated lines pick the method
- **GIVEN** a git repository whose last commit changes two Go methods, one with the lines `width := p.Right - p.Left` and `depth := p.Back - p.Left`, the other with no two lines of one shape
- **AND** a method rule for Go that needs repeated lines
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output pairs the rule with the method that has the two lines only

#### Scenario: Two equal lines are not repeated lines
- **GIVEN** a git repository whose last commit changes a Go method whose only two lines of one shape are the same text
- **AND** a method rule for Go that needs repeated lines
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists no pair with that rule

#### Scenario: Short lines are not repeated lines
- **GIVEN** a git repository whose last commit changes a Go method whose only lines of one shape are `return a` and `return b`
- **AND** a method rule for Go that needs repeated lines
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists no pair with that rule

### Requirement: Node kinds of a piece
Each piece of the five code languages SHALL hold the node kinds of the nodes that start within its lines in its syntax tree, outside comments and string literals. A piece of a config language SHALL hold no node kind.

#### Scenario: Each language gives each node kind
- **GIVEN** a git repository whose last commit adds, for each of the five code languages, one method per node kind that holds only that kind
- **AND** a method rule for all five languages per node kind, whose node kinds hold only that kind
- **WHEN** the user asks for a dry run of the last commit
- **THEN** each rule is paired with exactly the five methods of its node kind

### Requirement: Branch, loop, throw and catch nodes
The node kind `branch` SHALL be an if, a switch, a match or a conditional expression; `loop` a for, for-each, while, do or loop statement; `throw` a throw or raise statement, a call of panic in Go or the panic macro in Rust; `catch` a catch or except clause, or a call of recover in Go.

#### Scenario: A word in a comment is no node
- **GIVEN** a git repository whose last commit changes a Python method whose only raise stands in a comment
- **AND** a method rule for Python whose node kinds hold throw
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists no pair with that rule

### Requirement: Calls with two plain names
The node kind `call_with_two_names` SHALL be a call or an object creation whose arguments hold at least two plain names, a plain name being an argument that is only a name. A method's declaration SHALL not count as a call.

#### Scenario: A call with one plain name is not a call with two names
- **GIVEN** a git repository whose last commit changes a Go method whose only call is `move(a, 3)`
- **AND** a method rule for Go whose node kinds hold call_with_two_names
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists no pair with that rule
