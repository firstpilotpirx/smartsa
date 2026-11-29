@run_stats @e2e
Feature: Run stats
  A check run appends one JSON Lines record per fitting piece and rule to the stats file of the
  month. The model is a stub OpenAI-compatible server on a local port: no real model is called.

  Rule: A record per fitting piece and rule

    Scenario: A check run keeps a record per fitting pair
      Given a git repository whose last commit changes the Go methods GetUser and SaveUser
      And a method rule P01 for Go whose name regex matches names that start with Get
      And a method rule P02 for Python
      And a stub model server
      When smartsa checks the last commit
      Then the stats file holds two records, both of the rule P01, one for GetUser and one for SaveUser
      And it holds no record of the rule P02

  Rule: What a record holds

    Scenario: An asked pair records the answer
      Given a git repository whose last commit changes the Go method GetUser of lines 3 to 9
      And a method rule P01 for Go that fits it
      And a stub model server that reports a violation
      When smartsa checks the last commit
      Then the record of GetUser and P01 holds the file, the name GetUser, the scope method, the language go and the lines 3-9
      And it holds the result asked, the answer violation, not cached, and a call time

  Rule: The model's answer

    Scenario: A cached answer is recorded as cached
      Given a pair checked once and kept in the cache
      When smartsa runs again on the same change
      Then the second run's record of that pair holds the answer of the first, cached, and no call time

  Rule: Turning the stats off

    Scenario: The no-stats option writes nothing
      Given a git repository whose last commit changes a Go method that a turned-on rule fits
      And a stub model server
      When smartsa checks the last commit with the no-stats option
      Then no stats file is written
