## MODIFIED Requirements

### Requirement: Rule file format
A rule file SHALL hold one rule: its id and every rule field (name, severity, scope, lines, votes, quote required, callee signatures, needs message, pair, prompt, language sets), an unused one null. The pair SHALL be null or `tested_code`, which needs the method scope. Each language set SHALL hold pair paths: null, or patterns only in a two-file rule; repeated lines: true or false; and node kinds: null, or a list of the kinds branch, loop, throw, catch and call_with_two_names. A missing or unknown field, a bad value or a language in two sets SHALL fail the run with an error naming the rule file and the field.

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

#### Scenario: A rule file with no repeated-lines field fails
- **GIVEN** a rule file of the rule P01 written for an earlier version, whose language set has no repeated-lines field
- **AND** a settings file that names it as a rule path
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the repeated-lines field as missing and the rule file

#### Scenario: An unknown node kind fails
- **GIVEN** a rule file of the rule P01 whose language set lists the node kind lambda
- **AND** a settings file that names it as a rule path
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names lambda and the rule file and lists branch, loop, throw, catch and call_with_two_names

### Requirement: Turning rules on
No rule SHALL be on unless the rules setting, or the rule set the run chooses, turns it on. The rule sets setting SHALL map a set name to a list of entries; the rule set setting, null by default and also given by the rule set option, SHALL name the set whose entries turn rules on in place of the rules setting. A rule set name that the rule sets setting does not hold SHALL fail the run with exit code 2 and an error that names it and lists the set names. Each entry of the rules setting or of a rule set SHALL be a full id, which turns on that rule, or a prefix, which turns on every available rule whose id starts with it. An entry that matches no available rule SHALL fail the run with exit code 2 and an error that names the entry and lists the available ids.

#### Scenario: A built-in rule is turned on by its id
- **GIVEN** a settings file that turns on the rule N01 and names no rule path
- **WHEN** the user asks for the merged settings
- **THEN** the rule N01 is on, from its built-in rule file
- **AND** no other rule is on

#### Scenario: A prefix turns on a group
- **GIVEN** a folder of rule files with the rules P01 and P02
- **AND** a settings file that names that folder as a rule path and turns on the prefix P
- **WHEN** the user asks for the merged settings
- **THEN** the rules P01 and P02 are on
- **AND** no built-in rule is on

#### Scenario: An unknown entry fails
- **GIVEN** a settings file that turns on the rule X99
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names X99 and lists the available ids

#### Scenario: A chosen rule set turns on its rules
- **GIVEN** a settings file that turns on the rule N01 and holds a rule set nightly with the rules N01 and D01
- **WHEN** the user asks for the merged settings with the rule set nightly
- **THEN** the rules N01 and D01 are on
- **AND** the rule set is nightly, from the command line

#### Scenario: An unknown rule set fails
- **GIVEN** a settings file that holds a rule set nightly
- **WHEN** the user starts a run with the rule set weekly
- **THEN** the run fails with exit code 2
- **AND** the error output names weekly and lists nightly
