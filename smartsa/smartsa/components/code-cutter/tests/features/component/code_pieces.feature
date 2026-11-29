@code_pieces @component
Feature: Code pieces
  How changed code is cut into pieces: the file's language, the four scopes,
  the change pieces, the doc comments and annotations above a method, and the
  every-file mode.

  Rule: Files that are not checked

    Scenario: A file of another language is dropped
      Given a git repository whose last commit changes a Kotlin file and a Go file
      When the user asks for a dry run of the last commit
      Then the output lists only pieces of the Go file

    Scenario: A file with no known extension or name is dropped
      Given a git repository whose last commit changes a Markdown file and a YAML file
      When the user asks for a dry run of the last commit
      Then the output lists the file piece of the YAML file
      And the output lists pieces of 1 file

  Rule: Config languages

    Scenario: A config file is read by its extension
      Given a git repository whose last commit changes one config file of each language found by its extension
      When the user asks for a dry run of the last commit
      Then the output lists these file pieces with their config language:
        | file                 | language |
        | Cargo.toml           | toml     |
        | deploy/app.yaml      | yaml     |
        | package.json         | json     |
        | pom.xml              | xml      |
        | app/build.gradle.kts | gradle   |
        | db/V1__init.sql      | sql      |

    Scenario: A config file is read by its name
      Given a git repository whose last commit changes a Dockerfile, a Dockerfile named for its worker stage, a Containerfile and a Go module file
      When the user asks for a dry run of the last commit
      Then the output lists these file pieces with their config language:
        | file              | language   |
        | Dockerfile        | dockerfile |
        | Dockerfile.worker | dockerfile |
        | Containerfile     | dockerfile |
        | go.mod            | gomod      |

  Rule: A config file gives file and diff pieces

    Scenario: A changed config file gives a file piece and a diff piece
      Given a git repository whose last commit changes lines 3 to 4 of a YAML file
      When the user asks for a dry run of the last commit
      Then the output lists the file piece "app.yaml" from line 1 to line 6
      And the output lists a diff piece "app.yaml" of lines 3 to 4
      And the output lists no method piece and no class piece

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

  Rule: Change pieces

    Scenario: A changed method is a change piece in each language
      Given a git repository with one Java, Go, Rust, Python and TypeScript file, each with two methods
      And a commit that changes one line inside the first method of each file
      When the user asks for a dry run of the last commit
      Then the output lists these change pieces from their first line to their last line:
        | file          | method | first line | last line |
        | src/Shop.java | total  | 2          | 4         |
        | src/shop.go   | Total  | 3          | 5         |
        | src/shop.rs   | total  | 1          | 3         |
        | src/shop.py   | total  | 1          | 2         |
        | src/shop.ts   | total  | 1          | 3         |
      And each change piece holds its method's code before the commit
      And the output lists no change piece of a second method

    Scenario: A new method is not a change piece
      Given a git repository whose last commit adds a new Go method to a file that already has another method
      When the user asks for a dry run of the last commit
      Then the output lists the method piece "Refund" from line 7 to line 9
      And the output lists no change piece

    Scenario: Every-file mode makes no change pieces
      Given a git repository with one tracked Rust file of one function
      When the user asks for a dry run of every file
      Then the output lists the method piece "total" from line 1 to line 3
      And the output lists no change piece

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
