# start-rules Specification

## Purpose
The fourteen start rules of the example settings file — the ten code rules (N01, D01, L01, L05, C01, C06, U02, S01, S03, T02), the three config rules (K06, K09, K14) and the change rule X01 — and what each one reports on Java, Go, Rust, Python and TypeScript code and on config files.

## Requirements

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

### Requirement: Each rule reaches its pieces
With the example settings file, each built-in code start rule's language set SHALL select, in each of the five languages, both the planted piece and the near miss of that rule, so the model is asked about each of them with that rule and the code language of that piece.

#### Scenario: Each language's samples reach the model with their rules
- **GIVEN** a git repository holding the sample code of one of the five languages, with one planted violation and one near miss for each of the ten code start rules
- **AND** the example settings file
- **AND** a stub model server
- **WHEN** smartsa checks every file
- **THEN** the model server was asked about each planted piece and each near miss with its rule and its language

### Requirement: The start rules are built in
The fifteen start rules — the ten code rules N01, D01, L01, L05, C01, C06, U02, S01, S03, T02, the two-file rule T17, the three config rules K06, K09, K14 and the change rule X01 — SHALL be built into the binary, one rule file each, so a project uses them with no rule path and gets their newer texts with each new smartsa version.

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

### Requirement: Planted config violations are reported
With the example settings file, a run over the sample config files SHALL report the planted violation of each config start rule — K06 in a Cargo manifest, K09 in a Dockerfile, K14 in a CI pipeline file — with its rule id, file, line and quote, and SHALL report nothing for the near miss of each rule: a config file of the same kind that looks like a violation but is not one.

#### Scenario: The config samples are reported
- **GIVEN** a git repository holding the sample config files, with one planted violation and one near miss for each of the three config start rules
- **AND** the example settings file
- **AND** a stub model server that reports a violation only for each planted file with its own rule
- **WHEN** smartsa checks every file
- **THEN** the report lists one finding per planted violation, with its rule id, file, line and quote
- **AND** the report lists no other finding
- **AND** the run exits with code 1

### Requirement: Each config rule reaches its files
With the example settings file, each config start rule SHALL select both its planted file and its near miss as a file piece, so the model is asked about each of them with that rule and the config language of that file; a config start rule SHALL not select a file of the five code languages.

#### Scenario: The config samples reach the model with their rules
- **GIVEN** a git repository holding the sample config files, with one planted violation and one near miss for each of the three config start rules
- **AND** the example settings file
- **AND** a stub model server
- **WHEN** smartsa checks every file
- **THEN** the model server was asked about each planted file and each near miss with its rule and its config language

#### Scenario: A config rule does not reach code
- **GIVEN** a git repository holding the Go sample code of the start rules
- **AND** the example settings file
- **AND** a stub model server
- **WHEN** smartsa checks every file
- **THEN** the model server was not asked with the rule K06, K09 or K14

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

### Requirement: The start two-file rule reports in each language
The built-in rule T17 SHALL pair each test method of the five languages with its tested method and ask whether the test checks what the tested method does. A planted test that calls its method but does not check its result SHALL be reported with the test's file, line and quote and with the tested method's path; a near miss, a test that checks the result, SHALL not be reported.

#### Scenario: A test that does not check its method is reported in each language
- **GIVEN** a git repository holding, for one of the five languages, a source file, a planted test that does not check its method's result and a near miss that checks it
- **AND** a settings file that turns on the rule T17
- **AND** a stub model server that reports a violation only for the planted test
- **WHEN** smartsa checks every file
- **THEN** the report lists one finding of T17 at the planted test, with its quote and the tested method's path
- **AND** the report lists no other finding
- **AND** the run exits with code 1

#### Scenario: Both tests reach the model with their pair
- **GIVEN** a git repository holding, for one of the five languages, a source file, a planted test and a near miss
- **AND** a settings file that turns on the rule T17
- **AND** a stub model server
- **WHEN** smartsa checks every file
- **THEN** the model server was asked about the planted test and the near miss, each with the code of its tested method
