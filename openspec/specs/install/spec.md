# install Specification

## Purpose
How smartsa is released as a binary and installed from a GitHub release with one script: the latest or a given version, checked by its checksum, into a folder the user picks.

## Requirements

### Requirement: Each release carries the binary
Every smartsa release on GitHub SHALL carry a compressed archive of the smartsa binary for macOS on Apple Silicon and a file with the archive's SHA-256 checksum. The archive's name SHALL hold no version, so the same name points to the latest release and to any given release. The release SHALL be built on the developer's machine, with no CI.

#### Scenario: A release has the binary and its checksum
- **GIVEN** a version that is bumped and merged
- **WHEN** the developer releases it
- **THEN** the GitHub release of that version has the binary archive for macOS on Apple Silicon
- **AND** it has the checksum file of that archive

### Requirement: Install the latest release
The install script SHALL download the binary archive of the latest release, check it, unpack the binary and put it in the install folder as an executable named smartsa. It SHALL then print the version of the installed binary.

#### Scenario: No version given installs the latest release
- **GIVEN** a release server whose latest release holds version 0.18.0
- **WHEN** the user runs the install script with no version
- **THEN** the install folder holds an executable smartsa that prints version 0.18.0
- **AND** the script prints that smartsa 0.18.0 is installed and where

### Requirement: Install a given version
The install script SHALL install the release whose tag the user names, by an option or by an environment variable. A version given with or without the leading `v` SHALL name the same tag. The option SHALL win over the environment variable.

#### Scenario: A given tag installs that release
- **GIVEN** a release server with releases 0.17.0 and 0.18.0, the latest being 0.18.0
- **WHEN** the user runs the install script asking for version 0.17.0
- **THEN** the install folder holds an executable smartsa that prints version 0.17.0

#### Scenario: A version from the environment installs that release
- **GIVEN** a release server with releases 0.17.0 and 0.18.0
- **AND** the environment asks for version 0.17.0
- **WHEN** the user runs the install script with no version option
- **THEN** the install folder holds an executable smartsa that prints version 0.17.0

#### Scenario: The version option wins over the environment
- **GIVEN** a release server with releases 0.17.0 and 0.18.0
- **AND** the environment asks for version 0.18.0
- **WHEN** the user runs the install script asking for version 0.17.0
- **THEN** the install folder holds an executable smartsa that prints version 0.17.0

#### Scenario: A version without the leading v names the same tag
- **GIVEN** a release server with release 0.17.0
- **WHEN** the user runs the install script asking for version 0.17.0 written without the leading v
- **THEN** the install folder holds an executable smartsa that prints version 0.17.0

#### Scenario: A missing release fails clearly
- **GIVEN** a release server with no release 9.9.9
- **WHEN** the user runs the install script asking for version 9.9.9
- **THEN** the script exits with a non-zero code
- **AND** the error names version 9.9.9 and says no binary was found for it
- **AND** the install folder holds no smartsa

### Requirement: Check the archive before installing
The install script SHALL compare the archive's SHA-256 checksum with the release's checksum file before it unpacks anything. On a mismatch, or when the checksum file is missing, it SHALL stop with a non-zero code and leave the install folder as it was.

#### Scenario: A damaged archive is not installed
- **GIVEN** a release server whose latest archive does not match its checksum file
- **AND** an install folder that already holds an older smartsa
- **WHEN** the user runs the install script
- **THEN** the script exits with a non-zero code
- **AND** the error says the checksum does not match
- **AND** the install folder still holds the older smartsa

#### Scenario: A missing checksum file stops the install
- **GIVEN** a release server whose latest release has the archive but no checksum file
- **AND** an install folder that already holds an older smartsa
- **WHEN** the user runs the install script
- **THEN** the script exits with a non-zero code
- **AND** the error says no checksum file was found
- **AND** the install folder still holds the older smartsa

### Requirement: Only supported platforms are installed
The install script SHALL find the operating system and the CPU of the machine. When the releases hold no binary for them, it SHALL stop with a non-zero code before any download, name the platform it found and say how to build smartsa from source.

#### Scenario: An unsupported platform fails clearly
- **GIVEN** a machine that reports Linux on x86_64
- **WHEN** the user runs the install script
- **THEN** the script exits with a non-zero code
- **AND** the error names the platform Linux x86_64 and says how to build smartsa from source
- **AND** the release server got no request

### Requirement: Install folder
The install script SHALL install into the user's local bin folder in the home directory by default, creating it when missing, and SHALL take another folder from an option or an environment variable, the option winning. When the install folder is not on the user's PATH, it SHALL print a warning that names the folder and how to add it to PATH.

#### Scenario: The default folder is the local bin folder in the home directory
- **GIVEN** a home directory with no local bin folder
- **WHEN** the user runs the install script with no folder given
- **THEN** the local bin folder in the home directory holds an executable smartsa

#### Scenario: A given folder is used
- **WHEN** the user runs the install script naming another install folder
- **THEN** that folder holds an executable smartsa

#### Scenario: A folder from the environment is used
- **GIVEN** the environment names another install folder
- **WHEN** the user runs the install script with no folder option
- **THEN** that folder holds an executable smartsa

#### Scenario: The folder option wins over the environment
- **GIVEN** the environment names one install folder
- **WHEN** the user runs the install script naming a second install folder
- **THEN** the second folder holds an executable smartsa
- **AND** the first folder holds no smartsa

#### Scenario: A folder outside PATH is warned about
- **GIVEN** an install folder that is not on the user's PATH
- **WHEN** the user runs the install script
- **THEN** the script prints a warning that names the folder and how to add it to PATH
- **AND** the script exits with code 0

#### Scenario: A folder on PATH gets no warning
- **GIVEN** an install folder that is on the user's PATH
- **WHEN** the user runs the install script
- **THEN** the script prints no PATH warning
