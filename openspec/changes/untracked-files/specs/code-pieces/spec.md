## ADDED Requirements

### Requirement: Untracked files in the uncommitted mode
The uncommitted mode SHALL also check every untracked file that git does not ignore, with every line of the file counted as changed, read from the working tree. The unstaged mode, the staged mode, the last-commit mode, the range mode and the branch mode SHALL NOT check untracked files. An untracked file SHALL still be dropped when it matches a glob of the excluded paths, when it is binary, or when its extension names none of the five languages.

#### Scenario: An untracked file is checked with the uncommitted changes
- **GIVEN** a git repository with one unstaged change to a method of a tracked file
- **AND** an untracked Go file of one function
- **WHEN** the user asks for a dry run of the uncommitted changes
- **THEN** the output lists the changed method and the function of the untracked file

#### Scenario: Every line of an untracked file is changed
- **GIVEN** a git repository with an untracked Python file of two functions
- **WHEN** the user asks for a dry run of the uncommitted changes with a method rule and a diff rule for Python
- **THEN** the output lists both functions with the method rule
- **AND** the output lists one diff piece from the first line of the file to its last line

#### Scenario: An ignored untracked file is not checked
- **GIVEN** a git repository whose .gitignore names the folder build
- **AND** an untracked Go file under build and an untracked Go file outside it
- **WHEN** the user asks for a dry run of the uncommitted changes
- **THEN** the output lists only the function of the file outside build

#### Scenario: An excluded untracked file is not checked
- **GIVEN** a git repository whose settings exclude the folder generated
- **AND** an untracked Go file under generated and an untracked Go file outside it
- **WHEN** the user asks for a dry run of the uncommitted changes
- **THEN** the output lists only the function of the file outside generated

#### Scenario: The unstaged mode does not check an untracked file
- **GIVEN** a git repository with one unstaged change to a method of a tracked file
- **AND** an untracked Go file of one function
- **WHEN** the user asks for a dry run of the unstaged changes
- **THEN** the output lists only the changed method

#### Scenario: The staged mode does not check an untracked file
- **GIVEN** a git repository with one staged change to a method of a tracked file
- **AND** an untracked Go file of one function
- **WHEN** the user asks for a dry run of the staged changes
- **THEN** the output lists only the changed method

#### Scenario: The last-commit mode does not check an untracked file
- **GIVEN** a git repository whose last commit changes one method
- **AND** an untracked Go file of one function
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists only the method changed by the last commit

#### Scenario: The branch mode does not check an untracked file
- **GIVEN** a git repository whose branch left the base branch main and then changed one method in a new commit
- **AND** an untracked Go file of one function
- **WHEN** the user asks for a dry run with no check mode
- **THEN** the output lists only the method changed in the commit

## MODIFIED Requirements

### Requirement: Changed lines per mode
The check mode SHALL decide which files and lines count as changed: the commits of the branch since it left the base, the diff between two refs, staged and unstaged changes, only staged, only unstaged, the last commit, a ready unified diff from a file or standard input, or every file of the working tree that git does not ignore, with all its lines. The code that is cut SHALL be the version the mode checks: the commit at the end of the diff, the staged text, or the working tree.

#### Scenario: The branch is checked against its base
- **GIVEN** a git repository whose branch left the base branch main and then changed one method in a new commit
- **AND** an uncommitted change to another method
- **WHEN** the user asks for a dry run with no check mode
- **THEN** the output lists the method changed in the commit
- **AND** the output does not list the method changed only in the working tree

#### Scenario: Two refs are checked
- **GIVEN** a git repository with three commits, each changing a different method
- **WHEN** the user asks for a dry run of the range from the first commit to the third
- **THEN** the output lists the methods changed by the second and third commits
- **AND** the output does not list the method changed by the first commit

#### Scenario: Uncommitted changes are checked
- **GIVEN** a git repository with one staged change and one unstaged change, each to a different method
- **WHEN** the user asks for a dry run of the uncommitted changes
- **THEN** the output lists both methods

#### Scenario: Staged changes are checked alone
- **GIVEN** a git repository with one staged change and one unstaged change, each to a different method
- **WHEN** the user asks for a dry run of the staged changes
- **THEN** the output lists only the method with the staged change

#### Scenario: Unstaged changes are checked alone
- **GIVEN** a git repository with one staged change and one unstaged change, each to a different method
- **WHEN** the user asks for a dry run of the unstaged changes
- **THEN** the output lists only the method with the unstaged change

#### Scenario: The last commit is checked
- **GIVEN** a git repository whose last two commits each change a different method
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists only the method changed by the last commit

#### Scenario: A ready diff file is checked
- **GIVEN** a git repository and a unified diff file that changes one method of a file in the working tree
- **WHEN** the user asks for a dry run of that diff file
- **THEN** the output lists that method

#### Scenario: A diff from standard input is checked
- **GIVEN** a git repository and a unified diff that changes one method of a file in the working tree
- **WHEN** the user asks for a dry run with that diff on standard input
- **THEN** the output lists that method

#### Scenario: Every file is checked
- **GIVEN** a git repository with no changes and two tracked files of one method each
- **WHEN** the user asks for a dry run of every file
- **THEN** the output lists both methods

#### Scenario: Every file includes an untracked file
- **GIVEN** a git repository with one tracked file of one method
- **AND** an untracked file of one method that git does not ignore
- **WHEN** the user asks for a dry run of every file
- **THEN** the output lists both methods

#### Scenario: Every file skips a file deleted from the working tree
- **GIVEN** a git repository with two tracked files of one method each
- **AND** one of them deleted from the working tree but not from the index
- **WHEN** the user asks for a dry run of every file
- **THEN** the output lists only the method of the other file

### Requirement: Every-file mode cuts everything
In the every-file mode every line of every file that git does not ignore, tracked or untracked, SHALL count as changed, so every method, outermost type and file is a piece; this mode SHALL make no diff pieces.

#### Scenario: Every-file mode makes no diff pieces
- **GIVEN** a git repository with one tracked Rust file of two functions
- **WHEN** the user asks for a dry run of every file with a method rule and a diff rule for Rust
- **THEN** the output lists both functions with the method rule
- **AND** the output lists no pair with the diff rule
