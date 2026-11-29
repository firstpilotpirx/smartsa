@start_rules @e2e
Feature: Java base rules
  The Java base rules built into smartsa, turned on by the example settings file, on a Java sample
  project with three planted violations and three near misses per rule. The model is a stub
  OpenAI-compatible server on a local port: no real model is called.

  Rule: Each Java base rule reports its planted violations

    Scenario: The Java base samples are reported
      Given a git repository holding the Java base samples, with three planted violations and three near misses for each Java base rule that checks code or a config file
      And the example settings file
      And a stub model server that reports a violation only for each planted piece with its own rule
      When smartsa checks every file
      Then the report lists one finding per planted violation, with its rule id, file, line and quote
      And the report lists no other finding
      And the run exits with code 1

    Scenario: The Java base change samples are reported
      Given a git repository holding the Java base change samples
      And the example settings file
      And a last commit that, for each of the rules X01, X05 and X08, changes three methods in a way that breaks the rule and three methods in a way that keeps it
      And a stub model server that reports a violation only for each planted method with its own rule
      When smartsa checks the last commit
      Then the report lists one finding per planted violation, with its rule id, file, line and quote
      And the report lists no other finding

  Rule: Each Java base rule reaches its sample pieces

    Scenario: The Java base samples reach the model with their rules
      Given a git repository holding the Java base samples
      And the example settings file
      And a stub model server
      When smartsa checks every file
      Then the model server was asked about each planted piece and each near miss with its own rule

    Scenario: The Java base change samples reach the model with their rules
      Given a git repository holding the Java base change samples
      And the example settings file
      And a last commit that, for each of the rules X01, X05 and X08, changes three methods in a way that breaks the rule and three methods in a way that keeps it
      And a stub model server
      When smartsa checks the last commit
      Then the model server was asked about each planted method and each near miss of X01, X05 and X08 with its own rule

  Rule: Noisy base rules are warnings

    Scenario: A warning base rule does not fail the run
      Given a git repository holding the Java base samples
      And a settings file that turns on only the rule N04
      And a stub model server that reports a violation for each planted piece of N04
      When smartsa checks every file
      Then the report lists three N04 findings, each a warning
      And the run exits with code 0
