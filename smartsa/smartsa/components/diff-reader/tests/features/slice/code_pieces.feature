@code_pieces @slice
Feature: Code pieces
  Which changed files the diff reader keeps for cutting: a file under an
  excluded folder and a deleted file give no pieces.

  Rule: Files that are not checked

    Scenario: An excluded file is dropped
      Given a git repository whose settings exclude the folder generated
      And a commit that changes a method in a file under generated and a method in another file
      When the user asks for a dry run of the last commit
      Then the output lists only the method in the other file

    Scenario: A deleted file is dropped
      Given a git repository whose last commit deletes a Java file
      And the same commit changes a method in another file
      When the user asks for a dry run of the last commit
      Then the output lists no piece of that file
      And the output lists the method in the other file
