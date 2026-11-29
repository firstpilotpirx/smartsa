@start_rules @e2e
Feature: Start rules
  The start rules built into smartsa, turned on by the example settings file, and what each one
  reports: the eight five-language code start rules on Java, Go, Rust, Python and TypeScript code, the
  two-file rule T17 on a test and its tested method in each of those languages, the two config start
  rules on a CI pipeline file and a Spring application.yml, and the change rule X01 on a commit and its
  message. The model is a stub OpenAI-compatible server on a local port: no real model is called.

  Rule: Planted violations are reported in each language

    Scenario Outline: Each language's samples are reported
      Given a git repository holding the sample code of <language>, with one planted violation and one near miss for each of the eight five-language code start rules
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
      Given a git repository holding the sample code of <language>, with one planted violation and one near miss for each of the eight five-language code start rules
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
      Given a git repository holding the sample code of go, with one planted violation and one near miss for each of the eight five-language code start rules
      And a settings file that turns on only the rule N01 and names no rule path
      And a stub model server
      When smartsa checks every file
      Then the model server was asked only with the rule N01

    Scenario: A config start rule runs with no rule path
      Given a git repository holding the sample config files, with planted violations and near misses for each of the two config start rules
      And a settings file that turns on only the rule K14 and names no rule path
      And a stub model server
      When smartsa checks every file
      Then the model server was asked only with the rule K14

    Scenario: A removed start rule is unknown
      Given a project with a valid settings file
      When the user asks to run only the rule K09
      Then the run fails with exit code 2
      And the error output names the rule K09 and lists the available rule ids

  Rule: The start two-file rule reports in each language

    Scenario Outline: A test that does not check its method is reported in each language
      Given a git repository holding, for <language>, a source file, a planted test that does not check its method's result and a near miss that checks it
      And a settings file that turns on the rule T17
      And a stub model server that reports a violation only for the planted test
      When smartsa checks every file
      Then the report lists one finding of T17 at the planted test, with its quote and the tested method's path
      And the report lists no other finding
      And the run exits with code 1

      Examples:
        | language   |
        | java       |
        | go         |
        | rust       |
        | python     |
        | typescript |

    Scenario Outline: Both tests reach the model with their pair
      Given a git repository holding, for <language>, a source file, a planted test that does not check its method's result and a near miss that checks it
      And a settings file that turns on the rule T17
      And a stub model server
      When smartsa checks every file
      Then the model server was asked about the planted test and the near miss, each with the code of its tested method

      Examples:
        | language   |
        | java       |
        | go         |
        | rust       |
        | python     |
        | typescript |

  Rule: Planted config violations are reported

    Scenario: The config samples are reported
      Given a git repository holding the sample config files, with planted violations and near misses for each of the two config start rules
      And the example settings file
      And a stub model server that reports a violation only for each planted file with its own rule
      When smartsa checks every file
      Then the report lists one finding per planted violation, with its rule id, file, line and quote
      And the report lists no other finding
      And the run exits with code 1

  Rule: Each config rule reaches its files

    Scenario: The config samples reach the model with their rules
      Given a git repository holding the sample config files, with planted violations and near misses for each of the two config start rules
      And the example settings file
      And a stub model server
      When smartsa checks every file
      Then the model server was asked about each planted file and each near miss with its rule and its config language

    Scenario: A config rule does not reach code
      Given a git repository holding the sample code of go, with one planted violation and one near miss for each of the eight five-language code start rules
      And the example settings file
      And a stub model server
      When smartsa checks every file
      Then the model server was not asked with the rule K14 or K01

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
