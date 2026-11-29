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

  Rule: Turning rules on

    Scenario: A built-in rule is turned on by its id
      Given a settings file that turns on the rule N01 and names no rule path
      When the user asks for the merged settings
      Then the rule N01 is on, from its built-in rule file
      And no other rule is on

  Rule: Built-in prompt template

    Scenario: The built-in prompt template is used
      Given a settings file with no prompt template
      When the user asks for the merged settings
      Then the output shows the prompt template from the default

    Scenario: The settings file replaces the prompt template
      Given a settings file with its own prompt template
      When the user asks for the merged settings
      Then the output shows the prompt template from the settings file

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
