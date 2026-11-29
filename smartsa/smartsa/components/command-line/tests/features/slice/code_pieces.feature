@code_pieces @slice
Feature: Code pieces on the command line

  Rule: Package pieces

    Scenario: An excluded file is left out of the package piece
      Given a git repository whose settings exclude the files named Generated.java
      And a folder of the Java files Invoice.java and Generated.java, and a commit that changes Invoice.java
      When the user asks for a dry run of the last commit with a package rule for Java
      Then the package piece lists Invoice.java and not Generated.java

  Rule: Class change pieces

    Scenario: A changed class is a class change piece
      Given a git repository whose last commit changes one line inside a method of a Java class
      When the user asks for a dry run of the last commit with a class change rule and a change rule for Java
      Then the output lists a class change piece of the class with the class change rule
      And the output lists a change piece of the method only with the change rule

  Rule: The short form of a large class

    Scenario: A large class is checked in its short form
      Given a git repository whose last commit changes a method of a Java class of 300 lines with 12 members
      And a class rule for Java with a size limit of 1 to 200 lines
      When the user asks for a dry run of the last commit
      Then the output pairs the class with the rule, marked as a short form

  Rule: Dry run output

    Scenario: The pairs and the call count are listed
      Given a git repository whose last commit changes one Go method
      And two method rules for Go that fit it, the second with 3 votes
      When the user asks for a dry run of the last commit
      Then the output lists the file path, then one line per rule with the method's line range and name
      And the summary line reads 2 pairs, 4 model calls, 5 pieces and 1 file
      And the run exits with code 0

    Scenario: Nothing changed
      Given a git repository with no uncommitted changes
      When the user asks for a dry run of the uncommitted changes
      Then the summary line reads 0 pairs, 0 model calls, 0 pieces and 0 files
      And the run exits with code 0

  Rule: A test with no pair is not checked

    Scenario: A test whose source file is missing
      Given a git repository with a Go test file and no Go file of the same name
      And a two-file rule for Go that fits its test
      When the user asks for a dry run of every file
      Then the output lists the test with the rule and a mark that no pair was found
      And the summary line counts no pair and no model call for it

  Rule: The pair file of a test

    Scenario: A project's own layout
      Given a git repository with a Go test file in a folder named spec and its source file of the same stem in a sibling folder named impl
      And a two-file rule for Go whose pair paths name the sibling impl folder
      When the user asks for a dry run of every file
      Then the test is listed with the tested method of the impl folder as its pair

  Rule: Dry run colour

    Scenario: Piped dry run output has no colour
      Given a git repository whose last commit changes one Go method
      And two method rules for Go that fit it, the second with 3 votes
      When the user asks for a dry run of the last commit with the output sent to a file
      Then the output holds no colour codes

    Scenario: Dry run colour can be forced
      Given a git repository whose last commit changes one Go method
      And two method rules for Go that fit it, the second with 3 votes
      When the user asks for a dry run of the last commit with colour set to always and the output sent to a file
      Then the output holds colour codes
