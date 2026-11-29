## MODIFIED Requirements

### Requirement: Prompt from the template
For each piece + rule pair, smartsa SHALL build the prompt from the shared prompt template by replacing only the known placeholders: the rule's name, question, violation signs, allowed cases, examples, the piece's language and code, and the piece's facts — `{path}`, `{package}`, `{class}`, `{function}`, `{signature}`, `{scope}`, `{lines}` and `{changed_lines}`. The class SHALL be written as its chain joined by the language's separator, `::` for Rust and `.` for the other languages; the lines as `first-last`; the changed lines as ranges of adjacent lines, such as `42-44, 50`. A fact the piece does not have SHALL be filled with an empty text. The examples SHALL be those of the language set that holds the piece's language. List values SHALL be written one item per line. Any other curly braces in the template SHALL stay as they are.

#### Scenario: Placeholders are filled
- **GIVEN** a template that names the rule, its question, its violation signs, its allowed cases, the examples, the language and the code
- **AND** a rule with two violation signs and one example of each verdict for Java
- **WHEN** a Java method is checked against that rule
- **THEN** the model receives the rule's name, question and both violation signs on their own lines
- **AND** it receives the Java examples, each followed by its sample answer
- **AND** it receives the language name and the method's code

#### Scenario: Piece facts are filled
- **GIVEN** a template that names the path, package, class, function, signature, scope, lines and changed lines
- **AND** a Java method total of the class Order in the package com.acme.billing at lines 40 to 52 of src/Order.java, with lines 42, 43 and 50 changed
- **WHEN** the method is checked
- **THEN** the model receives src/Order.java, com.acme.billing, Order, total, the method's signature, method, 40-52 and 42-43, 50

#### Scenario: A missing fact is empty
- **GIVEN** a template that names the class and the function
- **WHEN** a file piece is checked
- **THEN** the model receives an empty text in place of both

#### Scenario: Other braces stay
- **GIVEN** a template that holds a JSON answer sample in curly braces and an unknown placeholder
- **WHEN** a piece is checked
- **THEN** the model receives the JSON answer sample and the unknown placeholder unchanged

### Requirement: Examples in the prompt
Each example SHALL be written as its code, each line prefixed with its number counted from 1, followed by a sample answer in the answer format: built from its quote and reason, with the line that holds the quote, for a violation, and a plain no-violation answer for an allowed case.

#### Scenario: Examples carry sample answers
- **GIVEN** a rule with one violation example and one allowed example for Java
- **WHEN** a Java method is checked against that rule
- **THEN** the violation example is followed by an answer that reports a violation with its quote and reason
- **AND** the allowed example is followed by an answer that reports no violation

#### Scenario: Example lines are numbered
- **GIVEN** a violation example of three lines whose quote stands on its second line
- **WHEN** a pair with that example is checked
- **THEN** the example's lines are prefixed with the numbers 1, 2 and 3
- **AND** its sample answer names line 2

### Requirement: Quote and changed-line check
When the rule requires a quote, smartsa SHALL keep a violation only when its quote, without surrounding spaces and without a line-number prefix the model copied from the code, appears word for word in the piece; the finding's line SHALL be the file line that holds the quote, the one the model named when several do, and its column SHALL be where the quote starts in that line. When only changed lines are reported, smartsa SHALL keep a violation only when its line is a changed line. These checks SHALL also run on answers taken from the result cache.

#### Scenario: A made-up quote is dropped
- **GIVEN** a rule that requires a quote and a model that reports a violation with a quote that is not in the piece
- **WHEN** the pair is checked
- **THEN** no finding is reported

#### Scenario: The quote sets the line and column
- **GIVEN** a rule that requires a quote and a model that reports a quote found at file line 44, at a wrong line number
- **WHEN** the pair is checked
- **THEN** the finding is reported at line 44, at the column where the quote starts

#### Scenario: A copied number prefix is stripped
- **GIVEN** a rule that requires a quote and a model that quotes `> 43 | return total;` from the code
- **WHEN** the pair is checked
- **THEN** the finding is kept with the quote `return total;` at line 43

#### Scenario: A finding on an unchanged line is dropped
- **GIVEN** only changed lines are reported and a model that reports a violation on a line the diff did not change
- **WHEN** the pair is checked
- **THEN** no finding is reported

#### Scenario: A quote is not checked when the rule does not require one
- **GIVEN** a rule that does not require a quote and a model that reports a violation with no quote
- **WHEN** the pair is checked
- **THEN** the finding is reported at the line the model named

### Requirement: Result cache
smartsa SHALL keep the read answer of every checked pair in a result cache in the configured cache folder, keyed by the full prompt, the model, the temperature and the number of votes. A pair whose key is in the cache SHALL not be asked again and SHALL count as a cache hit. Unchecked pairs SHALL not be kept.

#### Scenario: A second run answers from the cache
- **GIVEN** a change with two pairs checked once against a stub model server
- **WHEN** smartsa runs again on the same change
- **THEN** the server receives no new request
- **AND** the report shows the same findings and two cache hits

#### Scenario: A changed rule is asked again
- **GIVEN** a pair checked once and kept in the cache
- **WHEN** the rule's question changes and smartsa runs again
- **THEN** the model is asked again for that pair

#### Scenario: A cached answer is checked again
- **GIVEN** a cached violation on a line the diff did not change, kept by a run that reported every line
- **WHEN** smartsa runs again on the same diff with only changed lines reported
- **THEN** the model is not asked again
- **AND** no finding is reported for that pair

## ADDED Requirements

### Requirement: Code lines carry file line numbers
The `{code}` placeholder SHALL be filled with the piece's code, each line prefixed with its line number in the file, right-aligned to the widest number of the piece, and a ` | ` separator; a changed line SHALL start with `>` and any other line with a space, as in `  42 | ` and `> 43 | `.

#### Scenario: File lines and changed marks
- **GIVEN** a method at lines 9 to 11 of its file with line 10 changed
- **WHEN** the method is checked
- **THEN** the model receives its lines prefixed with `   9 | `, `> 10 | ` and `  11 | `

### Requirement: Reading the answer with file lines
smartsa SHALL read the model's answer as a JSON object with a violation flag and, for a violation, a line of the file, a quote and a reason. A JSON object wrapped in a markdown code fence, or surrounded by other text, SHALL be accepted. A line outside the piece SHALL count as no line. An answer with no readable JSON object SHALL make that call unchecked.

#### Scenario: A fenced answer is read
- **GIVEN** a model that wraps its JSON answer in a markdown code fence
- **WHEN** a pair is checked
- **THEN** the answer is read and its finding is reported

#### Scenario: The line is the file line
- **GIVEN** a method that starts at line 40 of its file
- **AND** a rule that does not require a quote and a model that reports a violation at line 42
- **WHEN** the pair is checked
- **THEN** the finding is reported at line 42 of the file

#### Scenario: A line outside the piece is the piece's first line
- **GIVEN** a method at lines 40 to 52 of its file
- **AND** a rule that does not require a quote and a model that reports a violation at line 3
- **WHEN** the pair is checked
- **THEN** the finding is reported at line 40 of the file

#### Scenario: An unreadable answer leaves the pair unchecked
- **GIVEN** a model that answers with plain text and no JSON object
- **WHEN** a pair is checked
- **THEN** no finding is reported for the pair
- **AND** the summary counts one unchecked pair
- **AND** nothing is kept in the cache

## REMOVED Requirements

### Requirement: Reading the answer
**Reason**: the model now names a file line, since the code carries file line numbers; the piece-line reading is replaced by "Reading the answer with file lines".
**Migration**: none; a custom prompt template that tells the model to count lines inside the piece should tell it to give the file line shown before each code line.
