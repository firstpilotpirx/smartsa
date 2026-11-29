# start-rules Specification

## Purpose
The fourteen start rules of the example settings file — the ten code rules (N01, D01, L01, L05, C01, C06, U02, S01, S03, T02), the three config rules (K06, K09, K14) and the change rule X01 — and what each one reports on Java, Go, Rust, Python and TypeScript code and on config files.

## Requirements

### Requirement: Planted violations are reported in each language
With the example settings file, which turns on the thirteen built-in start rules, a run over code in any of the five languages SHALL report every planted violation of one of the ten code start rules with its rule id, file, line and quote, and SHALL report nothing for a near miss: a piece that looks like a violation of the rule but is not one.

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
The thirteen start rules — the ten code rules N01, D01, L01, L05, C01, C06, U02, S01, S03, T02 and the three config rules K06, K09, K14 — SHALL be built into the binary, one rule file each, so a project uses them with no rule path and gets their newer texts with each new smartsa version.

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
