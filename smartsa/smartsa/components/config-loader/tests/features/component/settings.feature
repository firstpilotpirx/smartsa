@settings @component
Feature: Settings
  How smartsa gets its settings: four layers merged key by key, a settings
  file that holds settings only, the built-in rules and prompt template and
  how a broken value is reported.

  Rule: Four settings layers

    Scenario: The file beats the default
      Given a settings file that sets parallel to 4
      When the user asks for the merged settings
      Then parallel is 4, from the settings file
      And the LLM retries are 2, from the default

    Scenario: The environment beats the file
      Given a settings file that sets the model to model-a
      And the model environment variable holds model-b
      When the user asks for the merged settings
      Then the model is model-b, from the environment

    Scenario: A named option beats the environment
      Given a settings file that sets the model to model-a
      And the model environment variable holds model-b
      When the user asks for the merged settings with the model option set to model-c
      Then the model is model-c, from the command line

    Scenario: A generic set option reaches any key
      Given a settings file that sets the upper line limit to 120
      When the user asks for the merged settings with a generic set option for the upper line limit of 80
      Then the upper line limit is 80, from the command line
      And the lower line limit keeps its file value

  Rule: Environment keys

    Scenario: A list is set as YAML
      Given a valid settings file
      When the user asks for the merged settings with the excluded paths set to a YAML list of two globs
      Then the excluded paths are those two globs, from the command line

    Scenario: The turned-on rules come from the environment
      Given a settings file that turns on the rule N01
      And the rules environment variable holds a YAML list with the rule D01
      When the user asks for the merged settings
      Then the rule D01 is on, from the environment
      And the rule N01 is off

    Scenario: An unknown environment key fails
      Given a valid settings file
      And an environment variable with the smartsa prefix and a misspelled key
      When the user starts a run
      Then the run fails with exit code 2
      And the error output names the unknown key and the environment as its layer

    Scenario: A rule field cannot be set from the environment
      Given a valid settings file
      And an environment variable that names the severity of the rule N01
      When the user starts a run
      Then the run fails with exit code 2
      And the error output names the unknown key and the environment as its layer

  Rule: Settings file location

    Scenario: Another settings file is used
      Given a settings file at another path that sets parallel to 3
      When the user asks for the merged settings and names that path
      Then parallel is 3, from that file

    Scenario: A named settings file replaces the one in the folder
      Given a settings file in the folder of the run that sets the base branch to develop
      And a settings file at another path that sets parallel to 3
      When the user asks for the merged settings and names that path
      Then parallel is 3, from that file
      And the base branch is main, from the default

    Scenario: A missing settings file fails
      Given a folder with no settings file
      When the user starts a run
      Then the run fails with exit code 2
      And the error output names the missing file and the hint says how to create or name one

  Rule: The settings file holds settings only

    Scenario: An unknown key fails
      Given a settings file with a misspelled settings key
      When the user starts a run
      Then the run fails with exit code 2
      And the error output names the misspelled key and the settings file

    Scenario: A bad value fails
      Given a settings file whose failure level is fatal
      When the user starts a run
      Then the run fails with exit code 2
      And the error output names the bad value and lists error, warning, hint and never

    Scenario: Rules inside the settings file fail
      Given a settings file that holds a list of rule bodies, as earlier versions did
      When the user starts a run
      Then the run fails with exit code 2
      And the hint says that rules go into rule files and are turned on by the rules setting

    Scenario: The example file passes the check
      Given the project's example settings file
      When the user starts a run with it
      Then the run exits with code 0

  Rule: Available rules

    Scenario: A rule from a rule path folder runs
      Given a folder of rule files with the rule P01 in a subfolder
      And a settings file that names that folder as a rule path and turns on the rule P01
      When the user asks for the merged settings
      Then the rule P01 is on, from its file in that subfolder

    Scenario: A missing rule path fails
      Given a settings file that names a rule path that does not exist
      When the user starts a run
      Then the run fails with exit code 2
      And the error output names the missing path and its layer

  Rule: Rule file format

    Scenario: A missing rule field fails
      Given a rule file of the rule P01 with no severity
      And a settings file that names it as a rule path
      When the user starts a run
      Then the run fails with exit code 2
      And the error output names the severity as missing and the rule file

    Scenario: A bad rule value fails
      Given a rule file of the rule P01 with the severity fatal
      And a settings file that names it as a rule path
      When the user starts a run
      Then the run fails with exit code 2
      And the error output names the bad value and lists error, warning and hint

    Scenario: A language in two sets fails
      Given a rule file of the rule P01 that lists java in two language sets
      And a settings file that names it as a rule path
      When the user starts a run
      Then the run fails with exit code 2
      And the error output names the rule P01 and java

    Scenario: A two-file rule of another scope fails
      Given a rule file of the rule P01 that pairs tested code and has the file scope
      And a settings file that names it as a rule path
      When the user starts a run
      Then the run fails with exit code 2
      And the error output names the rule file, the pair field and the method scope

    Scenario: Pair paths in a one-piece rule fail
      Given a rule file of the rule P01 with no pair and a language set with pair paths
      And a settings file that names it as a rule path
      When the user starts a run
      Then the run fails with exit code 2
      And the error output names the rule file and the pair paths field

    Scenario: A rule file with no needs-message field fails
      Given a rule file of the rule P01 written for an earlier version, with no needs-message field
      And a settings file that names it as a rule path
      When the user starts a run
      Then the run fails with exit code 2
      And the error output names the needs-message field as missing and the rule file

    Scenario: A rule file with no report-unchanged-lines field fails
      Given a rule file of the rule P01 written for an earlier version, with no report-unchanged-lines field
      And a settings file that names it as a rule path
      When the user starts a run
      Then the run fails with exit code 2
      And the error output names the report-unchanged-lines field as missing and the rule file

    Scenario: The new scopes are accepted
      Given a rule file of the rule P01 with the package scope and a rule file of the rule P02 with the class change scope
      And a settings file that names both as rule paths and turns them on
      When the user asks for the merged settings
      Then the run exits with code 0

  Rule: Rule id form

    Scenario: An id that differs from the file name fails
      Given a rule file named for the rule P01 that holds the id P02
      And a settings file that names it as a rule path
      When the user starts a run
      Then the run fails with exit code 2
      And the error output names the file and both ids

  Rule: One id, one rule file

    Scenario: An external rule with a built-in id fails
      Given a folder of rule files with its own rule N01
      And a settings file that names that folder as a rule path
      When the user starts a run
      Then the run fails with exit code 2
      And the error output names the id N01, the built-in rule file and the external one

    Scenario: Two external rules with one id fail
      Given two folders of rule files that each hold the rule P01
      And a settings file that names both folders as rule paths
      When the user starts a run
      Then the run fails with exit code 2
      And the error output names the id P01 and both files

  Rule: Turning rules on

    Scenario: A built-in rule is turned on by its id
      Given a settings file that turns on the rule N01 and names no rule path
      When the user asks for the merged settings
      Then the rule N01 is on, from its built-in rule file
      And no other rule is on

    Scenario: A prefix turns on a group
      Given a folder of rule files with the rules Q01 and Q02
      And a settings file that names that folder as a rule path and turns on the prefix Q
      When the user asks for the merged settings
      Then the rules Q01 and Q02 are on
      And no built-in rule is on

    Scenario: An unknown entry fails
      Given a settings file that turns on the rule X99
      When the user starts a run
      Then the run fails with exit code 2
      And the error output names X99 and lists the available ids

  Rule: Built-in prompt template

    Scenario: The built-in prompt template is used
      Given a settings file with no prompt template
      When the user asks for the merged settings
      Then the output shows the prompt template from the default

    Scenario: The settings file replaces the prompt template
      Given a settings file with its own prompt template
      When the user asks for the merged settings
      Then the output shows the prompt template from the settings file

    Scenario: The settings file replaces the change prompt template
      Given a settings file with its own change prompt template and no prompt template
      When the user asks for the merged settings
      Then the output shows the change prompt template from the settings file
      And the output shows the prompt template from the default

  Rule: Built-in pair prompt template

    Scenario: The built-in pair prompt template is used
      Given a settings file with no pair prompt template
      When the user asks for the merged settings
      Then the output shows the pair prompt template from the default

    Scenario: The settings file replaces the pair prompt template
      Given a settings file with its own pair prompt template
      When the user asks for the merged settings
      Then the output shows that pair prompt template from the settings file

  Rule: The API key comes only from the environment

    Scenario: A key in the file fails
      Given a settings file that holds an API key
      When the user starts a run
      Then the run fails with exit code 2
      And the hint says to put the key in an environment variable

    Scenario: The key value is never shown
      Given a valid settings file
      And the API key environment variable holds a key
      When the user asks for the merged settings
      Then the output says the key is set and names its environment variable
      And the output does not hold the key's value

  Rule: Merged settings view

    Scenario: Each value shows its layer
      Given a settings file that sets parallel to 4
      And the base environment variable holds develop
      When the user asks for the merged settings with the retries option set to 5
      Then the output shows parallel from the settings file, base from the environment, LLM retries from the command line and cache from the default
      And the run exits with code 0

    Scenario: Each rule shows its file
      Given a folder of rule files that holds the rule P01
      And a settings file that names that folder as a rule path and turns on the rules N01 and P01
      When the user asks for the merged settings
      Then the output shows the fields of N01 from its built-in rule file
      And the output shows the fields of P01 from its file in that folder
      And the output shows no field of any other rule
