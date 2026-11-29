## MODIFIED Requirements

### Requirement: Rule file format
A rule file SHALL hold one rule: its id and every rule field (name, severity, scope, lines, votes, quote required, callee signatures, pair, prompt, language sets), an unused one set to null. The pair field SHALL be null for a one-piece rule or `tested_code` for a two-file rule; a two-file rule SHALL have the method scope. Every language set SHALL hold a pair paths field, null or a list of pair path patterns, and SHALL hold a list only in a two-file rule. A missing or unknown field, a bad value or a language in two language sets of the rule SHALL fail the run with an error that names the rule file and the field.

#### Scenario: A missing rule field fails
- **GIVEN** a rule file of the rule P01 with no severity
- **AND** a settings file that names it as a rule path
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the severity as missing and the rule file

#### Scenario: A bad rule value fails
- **GIVEN** a rule file of the rule P01 with the severity fatal
- **AND** a settings file that names it as a rule path
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the bad value and lists error, warning and hint

#### Scenario: A language in two sets fails
- **GIVEN** a rule file of the rule P01 that lists java in two language sets
- **AND** a settings file that names it as a rule path
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the rule P01 and java

#### Scenario: A two-file rule of another scope fails
- **GIVEN** a rule file of the rule P01 that pairs tested code and has the file scope
- **AND** a settings file that names it as a rule path
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the rule file, the pair field and the method scope

#### Scenario: Pair paths in a one-piece rule fail
- **GIVEN** a rule file of the rule P01 with no pair and a language set with pair paths
- **AND** a settings file that names it as a rule path
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the rule file and the pair paths field

## ADDED Requirements

### Requirement: Built-in pair prompt template
The pair prompt template SHALL be built into the binary. A top-level pair prompt template in the settings file SHALL replace it, and the merged view SHALL show which of the two is used.

#### Scenario: The built-in pair prompt template is used
- **GIVEN** a settings file with no pair prompt template
- **WHEN** the user asks for the merged settings
- **THEN** the output shows the pair prompt template from the default

#### Scenario: The settings file replaces the pair prompt template
- **GIVEN** a settings file with its own pair prompt template
- **WHEN** the user asks for the merged settings
- **THEN** the output shows that pair prompt template from the settings file
