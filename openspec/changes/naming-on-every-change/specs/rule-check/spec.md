## MODIFIED Requirements

### Requirement: Prompt from the template
For a piece that is not a change piece or a class change piece, smartsa SHALL build the prompt from the prompt template, or the pair prompt template for a two-file rule, filling only the known placeholders: the rule's name, question, violation signs, allowed cases and its language set's examples, one list item per line, and the piece's language, code and facts. The pair template SHALL also fill `{pair_path}`, `{pair_lines}`, `{pair_function}`, `{pair_signature}` and numbered `{pair_code}`. Other braces SHALL stay.

#### Scenario: Placeholders are filled
- **GIVEN** a template that names the rule, its question, its violation signs, its allowed cases, the examples, the language and the code
- **AND** a rule with two violation signs and one example of each verdict for Java
- **WHEN** a Java method is checked against that rule
- **THEN** the model receives the rule's name, question and both violation signs on their own lines
- **AND** it receives the Java examples, each followed by its sample answer
- **AND** it receives the language name and the method's code

#### Scenario: Other braces stay
- **GIVEN** a template that holds a JSON answer sample in curly braces and an unknown placeholder
- **WHEN** a piece is checked
- **THEN** the model receives the JSON answer sample and the unknown placeholder unchanged

#### Scenario: Both pieces are in the prompt
- **GIVEN** a two-file rule and a test piece with its tested method as its pair
- **WHEN** the prompt is built
- **THEN** the prompt holds the test's path, lines and numbered code
- **AND** the prompt holds the tested method's path, lines, name, signature and numbered code

### Requirement: Quote and changed-line check
When the rule requires a quote, smartsa SHALL keep a violation only when its quote, trimmed and without a copied line-number prefix, is word for word in the piece; for a two-file rule, in the named piece, else the other. The finding SHALL take that piece's file, the file line of the quote (the named one when several hold it) and its column. With only changed lines reported, a violation in the main piece SHALL be kept only on a changed line, unless the rule reports unchanged lines. Cached answers SHALL be checked alike.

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

#### Scenario: A rule that reports unchanged lines keeps the name line
- **GIVEN** only changed lines are reported and a method rule that reports unchanged lines
- **AND** a method whose body changed and whose name line did not
- **AND** a model that reports a violation quoting the name line
- **WHEN** the pair is checked
- **THEN** the finding is reported at the name line

#### Scenario: A quote is not checked when the rule does not require one
- **GIVEN** a rule that does not require a quote and a model that reports a violation with no quote
- **WHEN** the pair is checked
- **THEN** the finding is reported at the line the model named

#### Scenario: A quote in the other piece is kept
- **GIVEN** a two-file rule that requires a quote, and a test piece with its pair
- **AND** a model answer that names piece 1 but quotes a line of the tested method
- **WHEN** the answer is checked
- **THEN** the finding is kept at the tested method's file and the line of the quote

#### Scenario: A made-up quote in neither piece is dropped
- **GIVEN** a two-file rule that requires a quote, and a test piece with its pair
- **AND** a model answer whose quote is in neither piece
- **WHEN** the answer is checked
- **THEN** no finding is made

### Requirement: Code lines carry file line numbers
The `{code}` placeholder SHALL be filled with the piece's code, each line prefixed with its line number in the file, right-aligned to the widest number of the piece, and a ` | ` separator; a changed line SHALL start with `>` and any other line with a space, as in `  42 | ` and `> 43 | `. A short form SHALL number each line with its own file line, and a quote in it SHALL take that line; a package piece SHALL number its lines from 1.

#### Scenario: File lines and changed marks
- **GIVEN** a method at lines 9 to 11 of its file with line 10 changed
- **WHEN** the method is checked
- **THEN** the model receives its lines prefixed with `   9 | `, `> 10 | ` and `  11 | `

#### Scenario: A short form keeps its file lines
- **GIVEN** the short form of a Java class of the lines 12, 40 and 95 of its file
- **AND** a model that quotes the line 40
- **WHEN** the pair is checked
- **THEN** the model receives the three lines prefixed with 12, 40 and 95
- **AND** the finding is reported at line 40

### Requirement: Prompt for a change piece
For a change piece and a class change piece, smartsa SHALL build the prompt from the change prompt template, in place of the shared one, by replacing the shared placeholders and three more: the code before the change, the code after it and the commit message. The code after the change SHALL also fill the code placeholder and SHALL be written as the code of any other piece; the code before SHALL be written the same way, with the line numbers of the old file. A piece with no commit message SHALL get an empty message.

#### Scenario: The change placeholders are filled
- **GIVEN** a change template that names the code before, the code after and the commit message
- **AND** a change piece of a Go method with a commit message
- **WHEN** the piece is checked against a change rule
- **THEN** the model receives the method's code before the change, its code after it and the commit message
- **AND** it does not receive the text of the shared prompt template

#### Scenario: A class change piece uses the change template
- **GIVEN** a change template that names the code before and the code after
- **AND** a class change piece of a Java class
- **WHEN** the piece is checked against a class change rule
- **THEN** the model receives the class's code before the change and its code after it

#### Scenario: Other pieces keep the shared template
- **GIVEN** a change template and a shared template with different texts
- **WHEN** a method piece is checked against a method rule
- **THEN** the model receives the text of the shared template

### Requirement: The answer quotes the code after the change
For a change piece and a class change piece, the quote and changed-line check SHALL look only in the code after the change: a violation whose quote appears only in the code before the change SHALL be dropped.

#### Scenario: A quote from the old code is dropped
- **GIVEN** a change piece whose removed line is not in the code after the change
- **AND** a rule that requires a quote and a model that quotes that removed line
- **WHEN** the pair is checked
- **THEN** no finding is reported

#### Scenario: A quote from the old class code is dropped
- **GIVEN** a class change piece whose removed line is not in the class code after the change
- **AND** a rule that requires a quote and a model that quotes that removed line
- **WHEN** the pair is checked
- **THEN** no finding is reported

### Requirement: Reading the answer with file lines
smartsa SHALL read the model's answer as a JSON object with a violation flag and, for a violation, a line of the file, a quote and a reason. A JSON object wrapped in a markdown code fence, or surrounded by other text, SHALL be accepted. A line outside the piece SHALL count as no line; for a short form, so SHALL a line that is not one of its lines. An answer with no readable JSON object SHALL make that call unchecked.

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

#### Scenario: A line missing from a short form is its first line
- **GIVEN** the short form of a Java class of the lines 12, 40 and 95 of its file
- **AND** a rule that does not require a quote and a model that reports a violation at line 41
- **WHEN** the pair is checked
- **THEN** the finding is reported at line 12 of the file
