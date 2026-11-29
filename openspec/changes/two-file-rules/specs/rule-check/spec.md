## ADDED Requirements

### Requirement: Prompt of a two-file rule
A pair of a two-file rule SHALL be asked with the pair prompt template, not the prompt template. The pair prompt template SHALL take every placeholder of the prompt template, filled from the main piece, and the pair placeholders `{pair_path}`, `{pair_lines}`, `{pair_function}`, `{pair_signature}` and `{pair_code}`, filled from the pair piece the same way; the pair code SHALL carry its file line numbers like the main code.

#### Scenario: Both pieces are in the prompt
- **GIVEN** a two-file rule and a test piece with its tested method as its pair
- **WHEN** the prompt is built
- **THEN** the prompt holds the test's path, lines and numbered code
- **AND** the prompt holds the tested method's path, lines, name, signature and numbered code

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

### Requirement: Quote check over both pieces
For a two-file rule that requires a quote, the quote SHALL be searched in the piece the answer names, then in the other piece; the finding SHALL take the file, line and column of the piece where the quote is found, and SHALL be dropped when neither piece holds it. The changed-line check SHALL apply only when the quote is in the main piece.

#### Scenario: A quote in the other piece is kept
- **GIVEN** a two-file rule that requires a quote, and a test piece with its pair
- **AND** a model answer that names piece 1 but quotes a line of the tested method
- **WHEN** the answer is checked
- **THEN** the finding is kept at the tested method's file and the line of the quote

#### Scenario: A made-up quote is dropped
- **GIVEN** a two-file rule that requires a quote, and a test piece with its pair
- **AND** a model answer whose quote is in neither piece
- **WHEN** the answer is checked
- **THEN** no finding is made
