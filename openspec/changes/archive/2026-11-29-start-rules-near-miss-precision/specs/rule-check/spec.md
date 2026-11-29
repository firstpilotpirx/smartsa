## MODIFIED Requirements

### Requirement: Examples in the prompt
Each example SHALL be written as its code, each line prefixed with its number counted from 1, followed by a sample answer in the answer format. The sample answer SHALL put the reason before the verdict: for a violation, its reason, then the violation flag, the line that holds the quote and the quote; for an allowed case, a plain no-violation answer.

#### Scenario: Examples carry sample answers
- **GIVEN** a rule with one violation example and one allowed example for Java
- **WHEN** a Java method is checked against that rule
- **THEN** the violation example is followed by an answer that reports a violation with its quote and reason
- **AND** the allowed example is followed by an answer that reports no violation

#### Scenario: The reason comes before the verdict
- **GIVEN** a rule with one violation example
- **WHEN** a pair with that example is checked
- **THEN** the example's sample answer gives its reason before it reports the violation

#### Scenario: Example lines are numbered
- **GIVEN** a violation example of three lines whose quote stands on its second line
- **WHEN** a pair with that example is checked
- **THEN** the example's lines are prefixed with the numbers 1, 2 and 3
- **AND** its sample answer names line 2
