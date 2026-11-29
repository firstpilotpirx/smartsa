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

  Rule: Untracked files in the uncommitted mode

    Scenario: An excluded untracked file is not checked
      Given a git repository whose settings exclude the folder generated
      And an untracked Go file under generated and an untracked Go file outside it
      When the user asks for a dry run of the uncommitted changes
      Then the output lists only the function of the file outside generated

  Rule: Code before the change

    Scenario: A ready diff gives the code before it
      Given a folder and a unified diff file that changes one line of a TypeScript method in that folder
      When smartsa checks that diff file
      Then the changed file's code before the diff holds the removed line
