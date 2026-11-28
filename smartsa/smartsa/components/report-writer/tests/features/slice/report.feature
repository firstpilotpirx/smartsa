@report @slice
Feature: Report
  How smartsa shows the result of a check: the text report, the progress
  while the model is asked, and the exit code CI reads.

  Rule: Exit code by failure level

    Scenario: A warning fails at level warning
      Given a finished check with one warning and the failure level warning
      When the exit code is decided
      Then the exit code is 1

    Scenario: A warning passes at level error
      Given a finished check with one warning and the failure level error
      When the exit code is decided
      Then the exit code is 0

    Scenario: A hint fails at level hint
      Given a finished check with one hint and the failure level hint
      When the exit code is decided
      Then the exit code is 1

    Scenario: Level never always passes
      Given a finished check with one error and the failure level never
      When the exit code is decided
      Then the exit code is 0
