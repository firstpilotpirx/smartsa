# Spec Delta

## ADDED Requirements

### Requirement: Each Java base rule reports its planted violations
Each of the 35 Java base rules (listed in the requirement "The start rules are built in") SHALL have Java sample code with three planted violations and three near misses: code that looks like a violation of that rule but is not one. With the example settings file, a run over those samples SHALL report each planted violation with its rule id, file, line and quote, and SHALL report nothing for a near miss.

#### Scenario: The Java base samples are reported
- **GIVEN** a git repository holding the Java base samples, with three planted violations and three near misses for each Java base rule that checks code or a config file
- **AND** the example settings file
- **AND** a stub model server that reports a violation only for each planted piece with its own rule
- **WHEN** smartsa checks every file
- **THEN** the report lists one finding per planted violation, with its rule id, file, line and quote
- **AND** the report lists no other finding
- **AND** the run exits with code 1

#### Scenario: The Java base change samples are reported
- **GIVEN** a git repository holding the Java base change samples
- **AND** a last commit that, for each of the rules X01, X05 and X08, changes three methods in a way that breaks the rule and three methods in a way that keeps it
- **AND** the example settings file
- **AND** a stub model server that reports a violation only for each planted method with its own rule
- **WHEN** smartsa checks the last commit
- **THEN** the report lists one finding per planted method, with its rule id, file, line and quote
- **AND** the report lists no other finding

### Requirement: Each Java base rule reaches its sample pieces
With the example settings file, the Java language set of each Java base rule SHALL select all three planted pieces and all three near misses of that rule, so the model is asked about each of the six with that rule.

#### Scenario: The Java base samples reach the model with their rules
- **GIVEN** a git repository holding the Java base samples
- **AND** the example settings file
- **AND** a stub model server
- **WHEN** smartsa checks every file
- **THEN** the model server was asked about each planted piece and each near miss with its own rule

#### Scenario: The Java base change samples reach the model with their rules
- **GIVEN** a git repository holding the Java base change samples and their last commit
- **AND** the example settings file
- **AND** a stub model server
- **WHEN** smartsa checks the last commit
- **THEN** the model server was asked about each planted method and each near miss of X01, X05 and X08 with its own rule

### Requirement: Noisy base rules are warnings
The Java base rules whose question is broad or whose code alone cannot settle it — N04, N13, C01, P03, X05, S03, DD01, DD03 and DD04 — SHALL be warnings, so their findings do not fail a run with the failure level `error`.

#### Scenario: A warning base rule does not fail the run
- **GIVEN** a git repository holding the Java base samples
- **AND** a settings file that turns on only the rule N04
- **AND** a stub model server that reports a violation for each planted piece of N04
- **WHEN** smartsa checks every file
- **THEN** the report lists three N04 findings, each a warning
- **AND** the run exits with code 0

## MODIFIED Requirements

### Requirement: Planted violations are reported in each language
With the example settings file, a run over code in any of the five languages SHALL report every planted violation of one of the eight five-language code start rules (N01, D01, L05, C01, C06, U02, S01, S03) with its rule id, file, line and quote, and SHALL report nothing for a near miss: a piece that looks like a violation of the rule but is not one.

#### Scenario: Each language's samples are reported
- **GIVEN** a git repository holding the sample code of one of the five languages, with one planted violation and one near miss for each of the eight five-language code start rules
- **AND** the example settings file
- **AND** a stub model server that reports a violation only for each planted piece with its own rule
- **WHEN** smartsa checks every file
- **THEN** the report lists one finding per planted violation, with its rule id, file, line and quote
- **AND** the report lists no other finding
- **AND** the run exits with code 1

### Requirement: Each rule reaches its pieces
With the example settings file, each of the eight five-language code start rules SHALL select, in each of the five languages, both the planted piece and the near miss of that rule, so the model is asked about each of them with that rule and the code language of that piece.

#### Scenario: Each language's samples reach the model with their rules
- **GIVEN** a git repository holding the sample code of one of the five languages, with one planted violation and one near miss for each of the eight five-language code start rules
- **AND** the example settings file
- **AND** a stub model server
- **WHEN** smartsa checks every file
- **THEN** the model server was asked about each planted piece and each near miss with its rule and its language

### Requirement: The start rules are built in
The 35 Java base rules — N01, N03, N04, N06, N12, N14, N13, N09, N19, D01, L05, L06, C06, C01, E03, U02, U03, S01, S03, S10, P08, P03, J12, J13, J16, T17, T01, X01, X05, X08, K14, K01, DD04, DD01, DD03 — SHALL be built into the binary, one rule file each, so a project uses them with no rule path and gets their newer texts with each new smartsa version. The rules N01, D01, L05, C01, C06, U02, S01, S03, T17 and X01 SHALL also keep their language sets for Go, Rust, Python and TypeScript. The rules L01, T02, K06 and K09 SHALL not be built in.

#### Scenario: A start rule runs with no rule path
- **GIVEN** a git repository holding the Go sample code of the start rules
- **AND** a settings file that turns on only the rule N01 and names no rule path
- **AND** a stub model server
- **WHEN** smartsa checks every file
- **THEN** the model server was asked only with the rule N01

#### Scenario: A config start rule runs with no rule path
- **GIVEN** a git repository holding the sample config files of the start rules
- **AND** a settings file that turns on only the rule K14 and names no rule path
- **AND** a stub model server
- **WHEN** smartsa checks every file
- **THEN** the model server was asked only with the rule K14

#### Scenario: A removed start rule is unknown
- **GIVEN** a project with a valid settings file
- **WHEN** the user asks to run only the rule K09
- **THEN** the run fails with exit code 2
- **AND** the error output names the rule K09 and lists the available rule ids

### Requirement: Planted config violations are reported
With the example settings file, a run over the sample config files SHALL report the planted violation of each config start rule — K14 in a CI pipeline file, K01 in a Spring `application.yml` — with its rule id, file, line and quote, and SHALL report nothing for the near miss of each rule: a config file of the same kind that looks like a violation but is not one.

#### Scenario: The config samples are reported
- **GIVEN** a git repository holding the sample config files, with planted violations and near misses for each of the two config start rules
- **AND** the example settings file
- **AND** a stub model server that reports a violation only for each planted file with its own rule
- **WHEN** smartsa checks every file
- **THEN** the report lists one finding per planted violation, with its rule id, file, line and quote
- **AND** the report lists no other finding
- **AND** the run exits with code 1

### Requirement: Each config rule reaches its files
With the example settings file, each config start rule SHALL select both its planted files and its near misses as file pieces, so the model is asked about each of them with that rule and the config language of that file; a config start rule SHALL not select a file of the five code languages.

#### Scenario: The config samples reach the model with their rules
- **GIVEN** a git repository holding the sample config files, with planted violations and near misses for each of the two config start rules
- **AND** the example settings file
- **AND** a stub model server
- **WHEN** smartsa checks every file
- **THEN** the model server was asked about each planted file and each near miss with its rule and its config language

#### Scenario: A config rule does not reach code
- **GIVEN** a git repository holding the Go sample code of the start rules
- **AND** the example settings file
- **AND** a stub model server
- **WHEN** smartsa checks every file
- **THEN** the model server was not asked with the rule K14 or K01
