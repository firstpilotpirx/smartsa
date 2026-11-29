## ADDED Requirements

### Requirement: A two-file finding shows its pair
A finding of a two-file rule SHALL show, after its reason, one more line with the path, first line and name of the other piece of its pair: the tested method for a finding in the test, the test for a finding in the tested method.

#### Scenario: A finding in the test shows the tested method
- **GIVEN** a finished check with a finding of a two-file rule in a test, paired with a tested method
- **WHEN** the report is written
- **THEN** after the finding's reason the report shows the tested method's path, first line and name

#### Scenario: A one-piece finding has no pair line
- **GIVEN** a finished check with a finding of a one-piece rule
- **WHEN** the report is written
- **THEN** the finding shows no pair line

### Requirement: A test with no pair is noted in verbose mode
In verbose mode, each piece that a two-file rule fits but that has no pair SHALL be noted on the error stream with the rule id, the file and line of the piece, its name and why no pair was found: no pair file, or no tested method. Out of verbose mode it SHALL not be noted.

#### Scenario: Verbose notes the missing pair
- **GIVEN** a git repository with a Go test file and no Go file of the same name
- **AND** a two-file rule for Go that fits its test
- **AND** a stub model server
- **WHEN** smartsa checks every file in verbose mode
- **THEN** the error output notes the rule id, the test's file, line and name and that no pair file was found
- **AND** the model server was not asked about the test

#### Scenario: No note out of verbose mode
- **GIVEN** a git repository with a Go test file and no Go file of the same name
- **AND** a two-file rule for Go that fits its test
- **AND** a stub model server
- **WHEN** smartsa checks every file
- **THEN** the error output holds no note about the test
