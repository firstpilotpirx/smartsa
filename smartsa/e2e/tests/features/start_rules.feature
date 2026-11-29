@start_rules @e2e
Feature: Start rules
  The fourteen start rules built into smartsa, turned on by the example settings file, and what each one
  reports: the ten code start rules on Java, Go, Rust, Python and TypeScript code, the three config
  start rules on a Cargo manifest, a Dockerfile and a CI pipeline file, and the change rule X01 on a
  commit and its message. The model is a stub OpenAI-compatible server on a local port: no real model
  is called.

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

  Rule: The start rule X01 reports a message that contradicts the change

    Scenario Outline: A contradicting message is reported in each language
      Given a git repository holding the X01 sample code of <language>
      And the example settings file
      And a last commit that changes the behavior of one method and one more method, with a message that names only the second change
      And a stub model server that reports a violation only for the first method with the rule X01
      When smartsa checks the last commit
      Then the model server was asked about both methods with the rule X01 and the commit message
      And the report lists one X01 finding, a warning, with the first method's file, line and quote
      And the run exits with code 0

      Examples:
        | language   |
        | java       |
        | go         |
        | rust       |
        | python     |
        | typescript |

    Scenario: X01 does not run with no commit message
      Given a git repository holding the X01 sample code of go
      And the example settings file
      And an uncommitted change to one method of the X01 sample code
      And a stub model server
      When smartsa checks the uncommitted changes
      Then the model server was not asked with the rule X01
