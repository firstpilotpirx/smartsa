@code_pieces @e2e
Feature: Code pieces and the dry run

  Rule: Changed lines per mode

    Scenario: The branch is checked against its base
      Given a git repository whose branch left the base branch main and then changed one method in a new commit
      And an uncommitted change to another method
      When the user asks for a dry run with no check mode
      Then the output lists the method changed in the commit
      And the output does not list the method changed only in the working tree

    Scenario: Two refs are checked
      Given a git repository with three commits, each changing a different method
      When the user asks for a dry run of the range from the first commit to the third
      Then the output lists the methods changed by the second and third commits
      And the output does not list the method changed by the first commit

    Scenario: Uncommitted changes are checked
      Given a git repository with one staged change and one unstaged change, each to a different method
      When the user asks for a dry run of the uncommitted changes
      Then the output lists both methods

    Scenario: Staged changes are checked alone
      Given a git repository with one staged change and one unstaged change, each to a different method
      When the user asks for a dry run of the staged changes
      Then the output lists only the method with the staged change

    Scenario: Unstaged changes are checked alone
      Given a git repository with one staged change and one unstaged change, each to a different method
      When the user asks for a dry run of the unstaged changes
      Then the output lists only the method with the unstaged change

    Scenario: The last commit is checked
      Given a git repository whose last two commits each change a different method
      When the user asks for a dry run of the last commit
      Then the output lists only the method changed by the last commit

    Scenario: A ready diff file is checked
      Given a git repository and a unified diff file that changes one method of a file in the working tree
      When the user asks for a dry run of that diff file
      Then the output lists that method

    Scenario: A diff from standard input is checked
      Given a git repository and a unified diff that changes one method of a file in the working tree
      When the user asks for a dry run with that diff on standard input
      Then the output lists that method

    Scenario: Every file is checked
      Given a git repository with no changes and two tracked files of one method each
      When the user asks for a dry run of every file
      Then the output lists both methods

    Scenario: Every file includes an untracked file
      Given a git repository with one tracked file of one method
      And an untracked file of one method that git does not ignore
      When the user asks for a dry run of every file
      Then the output lists both methods

  Rule: Untracked files in the uncommitted mode

    Scenario: An untracked file is checked with the uncommitted changes
      Given a git repository with one unstaged change to a method of a tracked file
      And an untracked Go file of one function
      When the user asks for a dry run of the uncommitted changes
      Then the output lists the changed method and the function of the untracked file

    Scenario: Every line of an untracked file is changed
      Given a git repository with an untracked Python file of two functions
      When the user asks for a dry run of the uncommitted changes with a method rule and a diff rule for Python
      Then the output lists both functions with the method rule
      And the output lists one diff piece from the first line of the file to its last line

  Rule: A deletion marks the line above it

    Scenario: A removed line marks its method
      Given a git repository whose last commit only removed one line from inside a method
      When the user asks for a dry run of the last commit
      Then the output lists that method

  Rule: Files that are not checked

    Scenario: An excluded file is dropped
      Given a git repository whose settings exclude the folder generated
      And a commit that changes a method in a file under generated and a method in another file
      When the user asks for a dry run of the last commit
      Then the output lists only the method in the other file

    Scenario: A file of another language is dropped
      Given a git repository whose last commit changes a Kotlin file and a Go file
      When the user asks for a dry run of the last commit
      Then the output lists only pieces of the Go file

    Scenario: A deleted file is dropped
      Given a git repository whose last commit deletes a Java file
      When the user asks for a dry run of the last commit
      Then the output lists no piece of that file

  Rule: Package pieces

    Scenario: A changed class gives the package piece of its folder
      Given a git repository with two Java files of the package com.acme.billing in one folder, each holding one class
      And a commit that changes one line inside a method of the first class
      When the user asks for a dry run of the last commit with a package rule for Java
      Then the output lists one package piece com.acme.billing under the folder's path with the package rule
      And the model would receive both file names and both class declaration lines

    Scenario: A deleted file gives the package piece of its folder
      Given a git repository with two Go files of the package billing in one folder
      And a commit that deletes one of them
      When the user asks for a dry run of the last commit with a package rule for Go
      Then the output lists the package piece billing of that folder, listing only the file that is left

    Scenario: A rename alone gives the package pieces of both folders
      Given a git repository whose last commit only moves a Python file from the folder src/acme/billing to the folder src/acme/orders, with no change to its content
      When the user asks for a dry run of the last commit with a package rule for Python
      Then the output lists the package pieces acme.billing and acme.orders

    Scenario: An excluded file is left out of the package piece
      Given a git repository whose settings exclude the files named Generated.java
      And a folder of the Java files Invoice.java and Generated.java, and a commit that changes Invoice.java
      When the user asks for a dry run of the last commit with a package rule for Java
      Then the package piece lists Invoice.java and not Generated.java

  Rule: The short form of a large class

    Scenario: A large class is checked in its short form
      Given a git repository whose last commit changes a method of a Java class of 300 lines with 12 members
      And a class rule for Java with a size limit of 1 to 200 lines
      When the user asks for a dry run of the last commit
      Then the output pairs the class with the rule, marked as a short form
      And the model would receive the class declaration line and the first line of each member, each with its file line number

  Rule: A moved class is a changed class

    Scenario: A class moved to another package is a class piece
      Given a git repository whose last commit moves a Java file to another folder and changes only its package declaration
      When the user asks for a dry run of the last commit with a class rule and a package rule for Java
      Then the output lists the class piece of its class with the class rule
      And the output lists the package pieces of the old and the new folder with the package rule

  Rule: Pieces at four scopes

    Scenario: A changed method is cut whole in each language
      Given a git repository with one Java, Go, Rust, Python and TypeScript file, each with two methods
      And a commit that changes one line inside the first method of each file
      When the user asks for a dry run of the last commit with a method rule for all five languages
      Then the output lists the first method of each file from its first line to its last line
      And the output lists no second method

    Scenario: A changed class and file are pieces
      Given a git repository whose last commit changes one line inside a method of a Java class
      When the user asks for a dry run of the last commit with a class rule and a file rule for Java
      Then the output lists the class from its first line to its last line with the class rule
      And the output lists the whole file with the file rule

  Rule: Change pieces

    Scenario: A new file has no change piece
      Given a git repository whose last commit adds a new Python file of one function
      When the user asks for a dry run of the last commit with a change rule for Python
      Then the output lists no pair with the change rule

  Rule: Code before the change

    Scenario: The last commit is compared with its parent
      Given a git repository whose last commit changes the return value of a Go method
      And a change rule for Go and a stub model server
      When smartsa checks the last commit
      Then the model is asked with the method's code before the commit and its code after it

    Scenario: Unstaged changes are compared with the staged text
      Given a git repository with a staged change and then an unstaged change to one Java method
      And a change rule for Java and a stub model server
      When smartsa checks the unstaged changes
      Then the model is asked with the staged code of the method as the code before the change

  Rule: Commit message of a change piece

    Scenario: The branch gives every message that touches the file
      Given a git repository whose branch left main and then made two commits that change one Go method and one commit that changes another file
      And a change rule for Go and a stub model server
      When smartsa checks the branch against main
      Then the model is asked with the messages of the two commits that change the method's file, oldest first
      And the model is not asked with the message of the other commit

    Scenario: Uncommitted changes have no message
      Given a git repository with an uncommitted change to a Go method
      And a change rule for Go that does not need a message and a stub model server
      When smartsa checks the uncommitted changes
      Then the model is asked with an empty commit message

  Rule: A piece knows where it stands

    Scenario: A method's facts in each language
      Given a git repository with one Java, Go, Rust, Python and TypeScript file, each holding a method of a type
      And a commit that changes one line inside that method in each file
      And a stub model server that reports a violation in each method
      When the user checks the last commit with a method rule for all five languages
      Then for each method the model receives its path, its package, its type as the class, its name as the function and its signature
      And the report shows each finding with the place of its method

  Rule: A piece holds its doc comment and annotations

    Scenario: A skip regex sees the annotation
      Given a method rule for Java whose skip regex matches the annotation Cacheable
      And a git repository whose last commit changes a Java method with that annotation above it
      When the user asks for a dry run of the last commit
      Then the output lists no pair of that method with the rule

  Rule: Every-file mode cuts everything

    Scenario: Every-file mode makes no diff pieces
      Given a git repository with one tracked Rust file of two functions
      When the user asks for a dry run of every file with a method rule and a diff rule for Rust
      Then the output lists both functions with the method rule
      And the output lists no pair with the diff rule

  Rule: A rule fits a piece only when every filter passes

    Scenario: A disabled rule is not paired
      Given a git repository whose last commit changes a Go method
      And an available method rule for Go that the settings do not turn on
      When the user asks for a dry run of the last commit
      Then the output lists no pair with that rule

    Scenario: The name regex picks the method
      Given a git repository whose last commit changes the Go methods GetUser and SaveUser
      And a method rule for Go whose name regex matches names that start with Get
      When the user asks for a dry run of the last commit
      Then the output pairs the rule with GetUser only

  Rule: Rules chosen for the run

    Scenario: Only the named rule runs
      Given a git repository whose last commit changes a Go method that two turned-on method rules fit
      When the user asks for a dry run of the last commit with only the first rule
      Then the output pairs the method with the first rule only

    Scenario: A skipped rule does not run
      Given a git repository whose last commit changes a Go method that two turned-on method rules fit
      When the user asks for a dry run of the last commit and turns the first rule off
      Then the output pairs the method with the second rule only

    Scenario: A named prefix runs its group
      Given a git repository whose last commit changes a Go method that the method rules P01, P02 and Q01 fit
      And settings that turn on only the rule Q01
      When the user asks for a dry run of the last commit with only the prefix P
      Then the output pairs the method with P01 and P02 only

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

  Rule: Dry run colour

    Scenario: Piped dry run output has no colour
      Given a git repository whose last commit changes one Go method
      When the user asks for a dry run of the last commit with the output sent to a file
      Then the output holds no colour codes

    Scenario: Dry run colour can be forced
      Given a git repository whose last commit changes one Go method
      When the user asks for a dry run of the last commit with colour set to always and the output sent to a file
      Then the output holds colour codes

  Rule: A dry run that cannot read the code fails

    Scenario: Outside a git repository the dry run fails
      Given a folder with a valid settings file that is not a git repository
      When the user asks for a dry run
      Then the run fails with exit code 2
      And the error output says the folder is not a git repository and has a hint line

    Scenario: A diff file needs no git repository
      Given a folder with a valid settings file that is not a git repository
      And a unified diff file that changes one method of a file in that folder
      When the user asks for a dry run of that diff file
      Then the output lists that method
      And the run exits with code 0

    Scenario: An unknown base fails
      Given a git repository with no branch named develop
      When the user asks for a dry run of the branch against develop
      Then the run fails with exit code 2
      And the error output names develop and has a hint line

    Scenario: A bad regex fails
      Given a git repository whose settings turn on a rule B01 with a name regex that does not compile
      When the user asks for a dry run
      Then the run fails with exit code 2
      And the error output names the rule B01 and its name regex key and has a hint line
