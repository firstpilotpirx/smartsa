## MODIFIED Requirements

### Requirement: Prompt from the template
For each piece + rule pair, smartsa SHALL build the prompt from the shared prompt template, or from the pair prompt template for a pair of a two-file rule, by replacing only the known placeholders: the rule's name, question, violation signs, allowed cases, examples, the piece's language and code, and the piece's facts of the next requirement. The examples SHALL be those of the language set that holds the piece's language. List values SHALL be written one item per line. The pair prompt template SHALL also take the pair placeholders `{pair_path}`, `{pair_lines}`, `{pair_function}`, `{pair_signature}` and `{pair_code}`, filled from the pair piece the same way, its code numbered like the main code. Any other curly braces in the template SHALL stay as they are.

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
When the rule requires a quote, smartsa SHALL keep a violation only when its quote, trimmed and without a copied line-number prefix, appears word for word in the piece — for a two-file rule, in the piece the answer names, else in the other piece of the pair; the finding's file SHALL be the file of the piece that holds the quote, its line the file line holding the quote (the one the model named when several do), its column where the quote starts. When only changed lines are reported, smartsa SHALL keep a violation only when its line is a changed line; for a two-file rule this check SHALL apply only when the quote is in the main piece. These checks SHALL also run on answers taken from the result cache.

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

## ADDED Requirements

### Requirement: The answer names the piece of its quote
The answer of a two-file rule MAY hold a piece field: 1 for the main piece, 2 for the pair piece. A missing or other value SHALL be read as 1. The answer's line SHALL be a file line of that piece.

#### Scenario: A quote from the tested method
- **GIVEN** a two-file rule and a test piece with its pair
- **AND** a model answer of a violation in piece 2 with a quote from the tested method
- **WHEN** the answer is read
- **THEN** the finding is at the tested method's file and the line of the quote there

#### Scenario: No piece field
- **GIVEN** a two-file rule and a test piece with its pair
- **AND** a model answer of a violation with no piece field and a quote from the test
- **WHEN** the answer is read
- **THEN** the finding is at the test's file and the line of the quote there
