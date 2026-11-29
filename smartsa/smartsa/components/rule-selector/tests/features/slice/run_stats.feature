@run_stats @slice
Feature: Run stats
  Which detector turned a rule away from a piece, as the stats record of a
  check run holds it. The file and the other fields are the command line's;
  see its slice scenarios and the E2E scenarios.

  Rule: The detector result

    Scenario: The skip regex turns a rule away
      Given a git repository whose last commit changes a Go method that holds sync.Once
      And a method rule "P01" for Go whose skip regex matches sync.Once
      When smartsa checks the last commit
      Then the record of that method and the rule "P01" holds the result skip_if_regex
