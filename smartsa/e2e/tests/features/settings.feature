@settings @e2e
Feature: The smartsa settings

  Rule: Four settings layers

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

  Rule: The settings file holds settings only

    Scenario: The example file passes the check
      Given the project's example settings file
      When the user starts a run with it
      Then the run exits with code 0

  Rule: The API key comes only from the environment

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

  Rule: Turning rules on

    Scenario: A built-in rule is turned on by its id
      Given a settings file that turns on the rule N01 and names no rule path
      When the user asks for the merged settings
      Then the rule N01 is on, from its built-in rule file
      And no other rule is on
