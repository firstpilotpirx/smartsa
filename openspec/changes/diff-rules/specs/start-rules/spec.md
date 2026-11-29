## ADDED Requirements

### Requirement: The start rule X01 reports a message that contradicts the change
The start rule X01 SHALL be built into the binary as a change rule that needs a commit message, with a language set for all five languages, and the example settings file SHALL turn it on. With the example settings file, a commit whose message contradicts its change of a method SHALL be reported by X01 with the file, line and quote, and a commit whose message matches its change SHALL give no X01 finding.

#### Scenario: A contradicting message is reported in each language
- **GIVEN** a git repository holding the X01 sample code of one of the five languages
- **AND** a last commit that changes the behavior of one method and one more method, with a message that names only the second change
- **AND** the example settings file
- **AND** a stub model server that reports a violation only for the first method with the rule X01
- **WHEN** smartsa checks the last commit
- **THEN** the model server was asked about both methods with the rule X01 and the commit message
- **AND** the report lists one X01 finding, with the first method's file, line and quote
- **AND** the run exits with code 1

#### Scenario: X01 does not run with no commit message
- **GIVEN** a git repository holding the X01 sample code of Go with an uncommitted change to one method
- **AND** the example settings file
- **AND** a stub model server
- **WHEN** smartsa checks the uncommitted changes
- **THEN** the model server was not asked with the rule X01
