## MODIFIED Requirements

### Requirement: Rule file format
A rule file SHALL hold one rule: its id and every rule field (name, severity, scope, lines, votes, quote required, report unchanged lines, callee signatures, needs message, pair, prompt, language sets), an unused one null. The scope SHALL be `method`, `change`, `class`, `class_change`, `file`, `package` or `diff`; report unchanged lines SHALL be true or false. The pair SHALL be null or `tested_code`, which needs the method scope. Each language set SHALL hold pair paths: null, or patterns only in a two-file rule. A missing or unknown field, a bad value or a language in two sets SHALL fail the run with an error naming the rule file and the field.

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

#### Scenario: A rule file with no needs-message field fails
- **GIVEN** a rule file of the rule P01 written for an earlier version, with no needs-message field
- **AND** a settings file that names it as a rule path
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the needs-message field as missing and the rule file

#### Scenario: A rule file with no report-unchanged-lines field fails
- **GIVEN** a rule file of the rule P01 written for an earlier version, with no report-unchanged-lines field
- **AND** a settings file that names it as a rule path
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the report-unchanged-lines field as missing and the rule file

#### Scenario: The new scopes are accepted
- **GIVEN** a rule file of the rule P01 with the package scope and a rule file of the rule P02 with the class change scope
- **AND** a settings file that names both as rule paths and turns them on
- **WHEN** the user prints the merged settings
- **THEN** the run exits with code 0
