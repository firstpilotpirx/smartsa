@code_pieces @slice
Feature: Code pieces
  Which rules are picked for each piece of changed code: every filter of a
  rule must pass, the run may name or turn off rules, and a pattern that does
  not compile fails the dry run.

  Rule: A rule fits a piece only when every filter passes

    Scenario: A disabled rule is not paired
      Given a git repository whose last commit changes a Go method "Run"
      And a method rule "M01" for Go that is turned off
      And a method rule "M02" for Go
      When the user asks for a dry run of the last commit
      Then the output lists no pair with the rule "M01"
      And the output pairs the method "Run" with the rule "M02"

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

  Rule: Rules chosen for the run

    Scenario: Only the named rule runs
      Given a git repository whose last commit changes a Go method "Run" that the method rules "R01" and "R02" fit
      When the user asks for a dry run of the last commit with only the rule "R01"
      Then the output pairs the method "Run" with the rule "R01" only

    Scenario: A skipped rule does not run
      Given a git repository whose last commit changes a Go method "Run" that the method rules "R01" and "R02" fit
      When the user asks for a dry run of the last commit and turns the rule "R01" off
      Then the output pairs the method "Run" with the rule "R02" only

  Rule: A dry run that cannot read the code fails

    Scenario: A bad regex fails
      Given a git repository whose last commit changes a Go method "Run"
      And a settings file that holds a rule "N01" with a name regex that does not compile
      When the user asks for a dry run
      Then the dry run fails
      And the error names the rule "N01" and its name regex key
      And the error has a hint line
