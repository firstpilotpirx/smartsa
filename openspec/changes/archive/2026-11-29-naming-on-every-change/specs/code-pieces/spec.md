## ADDED Requirements

### Requirement: Package pieces
Changed code SHALL also be cut into package pieces: one per folder and code language that holds a changed, added, deleted or renamed (new or old path) code file; in the every-file mode, one per folder of the files. A file that matches a glob of the excluded paths SHALL neither start a package piece nor be listed in one. Its path SHALL be the folder; its lines, numbered from 1, SHALL all count as changed. A config file SHALL give none.

#### Scenario: A changed class gives the package piece of its folder
- **GIVEN** a git repository with two Java files of the package com.acme.billing in one folder, each holding one class
- **AND** a commit that changes one line inside a method of the first class
- **WHEN** the user asks for a dry run of the last commit with a package rule for Java
- **THEN** the output lists one package piece com.acme.billing under the folder's path with the package rule
- **AND** the model would receive both file names and both class declaration lines

#### Scenario: A deleted file gives the package piece of its folder
- **GIVEN** a git repository with two Go files of the package billing in one folder
- **AND** a commit that deletes one of them
- **WHEN** the user asks for a dry run of the last commit with a package rule for Go
- **THEN** the output lists the package piece billing of that folder, listing only the file that is left

#### Scenario: A rename alone gives the package pieces of both folders
- **GIVEN** a git repository whose last commit only moves a Python file from the folder src/acme/billing to the folder src/acme/orders, with no change to its content
- **WHEN** the user asks for a dry run of the last commit with a package rule for Python
- **THEN** the output lists the package pieces acme.billing and acme.orders

#### Scenario: A config file gives no package piece
- **GIVEN** a git repository whose last commit changes a YAML file
- **AND** a package rule for YAML
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists no pair with the package rule

#### Scenario: An excluded file is left out of the package piece
- **GIVEN** a git repository whose settings exclude the files named Generated.java
- **AND** a folder of the Java files Invoice.java and Generated.java, and a commit that changes Invoice.java
- **WHEN** the user asks for a dry run of the last commit with a package rule for Java
- **THEN** the package piece lists Invoice.java and not Generated.java

### Requirement: The name and text of a package piece
A package piece SHALL be named by its package: the Java package or the Go package clause of the folder's first file in path order, else the module path of the folder (Rust below `src/`, Python below a leading `src/`, TypeScript the folder path). Its text SHALL hold, for each code file of its language directly in the folder in the working tree, in path order (in a git mode only the files git does not ignore), the file name and then the declaration line of each outermost class and function.

#### Scenario: Package names per language
- **GIVEN** a Go file declaring the package billing in the folder internal/bill, a Rust file at src/billing/order.rs, a Python file at src/acme/billing/order.py and a TypeScript file at src/billing/order.ts
- **WHEN** a changed method of each file is cut
- **THEN** the package pieces are named billing, billing, acme.billing and src/billing

### Requirement: Class change pieces
Changed code SHALL also be cut into class change pieces: one for every class piece whose class is found, by name and then in file order, among the outermost classes of the file before the change. A class change piece SHALL keep the class piece's facts and code and SHALL also carry the class's code before the change and the commit messages of a change piece. A class with no match, a file with no version before the change and the every-file mode SHALL make none; a change rule SHALL get none.

#### Scenario: A changed class is a class change piece
- **GIVEN** a git repository whose last commit changes one line inside a method of a Java class
- **WHEN** the user asks for a dry run of the last commit with a class change rule and a change rule for Java
- **THEN** the output lists a class change piece of the class with the class change rule
- **AND** the output lists a change piece of the method only with the change rule

#### Scenario: A new class is not a class change piece
- **GIVEN** a git repository whose last commit adds a new Java file of one class
- **WHEN** the user asks for a dry run of the last commit with a class change rule for Java
- **THEN** the output lists no pair with the class change rule

### Requirement: The short form of a large class
When a class piece or a class change piece is over a rule's size limit, the rule SHALL be paired with the piece's short form when the short form is within that limit: the class's declaration line and the first line of each direct member of its body, each with its own file line number, for the code before the change as well. A short form within the limit SHALL be paired in place of the dropped piece, and the dry run SHALL mark its pair line as a short form.

#### Scenario: A large class is checked in its short form
- **GIVEN** a git repository whose last commit changes a method of a Java class of 300 lines with 12 members
- **AND** a class rule for Java with a size limit of 1 to 200 lines
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output pairs the class with the rule, marked as a short form

#### Scenario: A short form over the limit is not paired
- **GIVEN** a git repository whose last commit changes a method of a Java class of 300 lines with 40 members
- **AND** a class rule for Java with a size limit of 1 to 20 lines
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists no pair with that rule

### Requirement: A moved class is a changed class
A changed line that is the package declaration of a Java file or the package clause of a Go file SHALL count every outermost class of the file as changed, so it gives a class piece and, with a version before the change, a class change piece.

#### Scenario: A class moved to another package is a class piece
- **GIVEN** a git repository whose last commit moves a Java file to another folder and changes only its package declaration
- **WHEN** the user asks for a dry run of the last commit with a class rule and a package rule for Java
- **THEN** the output lists the class piece of its class with the class rule
- **AND** the output lists the package pieces of the old and the new folder with the package rule

## MODIFIED Requirements

### Requirement: Pieces at four scopes
Changed code SHALL be cut into pieces at four scopes, besides the change, class change and package pieces: a method piece for every function or method that holds a changed line and is not inside another function; a class piece for every outermost type declaration that holds one; a file piece for every changed file; a diff piece for every run of adjacent changed lines. A piece SHALL keep its file, first and last line, name and changed lines.

#### Scenario: A changed method is cut whole in each language
- **GIVEN** a git repository with one Java, Go, Rust, Python and TypeScript file, each with two methods
- **AND** a commit that changes one line inside the first method of each file
- **WHEN** the user asks for a dry run of the last commit with a method rule for all five languages
- **THEN** the output lists the first method of each file from its first line to its last line
- **AND** the output lists no second method

#### Scenario: A changed class and file are pieces
- **GIVEN** a git repository whose last commit changes one line inside a method of a Java class
- **WHEN** the user asks for a dry run of the last commit with a class rule and a file rule for Java
- **THEN** the output lists the class from its first line to its last line with the class rule
- **AND** the output lists the whole file with the file rule

#### Scenario: Adjacent changed lines make one diff piece
- **GIVEN** a git repository whose last commit changes lines 4 to 6 and line 20 of a Python file
- **WHEN** the user asks for a dry run of the last commit with a diff rule for Python
- **THEN** the output lists a diff piece of lines 4 to 6 and a diff piece of line 20

#### Scenario: A nested function belongs to its method
- **GIVEN** a git repository whose last commit changes a line inside a Python function nested in another function
- **WHEN** the user asks for a dry run of the last commit with a method rule for Python
- **THEN** the output lists the outer function as the only method piece

### Requirement: A rule fits a piece only when every filter passes
A rule SHALL be paired with a piece only when every filter passes: the rule is on for the run; its scope is the piece's scope; it needs no commit message or the piece has one; one of its language sets holds the piece's language and that set's paths are empty or one matches the file; the piece's line count is within the rule's size limit, else the shared one, or for a class or class change piece its short form's line count is; the name and body regexes are empty or find the piece's name and text; and the skip regex is empty or does not find the text.

#### Scenario: A disabled rule is not paired
- **GIVEN** a git repository whose last commit changes a Go method
- **AND** an available method rule for Go that the settings do not turn on
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists no pair with that rule

#### Scenario: A rule of another language set is not paired
- **GIVEN** a git repository whose last commit changes a Go method
- **AND** a method rule whose only language set is Python
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists no pair with that rule

#### Scenario: A rule outside its paths is not paired
- **GIVEN** a git repository whose last commit changes a Go method in the folder cmd
- **AND** a method rule for Go whose paths hold only the folder internal
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists no pair with that rule

#### Scenario: A piece outside the size limit is not paired
- **GIVEN** a git repository whose last commit changes a Go method of 2 lines
- **AND** a method rule for Go with a size limit of 3 to 120 lines
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists no pair with that rule

#### Scenario: The name regex picks the method
- **GIVEN** a git repository whose last commit changes the Go methods GetUser and SaveUser
- **AND** a method rule for Go whose name regex matches names that start with Get
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output pairs the rule with GetUser only

#### Scenario: The body regex picks the method
- **GIVEN** a git repository whose last commit changes two TypeScript methods, one of which calls fetch
- **AND** a method rule for TypeScript whose body regex matches fetch
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output pairs the rule with the method that calls fetch only

#### Scenario: A rule that needs a message is not paired without one
- **GIVEN** a git repository with an uncommitted change to a Go method
- **AND** a change rule for Go that needs a commit message
- **WHEN** the user asks for a dry run of the uncommitted changes
- **THEN** the output lists no pair with that rule

### Requirement: The package of a piece per language
The package SHALL be the Java package declaration, the Go package clause, the Rust module path built from the file path below `src/`, the Python module built from the file path below a leading `src/`, and the TypeScript file path without its extension; a config file SHALL have no package. A package piece SHALL have its own name as its package.

#### Scenario: Package per language
- **GIVEN** a Java file declaring the package com.acme.billing, a Go file declaring the package billing, a Rust file at src/billing/order.rs, a Python file at src/acme/billing/order.py and a TypeScript file at src/billing/order.ts
- **WHEN** a changed method of each file is cut
- **THEN** the packages are com.acme.billing, billing, billing::order, acme.billing.order and src/billing/order

### Requirement: Class and function per scope
A method piece SHALL have its enclosing type chain as its class and its own name as its function; a Go method SHALL have its receiver type as its class. A class piece and a class change piece SHALL have their own chain as their class and no function or signature. A file piece SHALL have no class, function or signature. A package piece SHALL have its name as its package and no class, function or signature. A diff piece SHALL take the class, function and signature of the innermost method or class that holds its first line.

#### Scenario: A diff piece takes its method's facts
- **GIVEN** a changed line inside the Java method total of the class Order
- **WHEN** the diff piece of that line is cut
- **THEN** its class is Order, its function is total and its signature is the signature of total

#### Scenario: A Go method's class is its receiver
- **GIVEN** a Go method Total with the receiver (o *Order)
- **WHEN** a changed line in Total is cut
- **THEN** the method piece's class is Order and its signature is func (o *Order) Total() int

#### Scenario: A file piece has no class or function
- **GIVEN** a changed Java file with one class
- **WHEN** the file piece is cut
- **THEN** its path and package are set and its class, function and signature are empty

#### Scenario: A package piece has only its package
- **GIVEN** a changed Java file of the package com.acme.billing
- **WHEN** the package piece is cut
- **THEN** its path is the file's folder, its package is com.acme.billing and its class, function and signature are empty

### Requirement: Dry run output
A dry run SHALL write the mode line, then the pairs under each file path, or folder path for a package piece, in path order, one line per pair (line range, scope, name, rule id, rule name), then a summary line with the numbers of pairs, model calls, pieces and files. A two-file pair SHALL be followed by a line with its pair piece; a piece with no pair SHALL be listed with a mark and counted as neither a pair nor a call; a pair of a short form SHALL end with a short-form mark. Each pair SHALL count its rule's votes as calls. A dry run SHALL ask no model and exit with code 0.

#### Scenario: The pairs and the call count are listed
- **GIVEN** a git repository whose last commit changes one Go method
- **AND** two method rules for Go that fit it, the second with 3 votes
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the output lists the file path, then one line per rule with the method's line range and name
- **AND** the summary line reads 2 pairs, 4 model calls, 5 pieces and 1 file
- **AND** the run exits with code 0

#### Scenario: Nothing changed
- **GIVEN** a git repository with no uncommitted changes
- **WHEN** the user asks for a dry run of the uncommitted changes
- **THEN** the summary line reads 0 pairs, 0 model calls, 0 pieces and 0 files
- **AND** the run exits with code 0

#### Scenario: A short-form pair is marked
- **GIVEN** a git repository whose last commit changes a method of a Java class over a class rule's size limit whose short form fits it
- **WHEN** the user asks for a dry run of the last commit
- **THEN** the class's pair line ends with the short-form mark
