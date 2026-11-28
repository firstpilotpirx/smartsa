## MODIFIED Requirements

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
