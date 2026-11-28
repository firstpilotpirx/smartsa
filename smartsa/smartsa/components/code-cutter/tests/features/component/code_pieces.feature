@code_pieces @component
Feature: Code pieces
  How changed code is cut into pieces: the file's language, the four scopes,
  the doc comments and annotations above a method, and the every-file mode.

  Rule: Files that are not checked

    Scenario: A file of another language is dropped
      Given a git repository whose last commit changes a Kotlin file and a Go file
      When the user asks for a dry run of the last commit
      Then the output lists only pieces of the Go file

  Rule: Pieces at four scopes

    Scenario: A changed method is cut whole in each language
      Given a git repository with one Java, Go, Rust, Python and TypeScript file, each with two methods
      And a commit that changes one line inside the first method of each file
      When the user asks for a dry run of the last commit
      Then the output lists these method pieces from their first line to their last line:
        | file          | method | first line | last line |
        | src/Shop.java | total  | 2          | 4         |
        | src/shop.go   | Total  | 3          | 5         |
        | src/shop.rs   | total  | 1          | 3         |
        | src/shop.py   | total  | 1          | 2         |
        | src/shop.ts   | total  | 1          | 3         |
      And the output lists no second method

    Scenario: A changed class and file are pieces
      Given a git repository whose last commit changes one line inside a method of a Java class
      When the user asks for a dry run of the last commit
      Then the output lists the class piece "Shop" from line 1 to line 9
      And the output lists the file piece "Shop.java" from line 1 to line 9

    Scenario: Adjacent changed lines make one diff piece
      Given a git repository whose last commit changes lines 4 to 6 and line 20 of a Python file
      When the user asks for a dry run of the last commit
      Then the output lists a diff piece of lines 4 to 6
      And the output lists a diff piece of lines 20 to 20
      And the output lists no other diff piece

    Scenario: A nested function belongs to its method
      Given a git repository whose last commit changes a line inside a Python function nested in another function
      When the user asks for a dry run of the last commit
      Then the output lists the outer function "outer" as the only method piece

  Rule: A piece holds its doc comment and annotations

    Scenario: An annotation starts the piece
      Given a git repository whose last commit changes a Java method that has a doc comment and an annotation above it
      When the user asks for a dry run of the last commit
      Then the output lists the method piece "findUser" from line 2 to line 8
      And the method piece "findUser" starts at line 2, the first line of its doc comment

  Rule: Every-file mode cuts everything

    Scenario: Every-file mode makes no diff pieces
      Given a git repository with one tracked Rust file of two functions
      When the user asks for a dry run of every file
      Then the output lists these method pieces from their first line to their last line:
        | file        | method | first line | last line |
        | src/shop.rs | total  | 1          | 3         |
        | src/shop.rs | refund | 5          | 7         |
      And the output lists no diff piece
