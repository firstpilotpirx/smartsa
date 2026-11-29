@run_stats @slice
Feature: Run stats on the command line

  Rule: A record per fitting piece and rule

    Scenario: A dry run keeps no record
      Given a git repository whose last commit changes a Go method that a turned-on rule fits
      When the user asks for a dry run of the last commit
      Then no stats file is written

  Rule: The detector result

    Scenario: The name regex turns a rule away
      Given a git repository whose last commit changes the Go method SaveUser
      And a method rule P01 for Go whose name regex matches names that start with Get
      When smartsa checks the last commit
      Then the record of SaveUser and P01 holds the result name_regex, no answer and no call time

  Rule: The model's answer

    Scenario: A failed call is recorded as failed
      Given a git repository whose last commit changes a Go method that a turned-on rule fits
      And a stub model server that answers every call with an error
      When smartsa checks the last commit
      Then the record of that pair holds the result asked and the answer failed

  Rule: The stats file

    Scenario: Two runs append to one file
      Given a git repository whose last commit changes a Go method that a turned-on rule fits
      And a stub model server
      When smartsa checks the last commit twice with the cache turned off
      Then the stats file of the month holds two records, one per run
      And each line of the file is one whole record

  Rule: Turning the stats off

    Scenario: Another stats folder is used
      Given a settings file whose stats folder is build/stats
      When smartsa checks a change with one fitting pair
      Then the record is in the month's file under build/stats

  Rule: A stats file that cannot be written

    Scenario: A blocked stats folder warns
      Given a stats folder setting that names an existing plain file
      And a change with one pair that the stub model reports as a violation
      When smartsa checks the change
      Then the error stream holds one warning that names the stats file
      And the report lists the finding and the run exits with code 1
