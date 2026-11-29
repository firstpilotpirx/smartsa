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
- **AND** the report lists one X01 finding, a warning, with the first method's file, line and quote
- **AND** the run exits with code 0, as a warning does not fail the run

#### Scenario: X01 does not run with no commit message
- **GIVEN** a git repository holding the X01 sample code of Go with an uncommitted change to one method
- **AND** the example settings file
- **AND** a stub model server
- **WHEN** smartsa checks the uncommitted changes
- **THEN** the model server was not asked with the rule X01

## MODIFIED Requirements

### Requirement: Planted violations are reported in each language
With the example settings file, which turns on the fourteen built-in start rules, a run over code in any of the five languages SHALL report every planted violation of one of the ten code start rules with its rule id, file, line and quote, and SHALL report nothing for a near miss: a piece that looks like a violation of the rule but is not one.

#### Scenario: Each language's samples are reported
- **GIVEN** a git repository holding the sample code of one of the five languages, with one planted violation and one near miss for each of the ten code start rules
- **AND** the example settings file
- **AND** a stub model server that reports a violation only for each planted piece with its own rule
- **WHEN** smartsa checks every file
- **THEN** the report lists one finding per planted violation, with its rule id, file, line and quote
- **AND** the report lists no other finding
- **AND** the run exits with code 1

### Requirement: The start rules are built in
The fourteen start rules — the ten code rules N01, D01, L01, L05, C01, C06, U02, S01, S03, T02, the three config rules K06, K09, K14 and the change rule X01 — SHALL be built into the binary, one rule file each, so a project uses them with no rule path and gets their newer texts with each new smartsa version.

#### Scenario: A start rule runs with no rule path
- **GIVEN** a git repository holding the Go sample code of the start rules
- **AND** a settings file that turns on only the rule N01 and names no rule path
- **AND** a stub model server
- **WHEN** smartsa checks every file
- **THEN** the model server was asked only with the rule N01

#### Scenario: A config start rule runs with no rule path
- **GIVEN** a git repository holding the sample config files of the start rules
- **AND** a settings file that turns on only the rule K09 and names no rule path
- **AND** a stub model server
- **WHEN** smartsa checks every file
- **THEN** the model server was asked only with the rule K09
