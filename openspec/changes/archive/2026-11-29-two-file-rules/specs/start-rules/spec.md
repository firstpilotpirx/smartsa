## MODIFIED Requirements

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

## ADDED Requirements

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
