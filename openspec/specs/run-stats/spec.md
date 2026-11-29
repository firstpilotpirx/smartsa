# run-stats Specification

## Purpose
What a check run keeps of each piece and rule it considered, so the rules' detectors can later be tuned from many runs' data.

## Requirements

### Requirement: A record per fitting piece and rule
A check run SHALL keep one stats record for each piece and each turned-on rule whose scope is the piece's scope and one of whose language sets holds the piece's language. A dry run SHALL keep no record.

#### Scenario: A check run keeps a record per fitting pair
- **GIVEN** a git repository whose last commit changes the Go methods GetUser and SaveUser
- **AND** a method rule P01 for Go whose name regex matches names that start with Get
- **AND** a method rule P02 for Python
- **AND** a stub model server
- **WHEN** smartsa checks the last commit
- **THEN** the stats file holds two records, both of the rule P01, one for GetUser and one for SaveUser
- **AND** it holds no record of the rule P02

#### Scenario: A dry run keeps no record
- **GIVEN** a git repository whose last commit changes a Go method that a turned-on rule fits
- **WHEN** the user asks for a dry run of the last commit
- **THEN** no stats file is written

### Requirement: What a record holds
A record SHALL hold the run's start time in UTC, the smartsa version, the commit at the top of the checked change or null, the mode and the model; the piece's file, name, scope, language and line range; the rule id; the detector result; the model's answer; whether the answer came from the cache; and the call time in milliseconds or null.

#### Scenario: An asked pair records the answer
- **GIVEN** a git repository whose last commit changes the Go method GetUser of lines 3 to 9
- **AND** a method rule P01 for Go that fits it
- **AND** a stub model server that reports a violation
- **WHEN** smartsa checks the last commit
- **THEN** the record of GetUser and P01 holds the file, the name GetUser, the scope method, the language go and the lines 3-9
- **AND** it holds the result asked, the answer violation, not cached, and a call time

### Requirement: The detector result
The detector result SHALL be `asked` when every detector of the rule fit passes; otherwise it SHALL name the first detector that turned the rule away, in this order: `message`, `paths`, `size`, `name_regex`, `body_regex`, `skip_if_regex`. A two-file pair with no pair piece SHALL have the result `no_pair`. A record that was not asked SHALL hold no answer and no call time.

#### Scenario: The name regex turns a rule away
- **GIVEN** a git repository whose last commit changes the Go method SaveUser
- **AND** a method rule P01 for Go whose name regex matches names that start with Get
- **WHEN** smartsa checks the last commit
- **THEN** the record of SaveUser and P01 holds the result name_regex, no answer and no call time

#### Scenario: The skip regex turns a rule away
- **GIVEN** a git repository whose last commit changes a Go method that holds sync.Once
- **AND** a method rule P01 for Go whose skip regex matches sync.Once
- **WHEN** smartsa checks the last commit
- **THEN** the record of that method and P01 holds the result skip_if_regex

### Requirement: The model's answer
The answer SHALL be `violation` or `ok` as the run read it after the vote, or `failed` when the pair stayed unchecked. A cached answer SHALL be recorded as cached, with no call time.

#### Scenario: A failed call is recorded as failed
- **GIVEN** a git repository whose last commit changes a Go method that a turned-on rule fits
- **AND** a stub model server that answers every call with an error
- **WHEN** smartsa checks the last commit
- **THEN** the record of that pair holds the result asked and the answer failed

#### Scenario: A cached answer is recorded as cached
- **GIVEN** a pair checked once and kept in the cache
- **WHEN** smartsa runs again on the same change
- **THEN** the second run's record of that pair holds the answer of the first, cached, and no call time

### Requirement: The stats file
Records SHALL be appended, one JSON object per line, to the file of the run's month, `YYYY-MM.jsonl`, in the stats folder; the folder SHALL be the stats folder setting, by default `.smartsa/stats` under the folder of the run, and SHALL be created when missing. Records of earlier runs SHALL stay.

#### Scenario: Two runs append to one file
- **GIVEN** a git repository whose last commit changes a Go method that a turned-on rule fits
- **AND** a stub model server
- **WHEN** smartsa checks the last commit twice with the cache turned off
- **THEN** the stats file of the month holds two records, one per run
- **AND** each line of the file is one JSON object

### Requirement: Turning the stats off
The stats setting SHALL be on by default; with it off, or with the no-stats option, a run SHALL write no stats file. Both settings SHALL take the four settings layers.

#### Scenario: The no-stats option writes nothing
- **GIVEN** a git repository whose last commit changes a Go method that a turned-on rule fits
- **AND** a stub model server
- **WHEN** smartsa checks the last commit with the no-stats option
- **THEN** no stats file is written

#### Scenario: Another stats folder is used
- **GIVEN** a settings file whose stats folder is build/stats
- **WHEN** smartsa checks a change with one fitting pair
- **THEN** the record is in the month's file under build/stats

### Requirement: A stats file that cannot be written
When the stats file cannot be written, smartsa SHALL write one warning to the error stream that names the file and SHALL keep the report and the exit code of the run.

#### Scenario: A blocked stats folder warns
- **GIVEN** a stats folder setting that names an existing plain file
- **AND** a change with one pair that the stub model reports as a violation
- **WHEN** smartsa checks the change
- **THEN** the error stream holds one warning that names the stats file
- **AND** the report lists the finding and the run exits with code 1
