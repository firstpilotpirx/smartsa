@code_pieces @slice
Feature: Code pieces
  Which turned-on rules are picked for each piece of changed code: every
  filter of a rule must pass, and a pattern that does not compile fails the
  dry run. Which rules are on is the settings' choice; see the E2E scenarios.

  Rule: A rule fits a piece only when every filter passes

    Scenario: A rule of another language set is not paired
      Given a git repository whose last commit changes a Go method "Run"
      And a method rule "M01" whose only language set is Python
      And a method rule "M02" for Go
      When the user asks for a dry run of the last commit
      Then the output lists no pair with the rule "M01"
      And the output pairs the method "Run" with the rule "M02"

    Scenario: A rule outside its paths is not paired
      Given a git repository whose last commit changes a Go method "Run" in the folder "cmd"
      And a method rule "M01" for Go whose paths hold only the folder "internal"
      And a method rule "M02" for Go
      When the user asks for a dry run of the last commit
      Then the output lists no pair with the rule "M01"
      And the output pairs the method "Run" with the rule "M02"

    Scenario: A piece outside the size limit is not paired
      Given a git repository whose last commit changes a Go method "Run" of 2 lines
      And a method rule "M01" for Go with a size limit of 3 to 120 lines
      And a method rule "M02" for Go
      When the user asks for a dry run of the last commit
      Then the output lists no pair with the rule "M01"
      And the output pairs the method "Run" with the rule "M02"

    Scenario: The name regex picks the method
      Given a git repository whose last commit changes the Go methods "GetUser" and "SaveUser"
      And a method rule "N01" for Go whose name regex matches names that start with "Get"
      When the user asks for a dry run of the last commit
      Then the output pairs the rule "N01" with "GetUser" only

    Scenario: The body regex picks the method
      Given a git repository whose last commit changes the TypeScript methods "load" and "save", where only "load" calls "fetch"
      And a method rule "B01" for TypeScript whose body regex matches "fetch"
      When the user asks for a dry run of the last commit
      Then the output pairs the rule "B01" with "load" only

    Scenario: A rule that needs a message is not paired without one
      Given a git repository with an uncommitted change to a Go method "Run"
      And a change rule "X01" for Go that needs a commit message
      And a change rule "X02" for Go
      When the user asks for a dry run of the uncommitted changes
      Then the output lists no pair with the rule "X01"
      And the output pairs the method "Run" with the rule "X02"

  Rule: Config languages

    Scenario: A rule of a code language does not reach a config file
      Given a git repository whose last commit changes a YAML file "ci.yaml"
      And a file rule "F01" whose only language set is Go
      And a file rule "F02" for YAML
      When the user asks for a dry run of the last commit
      Then the output lists no pair with the rule "F01"
      And the output pairs the file "ci.yaml" with the rule "F02"

  Rule: A long config file is not checked

    Scenario: A config file over the size limit is not paired
      Given a git repository whose last commit changes a YAML file "ci.yaml" of 30 lines
      And a file rule "F01" for YAML with a size limit of 1 to 20 lines
      And a file rule "F02" for YAML
      When the user asks for a dry run of the last commit
      Then the output lists no pair with the rule "F01"
      And the output pairs the file "ci.yaml" with the rule "F02"

  Rule: A dry run that cannot read the code fails

    Scenario: A bad regex fails
      Given a git repository whose last commit changes a Go method "Run"
      And a settings file that holds a rule "N01" with a name regex that does not compile
      When the user asks for a dry run
      Then the dry run fails
      And the error names the rule "N01" and its name regex key
      And the error has a hint line
