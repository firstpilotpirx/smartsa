@report @slice
Feature: Report on the command line

  Rule: A test with no pair is noted in verbose mode

    Scenario: No note out of verbose mode
      Given a git repository with a Go test file and no Go file of the same name
      And a two-file rule for Go that fits its test
      And a stub model server
      When smartsa checks every file
      Then the error output holds no note about the test
