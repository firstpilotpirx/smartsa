## MODIFIED Requirements

### Requirement: Failed run output
Every failed run SHALL exit with code 2 and write to the error stream one line `error: <what went wrong>` and one line `hint: <what to do>`; it SHALL write nothing to the standard output. An unknown option and a bad option value SHALL fail this way.

#### Scenario: An unknown option fails
- **GIVEN** a project with a valid settings file
- **WHEN** the user passes an option smartsa does not know
- **THEN** the run fails with exit code 2
- **AND** the error output has an error line naming the option and a hint line
- **AND** the standard output is empty

#### Scenario: A bad option value fails
- **GIVEN** a project with a valid settings file
- **WHEN** the user sets the failure level to a value that is not error, warning, hint or never
- **THEN** the run fails with exit code 2
- **AND** the error output has an error line naming the bad value and a hint line listing the allowed values

#### Scenario: An unknown rule id fails
- **GIVEN** a project with a valid settings file
- **WHEN** the user asks to run only the rule X99
- **THEN** the run fails with exit code 2
- **AND** the error output names the rule X99 and lists the available rule ids

#### Scenario: An unknown skipped rule fails
- **GIVEN** a project with a valid settings file
- **WHEN** the user turns off the prefix X for the run
- **THEN** the run fails with exit code 2
- **AND** the error output names X and lists the available rule ids

## ADDED Requirements

### Requirement: Rule paths for one run
The command line SHALL take rule paths for one run; given at least once, they SHALL replace the rule paths of the settings for that run, and the merged view SHALL show them from the command line.

#### Scenario: A rule path from the command line is used
- **GIVEN** a folder of rule files with the rule P01
- **AND** a settings file that names no rule path
- **WHEN** the user asks for the merged settings with that folder as a rule path and only the rule P01
- **THEN** the rule P01 is on, from its file in that folder
- **AND** the rule paths show that folder, from the command line

### Requirement: A run with no rule on
A check run or a dry run with no rule turned on SHALL ask no model, write its usual output with no pair or finding (the report with no findings, or the dry-run header and summary), write one note to the error stream that names the rules setting, and exit with code 0.

#### Scenario: No rule on is not an error
- **GIVEN** a git repository whose last commit changes a Go method
- **AND** a settings file that turns on no rule
- **WHEN** the user checks the last commit
- **THEN** the run exits with code 0
- **AND** the report says no findings
- **AND** the error output holds one note that names the rules setting
