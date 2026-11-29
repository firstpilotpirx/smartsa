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

### Requirement: Settings file location
The settings file SHALL be `smartsa.yaml` in the current folder, unless a config option or the `SMARTSA_CONFIG` variable names another path, which then replaces it; the built-in defaults SHALL always lie below the one settings file read. A missing settings file SHALL fail the run, except for help and version.

#### Scenario: Another settings file is used
- **GIVEN** a settings file at another path that sets parallel to 3
- **WHEN** the user asks for the merged settings and names that path
- **THEN** parallel is 3, from that file

#### Scenario: A named settings file replaces the one in the folder
- **GIVEN** a settings file in the folder of the run that sets the base branch to develop
- **AND** a settings file at another path that sets parallel to 3
- **WHEN** the user asks for the merged settings and names that path
- **THEN** parallel is 3, from that file
- **AND** the base branch is main, from the default

#### Scenario: A missing settings file fails
- **GIVEN** a folder with no settings file
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the missing file and the hint says how to create or name one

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
On request the command line SHALL print to the standard output every merged setting, then every field of every turned-on rule, one per line, each setting with the layer it came from and each rule field with the rule file it came from, and SHALL exit with code 0. A built-in rule file SHALL show as built-in with its file name. A multi-line text SHALL show as its line count.

#### Scenario: Each value shows its layer
- **GIVEN** a settings file that sets parallel to 4
- **AND** the base environment variable holds develop
- **WHEN** the user asks for the merged settings with the retries option set to 5
- **THEN** the output shows parallel from the settings file, base from the environment, LLM retries from the command line and cache from the default
- **AND** the run exits with code 0

#### Scenario: Each rule shows its file
- **GIVEN** a folder of rule files that holds the rule P01
- **AND** a settings file that names that folder as a rule path and turns on the rules N01 and P01
- **WHEN** the user asks for the merged settings
- **THEN** the output shows the fields of N01 from its built-in rule file
- **AND** the output shows the fields of P01 from its file in that folder
- **AND** the output shows no field of any other rule

### Requirement: Environment keys
An environment variable SHALL be named `SMARTSA_` plus the key in upper case, with `__` for one level down and no `settings.` part. A value SHALL be read as YAML. A list value SHALL replace the lower layer's list whole. Rule fields SHALL not be reachable from the environment or the generic set option: a rule's text lives only in its rule file.

#### Scenario: A list is set as YAML
- **GIVEN** a valid settings file
- **WHEN** the user asks for the merged settings with the excluded paths set to a YAML list of two globs
- **THEN** the excluded paths are those two globs, from the command line

#### Scenario: The turned-on rules come from the environment
- **GIVEN** a settings file that turns on the rule N01
- **AND** the rules environment variable holds a YAML list with the rule D01
- **WHEN** the user asks for the merged settings
- **THEN** the rule D01 is on, from the environment
- **AND** the rule N01 is off

#### Scenario: An unknown environment key fails
- **GIVEN** a valid settings file
- **AND** an environment variable with the smartsa prefix and a misspelled key
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the unknown key and the environment as its layer

#### Scenario: A rule field cannot be set from the environment
- **GIVEN** a valid settings file
- **AND** an environment variable that names the severity of the rule N01
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the unknown key and the environment as its layer

### Requirement: The settings file holds settings only
The settings file SHALL hold `settings` and MAY hold `prompt_template`, `change_prompt_template` and `pair_prompt_template`; it SHALL hold no rule bodies. An unknown key, a value of the wrong type or outside its allowed values SHALL fail the run with an error that names the key and its layer. A list of rule bodies under the top-level `rules` key, the form of earlier versions, SHALL fail the run with a hint that rules now live in rule files and are turned on by the rules setting.

#### Scenario: An unknown key fails
- **GIVEN** a settings file with a misspelled settings key
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the misspelled key and the settings file

#### Scenario: A bad value fails
- **GIVEN** a settings file whose failure level is fatal
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the bad value and lists error, warning, hint and never

#### Scenario: Rules inside the settings file fail
- **GIVEN** a settings file that holds a list of rule bodies, as earlier versions did
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the hint says that rules go into rule files and are turned on by the rules setting

#### Scenario: The example file passes the check
- **GIVEN** the project's example settings file
- **WHEN** the user starts a run with it
- **THEN** the run exits with code 0

### Requirement: Available rules
The available rules SHALL be the built-in rules of the binary and the rules of every rule path the settings name. A rule path SHALL be a folder or a file; a relative one SHALL be taken from the folder of the run. A folder SHALL be read with all its subfolders, and every file in it whose name ends in `.yaml` or `.yml` SHALL be one rule file; other files SHALL be ignored. A rule path that does not exist SHALL fail the run.

#### Scenario: A rule from a rule path folder runs
- **GIVEN** a folder of rule files with the rule P01 in a subfolder
- **AND** a settings file that names that folder as a rule path and turns on the rule P01
- **WHEN** the user asks for the merged settings
- **THEN** the rule P01 is on, from its file in that subfolder

#### Scenario: A missing rule path fails
- **GIVEN** a settings file that names a rule path that does not exist
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the missing path and its layer

### Requirement: Rule file format
A rule file SHALL hold one rule: its id and every rule field (name, severity, scope, lines, votes, quote required, report unchanged lines, callee signatures, needs message, pair, prompt, language sets), an unused one null. The scope SHALL be `method`, `change`, `class`, `class_change`, `file`, `package` or `diff`; report unchanged lines SHALL be true or false. The pair SHALL be null or `tested_code`, which needs the method scope. Each language set SHALL hold pair paths: null, or patterns only in a two-file rule. A missing or unknown field, a bad value or a language in two sets SHALL fail the run with an error naming the rule file and the field.

#### Scenario: A missing rule field fails
- **GIVEN** a rule file of the rule P01 with no severity
- **AND** a settings file that names it as a rule path
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the severity as missing and the rule file

#### Scenario: A bad rule value fails
- **GIVEN** a rule file of the rule P01 with the severity fatal
- **AND** a settings file that names it as a rule path
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the bad value and lists error, warning and hint

#### Scenario: A language in two sets fails
- **GIVEN** a rule file of the rule P01 that lists java in two language sets
- **AND** a settings file that names it as a rule path
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the rule P01 and java

#### Scenario: A two-file rule of another scope fails
- **GIVEN** a rule file of the rule P01 that pairs tested code and has the file scope
- **AND** a settings file that names it as a rule path
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the rule file, the pair field and the method scope

#### Scenario: Pair paths in a one-piece rule fail
- **GIVEN** a rule file of the rule P01 with no pair and a language set with pair paths
- **AND** a settings file that names it as a rule path
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the rule file and the pair paths field

#### Scenario: A rule file with no needs-message field fails
- **GIVEN** a rule file of the rule P01 written for an earlier version, with no needs-message field
- **AND** a settings file that names it as a rule path
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the needs-message field as missing and the rule file

#### Scenario: A rule file with no report-unchanged-lines field fails
- **GIVEN** a rule file of the rule P01 written for an earlier version, with no report-unchanged-lines field
- **AND** a settings file that names it as a rule path
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the report-unchanged-lines field as missing and the rule file

#### Scenario: The new scopes are accepted
- **GIVEN** a rule file of the rule P01 with the package scope and a rule file of the rule P02 with the class change scope
- **AND** a settings file that names both as rule paths and turns them on
- **WHEN** the user prints the merged settings
- **THEN** the run exits with code 0

### Requirement: Rule id form
A rule id SHALL be one or more capital letters followed by two or more digits, and SHALL equal the rule file's name without its extension. An id that breaks the form or differs from the file name SHALL fail the run with an error that names the file and the id.

#### Scenario: An id that differs from the file name fails
- **GIVEN** a rule file named for the rule P01 that holds the id P02
- **AND** a settings file that names it as a rule path
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the file and both ids

### Requirement: One id, one rule file
Every available rule SHALL have its own id. When two rule files hold the same id — a built-in one and an external one, or two external ones — the run SHALL fail with exit code 2 and an error that names the id and both files.

#### Scenario: An external rule with a built-in id fails
- **GIVEN** a folder of rule files with its own rule N01
- **AND** a settings file that names that folder as a rule path
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the id N01, the built-in rule file and the external one

#### Scenario: Two external rules with one id fail
- **GIVEN** two folders of rule files that each hold the rule P01
- **AND** a settings file that names both folders as rule paths
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names the id P01 and both files

### Requirement: Turning rules on
No rule SHALL be on unless the rules setting turns it on. Each entry of the rules setting SHALL be a full id, which turns on that rule, or a prefix, which turns on every available rule whose id starts with it. An entry that matches no available rule SHALL fail the run with exit code 2 and an error that names the entry and lists the available ids.

#### Scenario: A built-in rule is turned on by its id
- **GIVEN** a settings file that turns on the rule N01 and names no rule path
- **WHEN** the user asks for the merged settings
- **THEN** the rule N01 is on, from its built-in rule file
- **AND** no other rule is on

#### Scenario: A prefix turns on a group
- **GIVEN** a folder of rule files with the rules P01 and P02
- **AND** a settings file that names that folder as a rule path and turns on the prefix P
- **WHEN** the user asks for the merged settings
- **THEN** the rules P01 and P02 are on
- **AND** no built-in rule is on

#### Scenario: An unknown entry fails
- **GIVEN** a settings file that turns on the rule X99
- **WHEN** the user starts a run
- **THEN** the run fails with exit code 2
- **AND** the error output names X99 and lists the available ids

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
