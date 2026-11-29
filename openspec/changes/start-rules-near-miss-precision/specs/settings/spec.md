## MODIFIED Requirements

### Requirement: Built-in prompt template
The prompt template SHALL be built into the binary. A top-level prompt template in the settings file SHALL replace it, and the merged view SHALL show which of the two is used. The built-in template SHALL ask the model to write its reason first and to set the verdict from that reason.

#### Scenario: The built-in prompt template is used
- **GIVEN** a settings file with no prompt template
- **WHEN** the user asks for the merged settings
- **THEN** the output shows the prompt template from the default

#### Scenario: The settings file replaces the prompt template
- **GIVEN** a settings file with its own prompt template
- **WHEN** the user asks for the merged settings
- **THEN** the output shows the prompt template from the settings file

#### Scenario: The built-in template asks for the reason first
- **GIVEN** a settings file with no prompt template
- **WHEN** a pair is checked
- **THEN** the model is asked for an answer whose reason comes before its verdict
