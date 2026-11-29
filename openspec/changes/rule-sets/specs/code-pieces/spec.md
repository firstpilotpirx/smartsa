## MODIFIED Requirements

### Requirement: A rule fits a piece only when every filter passes
A rule SHALL be paired with a piece only when the rule is turned on for the run; its scope equals the piece's scope; one of its language sets holds the piece's language; that set's paths are empty or one matches the file; the piece's line count is within the rule's size limit, or the shared one when the rule has none; the name regex is empty or finds the piece's name; the body regex is empty or finds the piece's text; and the skip regex is empty or does not find it.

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
