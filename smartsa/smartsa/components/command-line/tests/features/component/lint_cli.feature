@lint_cli @component
Feature: The smartsa command line

  Rule: One check mode per run

    Scenario: Two modes at once are refused
      Given a project with a valid settings file
      When the user starts a run with two check modes at once
      Then the run fails with exit code 2
      And the error output names the two modes that clash

    Scenario: No mode checks the branch against the base
      Given a project whose settings file sets the base branch to develop
      When the user asks for the merged settings with no check mode
      Then the output shows the mode as the current branch against develop

    Scenario: A diff from standard input is a mode
      Given a project with a valid settings file
      When the user asks for the merged settings with a diff read from standard input
      Then the output shows the mode as a diff from standard input

    Scenario: A range needs two refs
      Given a project with a valid settings file
      When the user gives a range that is not two refs joined by two dots
      Then the run fails with exit code 2
      And the error output says how a range is written

  Rule: Help and version

    Scenario: Help lists the options
      Given a folder with no settings file
      When the user asks for help
      Then the output lists every check mode and every option
      And the run exits with code 0

  Rule: Failed run output

    Scenario: An unknown option fails
      Given a project with a valid settings file
      When the user passes an option smartsa does not know
      Then the run fails with exit code 2
      And the error output has an error line naming the option and a hint line
      And the standard output is empty

    Scenario: A bad option value fails
      Given a project with a valid settings file
      When the user sets the failure level to fatal
      Then the run fails with exit code 2
      And the error output has an error line naming the bad value and a hint line listing the allowed values

    Scenario: An unknown rule id fails
      Given a project with a valid settings file
      When the user asks to run only the rule X99
      Then the run fails with exit code 2
      And the error output names the rule X99 and lists the available rule ids

    Scenario: An unknown skipped rule fails
      Given a project with a valid settings file
      When the user turns off the prefix X for the run
      Then the run fails with exit code 2
      And the error output names X and lists the available rule ids

  Rule: A run with no rule on

    Scenario: No rule on is not an error
      Given a git repository whose last commit changes a Go method
      And a settings file that turns on no rule
      When the user checks the last commit
      Then the run exits with code 0
      And the report says no findings
      And the error output holds one note that names the rules setting
