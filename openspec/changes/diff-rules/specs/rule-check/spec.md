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

## MODIFIED Requirements

### Requirement: Prompt from the template
For each piece + rule pair whose piece is not a change piece, smartsa SHALL build the prompt from the shared prompt template by replacing only the known placeholders: the rule's name, question, violation signs, allowed cases, examples, the piece's language and code, and the piece's facts of the next requirement. The examples SHALL be those of the language set that holds the piece's language. List values SHALL be written one item per line. Any other curly braces in the template SHALL stay as they are.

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
