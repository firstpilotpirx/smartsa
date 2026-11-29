## MODIFIED Requirements

### Requirement: Each rule reaches its pieces
With the example settings file, each built-in code start rule's language set SHALL select, in each of the five languages, both the planted piece and the near miss of that rule, so the model is asked about each of them with that rule and the code language of that piece. C06 SHALL need repeated lines in every language; C01 SHALL need the node kind call_with_two_names in every language; L01 SHALL need the node kind throw in Java, TypeScript and Python.

#### Scenario: Each language's samples reach the model with their rules
- **GIVEN** a git repository holding the sample code of one of the five languages, with one planted violation and one near miss for each of the ten code start rules
- **AND** the example settings file
- **AND** a stub model server
- **WHEN** smartsa checks every file
- **THEN** the model server was asked about each planted piece and each near miss with its rule and its language

#### Scenario: The Java samples need at most 40 calls
- **GIVEN** a git repository holding the Java sample code of the start rules
- **AND** the example settings file
- **WHEN** the user asks for a dry run of every file
- **THEN** the summary line reads at most 40 model calls
