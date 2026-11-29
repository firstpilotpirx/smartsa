@start_rules @e2e
Feature: Start rules
  The thirteen start rules built into smartsa, turned on by the example settings file, and what each one
  reports: the ten code start rules on Java, Go, Rust, Python and TypeScript code, and the three config
  start rules on a Cargo manifest, a Dockerfile and a CI pipeline file. The model is a stub
  OpenAI-compatible server on a local port: no real model is called.

  Rule: Planted violations are reported in each language

    Scenario Outline: Each language's samples are reported
      Given a git repository holding the sample code of <language>, with one planted violation and one near miss for each of the ten code start rules
      And the example settings file
      And a stub model server that reports a violation only for each planted piece with its own rule
      When smartsa checks every file
      Then the report lists one finding per planted violation, with its rule id, file, line and quote
      And the report lists no other finding
      And the run exits with code 1

      Examples:
        | language   |
        | java       |
        | go         |
        | rust       |
        | python     |
        | typescript |

  Rule: Each rule reaches its pieces

    Scenario Outline: Each language's samples reach the model with their rules
      Given a git repository holding the sample code of <language>, with one planted violation and one near miss for each of the ten code start rules
      And the example settings file
      And a stub model server
      When smartsa checks every file
      Then the model server was asked about each planted piece and each near miss with its rule and its language

      Examples:
        | language   |
        | java       |
        | go         |
        | rust       |
        | python     |
        | typescript |

  Rule: The start rules are built in

    Scenario: A start rule runs with no rule path
      Given a git repository holding the sample code of go, with one planted violation and one near miss for each of the ten code start rules
      And a settings file that turns on only the rule N01 and names no rule path
      And a stub model server
      When smartsa checks every file
      Then the model server was asked only with the rule N01

    Scenario: A config start rule runs with no rule path
      Given a git repository holding the sample config files, with one planted violation and one near miss for each of the three config start rules
      And a settings file that turns on only the rule K09 and names no rule path
      And a stub model server
      When smartsa checks every file
      Then the model server was asked only with the rule K09

  Rule: Planted config violations are reported

    Scenario: The config samples are reported
      Given a git repository holding the sample config files, with one planted violation and one near miss for each of the three config start rules
      And the example settings file
      And a stub model server that reports a violation only for each planted file with its own rule
      When smartsa checks every file
      Then the report lists one finding per planted violation, with its rule id, file, line and quote
      And the report lists no other finding
      And the run exits with code 1

  Rule: Each config rule reaches its files

    Scenario: The config samples reach the model with their rules
      Given a git repository holding the sample config files, with one planted violation and one near miss for each of the three config start rules
      And the example settings file
      And a stub model server
      When smartsa checks every file
      Then the model server was asked about each planted file and each near miss with its rule and its config language

    Scenario: A config rule does not reach code
      Given a git repository holding the sample code of go, with one planted violation and one near miss for each of the ten code start rules
      And the example settings file
      And a stub model server
      When smartsa checks every file
      Then the model server was not asked with the rule K06, K09 or K14
