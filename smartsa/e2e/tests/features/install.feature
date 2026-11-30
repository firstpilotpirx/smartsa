@install @e2e
Feature: Install smartsa from a release

  Rule: Install the latest release

    Scenario: No version given installs the latest release
      Given a release server whose latest release holds version 0.18.0
      When the user runs the install script with no version
      Then the install folder holds an executable smartsa that prints version 0.18.0
      And the script prints that smartsa 0.18.0 is installed and where

  Rule: Install a given version

    Scenario: A given tag installs that release
      Given a release server with releases 0.17.0 and 0.18.0, the latest being 0.18.0
      When the user runs the install script asking for version v0.17.0
      Then the install folder holds an executable smartsa that prints version 0.17.0

    Scenario: A version from the environment installs that release
      Given a release server with releases 0.17.0 and 0.18.0, the latest being 0.18.0
      And the environment asks for version v0.17.0
      When the user runs the install script with no version option
      Then the install folder holds an executable smartsa that prints version 0.17.0

    Scenario: The version option wins over the environment
      Given a release server with releases 0.17.0 and 0.18.0, the latest being 0.18.0
      And the environment asks for version v0.18.0
      When the user runs the install script asking for version v0.17.0
      Then the install folder holds an executable smartsa that prints version 0.17.0

    Scenario: A version without the leading v names the same tag
      Given a release server with release 0.17.0
      When the user runs the install script asking for version 0.17.0 written without the leading v
      Then the install folder holds an executable smartsa that prints version 0.17.0

    Scenario: A missing release fails clearly
      Given a release server with no release 9.9.9
      When the user runs the install script asking for version 9.9.9
      Then the script exits with a non-zero code
      And the error names version 9.9.9 and says no binary was found for it
      And the install folder holds no smartsa

  Rule: Check the archive before installing

    Scenario: A damaged archive is not installed
      Given a release server whose latest archive does not match its checksum file
      And an install folder that already holds an older smartsa
      When the user runs the install script
      Then the script exits with a non-zero code
      And the error says the checksum does not match
      And the install folder still holds the older smartsa

    Scenario: A missing checksum file stops the install
      Given a release server whose latest release has the archive but no checksum file
      And an install folder that already holds an older smartsa
      When the user runs the install script
      Then the script exits with a non-zero code
      And the error says no checksum file was found
      And the install folder still holds the older smartsa

  Rule: Only supported platforms are installed

    Scenario: An unsupported platform fails clearly
      Given a machine that reports Linux on x86_64
      When the user runs the install script
      Then the script exits with a non-zero code
      And the error names the platform Linux x86_64 and says how to build smartsa from source
      And the release server got no request

  Rule: Install folder

    Scenario: The default folder is the local bin folder in the home directory
      Given a home directory with no local bin folder
      When the user runs the install script with no folder given
      Then the local bin folder in the home directory holds an executable smartsa

    Scenario: A given folder is used
      Given a release server whose latest release holds version 0.18.0
      When the user runs the install script naming another install folder
      Then that folder holds an executable smartsa

    Scenario: A folder from the environment is used
      Given the environment names another install folder
      When the user runs the install script with no folder option
      Then that folder holds an executable smartsa

    Scenario: The folder option wins over the environment
      Given the environment names one install folder
      When the user runs the install script naming a second install folder
      Then the second folder holds an executable smartsa
      And the first folder holds no smartsa

    Scenario: A folder outside PATH is warned about
      Given an install folder that is not on the user's PATH
      When the user runs the install script
      Then the script prints a warning that names the folder and how to add it to PATH
      And the script exits with code 0

    Scenario: A folder on PATH gets no warning
      Given an install folder that is on the user's PATH
      When the user runs the install script
      Then the script prints no PATH warning
