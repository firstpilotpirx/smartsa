## MODIFIED Requirements

### Requirement: Built-in prompt template
The prompt template and the change prompt template SHALL be built into the binary. A top-level template of the same kind in the settings file SHALL replace each one, and the merged view SHALL show which of the two is used for each. Each built-in template SHALL ask the model to write its reason first and to set the verdict from that reason.

#### Scenario: The built-in prompt template is used
- **GIVEN** a settings file with no prompt template
- **WHEN** the user asks for the merged settings
- **THEN** the output shows the prompt template from the default

#### Scenario: The settings file replaces the prompt template
- **GIVEN** a settings file with its own prompt template
- **WHEN** the user asks for the merged settings
- **THEN** the output shows the prompt template from the settings file

#### Scenario: The settings file replaces the change prompt template
- **GIVEN** a settings file with its own change prompt template and no prompt template
- **WHEN** the user asks for the merged settings
- **THEN** the output shows the change prompt template from the settings file
- **AND** the output shows the prompt template from the default

#### Scenario: The built-in template asks for the reason first
- **GIVEN** a settings file with no prompt template
- **WHEN** a pair is checked
- **THEN** the model is asked for an answer whose reason comes before its verdict

#### Scenario: The built-in change prompt template asks for the reason first
- **GIVEN** a settings file with no change prompt template
- **WHEN** a change piece is checked
- **THEN** the model is asked for an answer whose reason comes before its verdict

### Requirement: Built-in pair prompt template
The pair prompt template SHALL be built into the binary. A top-level pair prompt template in the settings file SHALL replace it, and the merged view SHALL show which of the two is used. The built-in pair prompt template SHALL ask the model to write its reason first and to set the verdict from that reason.

#### Scenario: The built-in pair prompt template is used
- **GIVEN** a settings file with no pair prompt template
- **WHEN** the user asks for the merged settings
- **THEN** the output shows the pair prompt template from the default

#### Scenario: The settings file replaces the pair prompt template
- **GIVEN** a settings file with its own pair prompt template
- **WHEN** the user asks for the merged settings
- **THEN** the output shows that pair prompt template from the settings file

#### Scenario: The built-in pair prompt template asks for the reason first
- **GIVEN** a settings file with no pair prompt template
- **WHEN** a test and its tested method are checked together
- **THEN** the model is asked for an answer whose reason comes before its verdict
