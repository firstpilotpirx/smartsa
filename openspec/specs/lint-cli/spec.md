# lint-cli Specification

## Purpose
The smartsa command line: how the user picks what to check, which options it takes, and how it reports a failed run.

## Requirements

### Requirement: One check mode per run
The command line SHALL accept at most one check mode per run: the branch against a base, a range of two refs, uncommitted, staged or unstaged changes, the last commit, a ready diff from a file or from standard input, or every file. With no mode given, the run SHALL check the current branch against the base branch of the settings. The merged-settings view SHALL show the chosen mode.

#### Scenario: Two modes at once are refused
- **GIVEN** a project with a valid settings file
- **WHEN** the user starts a run with two check modes at once
- **THEN** the run fails with exit code 2
- **AND** the error output names the two modes that clash

#### Scenario: No mode checks the branch against the base
- **GIVEN** a project whose settings file sets the base branch to develop
- **WHEN** the user asks for the merged settings with no check mode
- **THEN** the output shows the mode as the current branch against develop

#### Scenario: A diff from standard input is a mode
- **GIVEN** a project with a valid settings file
- **WHEN** the user asks for the merged settings with a diff read from standard input
- **THEN** the output shows the mode as a diff from standard input

#### Scenario: A range needs two refs
- **GIVEN** a project with a valid settings file
- **WHEN** the user gives a range that is not two refs joined by two dots
- **THEN** the run fails with exit code 2
- **AND** the error output says how a range is written

### Requirement: Help and version
The command line SHALL print a help text that lists every option with one line on what it does, and SHALL print its name and version on request. Both SHALL exit with code 0 and need no settings file.

#### Scenario: Help lists the options
- **GIVEN** a folder with no settings file
- **WHEN** the user asks for help
- **THEN** the output lists every check mode and every option
- **AND** the run exits with code 0

#### Scenario: Version is printed
- **GIVEN** a folder with no settings file
- **WHEN** the user asks for the version
- **THEN** the output is the name smartsa and the version of the release
- **AND** the run exits with code 0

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
- **GIVEN** a project whose settings file holds the rules N01 and D01
- **WHEN** the user asks to run only the rule X99
- **THEN** the run fails with exit code 2
- **AND** the error output names the rule X99 and lists the known rule ids

### Requirement: Colour only on a terminal
The error output SHALL be coloured only when the error stream is a terminal and colour is not turned off; the colour setting `always` SHALL force colour and `never`, the no-colour option or a non-empty `NO_COLOR` variable SHALL turn it off.

#### Scenario: Piped error output has no colour
- **GIVEN** a project with a broken settings file
- **WHEN** the user starts a run with the error stream sent to a file
- **THEN** the error output holds no colour codes

#### Scenario: Colour can be forced
- **GIVEN** a project with a broken settings file
- **WHEN** the user starts a run with colour set to always and the error stream sent to a file
- **THEN** the error output holds colour codes
