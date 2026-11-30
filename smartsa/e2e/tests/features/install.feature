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

  Rule: Only supported platforms are installed

    Scenario: An unsupported platform fails clearly
      Given a machine that reports Linux on x86_64
      When the user runs the install script
      Then the script exits with a non-zero code
      And the error names the platform Linux x86_64 and says how to build smartsa from source
      And the release server got no request
