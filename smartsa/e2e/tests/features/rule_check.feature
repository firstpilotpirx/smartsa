@rule_check @e2e
Feature: Rule check
  How smartsa asks the model one question per piece and rule, keeps only the
  answers that hold up, and answers again from its result cache. The model
  is a stub OpenAI-compatible server on a local port: no real model is called.

  Rule: Asking the model

    Scenario: The API key is sent from the environment
      Given a git repository with a branch that adds a method breaking a rule and a method that does not
      And a stub model server that reports a violation only for the breaking method
      And the API key variable holds the test key "sk-test-0000"
      When smartsa runs with no mode option
      Then the model server received the test key "sk-test-0000" as the bearer token
      And neither the report nor the error stream shows "sk-test-0000"

  Rule: Failed calls

    Scenario: No server stops the run
      Given a git repository with a branch that adds a method breaking a rule and a method that does not
      And settings naming a server address where nothing listens
      When smartsa runs with no mode option
      Then the run exits with code 2
      And the error stream names the server address and gives a hint

    Scenario: An unknown model stops the run
      Given a git repository with a branch that adds a method breaking a rule and a method that does not
      And a stub model server that does not list the configured model "qwen-typo"
      When smartsa runs with no mode option
      Then the run exits with code 2
      And the error stream names the model "qwen-typo" and gives a hint

  Rule: Quote and changed-line check

    Scenario: A rule that reports unchanged lines keeps the name line
      Given a git repository with a branch that changes the body of a Java method and not its name line
      And settings that report only changed lines and a method rule that reports unchanged lines
      And a stub model server that reports a violation quoting the name line of that method
      When smartsa runs with no mode option
      Then the report lists the finding at the name line of the method

  Rule: Result cache

    Scenario: A second run answers from the cache
      Given a git repository with a branch that adds a method breaking a rule and a method that does not
      And a stub model server that reports a violation only for the breaking method
      And smartsa ran once on that change
      When smartsa runs again on the same change
      Then the model server received no new request
      And the report shows the same findings and 2 cache hits

  Rule: Cache upkeep

    Scenario: A broken cache is skipped
      Given a git repository with a branch that adds a method breaking a rule and a method that does not
      And a stub model server that reports a violation only for the breaking method
      And a cache file that holds no valid cache
      When smartsa runs with no mode option
      Then the error stream holds a warning about the cache
      And the model server was asked about both pairs
      And the report lists one finding for the breaking method with its rule, quote and reason

  Rule: The full run

    Scenario: Planted findings are reported
      Given a git repository with a branch that adds a method breaking a rule and a method that does not
      And a stub model server that reports a violation only for the breaking method
      When smartsa runs with no mode option
      Then the report lists one finding for the breaking method with its rule, quote and reason
      And the run exits with code 1

    Scenario: Nothing to check
      Given a git repository with no change against the base
      And a stub model server that reports a violation only for the breaking method
      When smartsa runs with no mode option
      Then the model server received no request
      And the report says no findings in 0 pieces
      And the run exits with code 0
