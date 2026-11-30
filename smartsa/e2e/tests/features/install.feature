@install @e2e
Feature: Install smartsa from a release

  Rule: Install the latest release

    Scenario: No version given installs the latest release
      Given a release server whose latest release holds version 0.18.0
      When the user runs the install script with no version
      Then the install folder holds an executable smartsa that prints version 0.18.0
      And the script prints that smartsa 0.18.0 is installed and where
