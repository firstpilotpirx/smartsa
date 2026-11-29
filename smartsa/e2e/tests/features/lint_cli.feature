@lint_cli @e2e
Feature: The smartsa command line

  Rule: One check mode per run

    Scenario: Two modes at once are refused
      Given a project with a valid settings file
      When the user starts a run with two check modes at once
      Then the run fails with exit code 2
      And the error output names the two modes that clash

    Scenario: A diff from standard input is a mode
      Given a project with a valid settings file
      When the user asks for the merged settings with a diff read from standard input
      Then the output shows the mode as a diff from standard input

  Rule: Help and version

    Scenario: Help lists the options
      Given a folder with no settings file
      When the user asks for help
      Then the output lists every check mode and every option
      And the run exits with code 0

    Scenario: Version is printed
      Given a folder with no settings file
      When the user asks for the version
      Then the output is the name smartsa and the version of the release
      And the run exits with code 0

  Rule: Failed run output

    Scenario: An unknown option fails
      Given a project with a valid settings file
      When the user passes an option smartsa does not know
      Then the run fails with exit code 2
      And the error output has an error line naming the option and a hint line
      And the standard output is empty

  Rule: Rule paths for one run

    Scenario: A rule path from the command line is used
      Given a folder of rule files with the rule P01
      And a settings file that names no rule path
      When the user asks for the merged settings with that folder as a rule path and only the rule P01
      Then the rule P01 is on, from its file in that folder
      And the rule paths show that folder, from the command line

  Rule: A run with no rule on

    Scenario: No rule on is not an error
      Given a git repository whose last commit changes a Go method
      And a settings file that turns on no rule
      When the user checks the last commit
      Then the run exits with code 0
      And the report says no findings
      And the error output holds one note that names the rules setting

  Rule: Colour only on a terminal

    Scenario: Piped error output has no colour
      Given a project with a broken settings file
      When the user starts a run with the error stream sent to a file
      Then the error output holds no colour codes

    Scenario: Colour can be forced
      Given a project with a broken settings file
      When the user starts a run with colour set to always and the error stream sent to a file
      Then the error output holds colour codes
