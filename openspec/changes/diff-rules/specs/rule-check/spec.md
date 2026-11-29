## ADDED Requirements

### Requirement: Prompt for a change piece
For a change piece, smartsa SHALL build the prompt from the change prompt template, in place of the shared one, by replacing the shared placeholders and three more: the code before the change, the code after it and the commit message. The code after the change SHALL also fill the code placeholder and SHALL be written as the code of any other piece; the code before SHALL be written the same way, with the line numbers of the old file. A piece with no commit message SHALL get an empty message.

#### Scenario: The change placeholders are filled
- **GIVEN** a change template that names the code before, the code after and the commit message
- **AND** a change piece of a Go method with a commit message
- **WHEN** the piece is checked against a change rule
- **THEN** the model receives the method's code before the change, its code after it and the commit message
- **AND** it does not receive the text of the shared prompt template

#### Scenario: Other pieces keep the shared template
- **GIVEN** a change template and a shared template with different texts
- **WHEN** a method piece is checked against a method rule
- **THEN** the model receives the text of the shared template

### Requirement: The answer quotes the code after the change
For a change piece, the quote and changed-line check SHALL look only in the code after the change: a violation whose quote appears only in the code before the change SHALL be dropped.

#### Scenario: A quote from the old code is dropped
- **GIVEN** a change piece whose removed line is not in the code after the change
- **AND** a rule that requires a quote and a model that quotes that removed line
- **WHEN** the pair is checked
- **THEN** no finding is reported
