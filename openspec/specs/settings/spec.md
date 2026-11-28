# settings Specification

## Purpose
How smartsa gets its settings and rules: four layers merged key by key, the format of the project's settings file and how a broken value is reported.

## Requirements

### Requirement: Four settings layers
Every setting SHALL come from four layers, lowest first: a built-in default, the project's settings file, an environment variable, a command-line option. A higher layer SHALL replace the value of a lower one key by key; the keys it does not set SHALL keep their lower-layer value.

#### Scenario: The file beats the default
- **GIVEN** a settings file that sets parallel to 4
- **WHEN** the user asks for the merged settings
- **THEN** parallel is 4, from the settings file
- **AND** the LLM retries are 2, from the default

#### Scenario: The environment beats the file
- **GIVEN** a settings file that sets the model to model-a
- **AND** the model environment variable holds model-b
- **WHEN** the user asks for the merged settings
- **THEN** the model is model-b, from the environment

#### Scenario: A named option beats the environment
- **GIVEN** a settings file that sets the model to model-a
- **AND** the model environment variable holds model-b
- **WHEN** the user asks for the merged settings with the model option set to model-c
- **THEN** the model is model-c, from the command line

#### Scenario: A generic set option reaches any key
- **GIVEN** a settings file that sets the upper line limit to 120
- **WHEN** the user asks for the merged settings with a generic set option for the upper line limit of 80
- **THEN** the upper line limit is 80, from the command line
- **AND** the lower line limit keeps its file value

### Requirement: Environment and set keys
An environment variable SHALL be named `SMARTSA_` plus the key in upper case, with `__` for one level down and no `settings.` part. A rule SHALL be found by its id in an environment variable and in the generic set option. A value SHALL be read as YAML.

#### Scenario: A rule is changed by its id
- **GIVEN** a settings file with the rules N01 and D01, both enabled
- **AND** the environment variable for the enabled field of rule N01 holds false
- **WHEN** the user asks for the merged settings
- **THEN** rule N01 is disabled, from the environment
- **AND** rule D01 stays enabled, from the settings file

#### Scenario: A list is set as YAML
- **GIVEN** a valid settings file
- **WHEN** the user asks for the merged settings with the excluded paths set to a YAML list of two globs
- **THEN** the excluded paths are those two globs, from the command line

#### Scenario: An unknown environment key fails
- **GIVEN** a valid settings file
- **AND** an environment variable with the smartsa prefix and a misspelled key
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the unknown key and the environment as its layer

### Requirement: Settings file location
The settings file SHALL be `smartsa.yaml` in the current folder, unless a config option or the `SMARTSA_CONFIG` variable names another path. A missing settings file SHALL fail the run, except for help and version.

#### Scenario: Another settings file is used
- **GIVEN** a settings file at another path that sets parallel to 3
- **WHEN** the user asks for the merged settings and names that path
- **THEN** parallel is 3, from that file

#### Scenario: A missing settings file fails
- **GIVEN** a folder with no settings file
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the missing file and the hint says how to create or name one

### Requirement: Settings file check
The settings file SHALL hold `settings`, `prompt_template` and `rules`; every rule SHALL hold every rule field, an unused one set to null. An unknown key, a missing field, a value of the wrong type or outside its allowed values, a duplicate rule id, or a language in two language sets of one rule SHALL fail the run with an error that names the key and its layer.

#### Scenario: An unknown key fails
- **GIVEN** a settings file with a misspelled settings key
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the misspelled key and the settings file

#### Scenario: A missing rule field fails
- **GIVEN** a settings file whose rule N01 has no severity
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the severity of rule N01 as missing

#### Scenario: A bad value fails
- **GIVEN** a settings file whose rule N01 has the severity fatal
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the bad value and lists error, warning and hint

#### Scenario: A language in two sets fails
- **GIVEN** a settings file whose rule N01 lists java in two language sets
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names rule N01 and java

#### Scenario: A duplicate rule id fails
- **GIVEN** a settings file with two rules of the id N01
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the id N01

#### Scenario: The example file passes the check
- **GIVEN** the project's example settings file
- **WHEN** the user starts a run with it
- **THEN** the run exits with code 0

### Requirement: The API key comes only from the environment
The LLM API key SHALL be read only from the environment variable that the setting `llm_api_key_env` names. A key in the settings file SHALL fail the run; no command-line option SHALL take a key. The key's value SHALL never be printed.

#### Scenario: A key in the file fails
- **GIVEN** a settings file that holds an API key
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the hint says to put the key in an environment variable

#### Scenario: The key value is never shown
- **GIVEN** a valid settings file
- **AND** the API key environment variable holds a key
- **WHEN** the user asks for the merged settings
- **THEN** the output says the key is set and names its environment variable
- **AND** the output does not hold the key's value

### Requirement: Merged settings view
On request the command line SHALL print to the standard output every merged setting and every rule value, one per line, each with the layer it came from, and SHALL exit with code 0. A multi-line text SHALL show as its line count.

#### Scenario: Each value shows its layer
- **GIVEN** a settings file that sets parallel to 4
- **AND** the base environment variable holds develop
- **WHEN** the user asks for the merged settings with the retries option set to 5
- **THEN** the output shows parallel from the settings file, base from the environment, LLM retries from the command line and cache from the default
- **AND** the run exits with code 0
