@two_file_rules @e2e
Feature: Two-file rules
  A two-file rule gets a test method and the method it tests. The pair is found by file name
  conventions and called names, never by the model. The model is a stub OpenAI-compatible server
  on a local port: no real model is called.

  @code_pieces
  Rule: The pair file of a test

    Scenario: The pair file is found in each language
      Given a git repository with a test file and its source file for each of the five languages, named by the conventions of that language
      And a two-file rule for all five languages that fits each test method
      When the user asks for a dry run of every file
      Then each test method is listed with the method of the source file of its language as its pair

  @code_pieces
  Rule: The pair file is read from the working tree

    Scenario: A changed test with an unchanged source file
      Given a git repository whose last commit changes only a Go test file
      And a two-file rule for Go that fits its test
      When the user asks for a dry run of the last commit
      Then the test is listed with its tested method from the unchanged source file as its pair

  @report
  Rule: A test with no pair is noted in verbose mode

    Scenario: Verbose notes the missing pair
      Given a git repository with a Go test file and no Go file of the same name
      And a two-file rule for Go that fits its test
      And a stub model server
      When smartsa checks every file in verbose mode
      Then the error output notes the rule id, the test's file, line and name and that no pair file was found
      And the model server was not asked about the test
