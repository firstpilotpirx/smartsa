@settings @component
Feature: Settings
  How smartsa gets its settings and rules: four layers merged key by key,
  the format of the project's settings file and how a broken value is reported.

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

  Rule: Environment and set keys

    Scenario: A rule is changed by its id
      Given a settings file with the rules N01 and D01, both enabled
      And the environment variable for the enabled field of rule N01 holds false
      When the user asks for the merged settings
      Then rule N01 is disabled, from the environment
      And rule D01 stays enabled, from the settings file

    Scenario: A list is set as YAML
      Given a valid settings file
      When the user asks for the merged settings with the excluded paths set to a YAML list of two globs
      Then the excluded paths are those two globs, from the command line

    Scenario: An unknown environment key fails
      Given a valid settings file
      And an environment variable with the smartsa prefix and a misspelled key
      When the user starts a run
      Then the run fails with exit code 2
      And the error output names the unknown key and the environment as its layer

  Rule: Settings file location

    Scenario: Another settings file is used
      Given a settings file at another path that sets parallel to 3
      When the user asks for the merged settings and names that path
      Then parallel is 3, from that file

    Scenario: A missing settings file fails
      Given a folder with no settings file
      When the user starts a run
      Then the run fails with exit code 2
      And the error output names the missing file and the hint says how to create or name one

  Rule: Settings file check

    Scenario: An unknown key fails
      Given a settings file with a misspelled settings key
      When the user starts a run
      Then the run fails with exit code 2
      And the error output names the misspelled key and the settings file

    Scenario: A missing rule field fails
      Given a settings file whose rule N01 has no severity
      When the user starts a run
      Then the run fails with exit code 2
      And the error output names the severity of rule N01 as missing

    Scenario: A bad value fails
      Given a settings file whose rule N01 has the severity fatal
      When the user starts a run
      Then the run fails with exit code 2
      And the error output names the bad value and lists error, warning and hint

    Scenario: A language in two sets fails
      Given a settings file whose rule N01 lists java in two language sets
      When the user starts a run
      Then the run fails with exit code 2
      And the error output names rule N01 and java

    Scenario: A duplicate rule id fails
      Given a settings file with two rules of the id N01
      When the user starts a run
      Then the run fails with exit code 2
      And the error output names the id N01

    Scenario: The example file passes the check
      Given the project's example settings file
      When the user starts a run with it
      Then the run exits with code 0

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
