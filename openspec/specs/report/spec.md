# report Specification

## Purpose
How smartsa shows the result of a check: the text report a developer reads in the terminal or a CI log, the progress shown while the model is asked, and the exit code CI reads to pass or fail the run.

## Requirements

### Requirement: Findings grouped by file
The text report SHALL start with a header line: the name and version, the check mode, and the counts of files, pieces and rules, and the model. It SHALL then list the findings grouped by file, files in path order, each file after a blank line; within a file, findings in line and column order. Each finding SHALL show its line:column, its severity, the rule id and name, the quoted code and the reason.

#### Scenario: Findings in two files
- **GIVEN** a finished check with two findings in one file and one finding in another file
- **WHEN** the report is written
- **THEN** the report starts with a header line naming smartsa, its version, the mode, the file, piece and rule counts and the model
- **AND** each file path appears once, followed by its findings in line order
- **AND** each finding shows its line and column, its severity, its rule id and name, its quote and its reason

#### Scenario: Positions are aligned
- **GIVEN** a finished check with a finding at line 7 of one file and a finding at line 142 of another file
- **WHEN** the report is written
- **THEN** the severities of both findings start in the same column

### Requirement: The place of a finding
The first line of each finding SHALL end with the place it stands in. The place SHALL be the package, class and function joined by the language's separator (`::` for Rust, `.` else), without missing parts and, for TypeScript, without the package; with no part, no place.

#### Scenario: A finding shows its place
- **GIVEN** a finished check with a finding in the Java method total of the class Order in the package com.acme.billing
- **AND** a finding in the Rust method total of the type Order in the module billing::order
- **WHEN** the report is written
- **THEN** the Java finding shows the place com.acme.billing.Order.total
- **AND** the Rust finding shows the place billing::order::Order::total

#### Scenario: A file finding shows its package only
- **GIVEN** a finished check with a finding in a Java file piece of the package com.acme.billing
- **WHEN** the report is written
- **THEN** the finding shows the place com.acme.billing

### Requirement: Summary and exit line
The report SHALL end with a separator line, then a summary line with the counts of errors, warnings and hints, the counts of files with findings and model calls, the count of cache hits and of unchecked pairs when there are any, and the run time; then one line with the exit code and why.

#### Scenario: Summary counts every kind
- **GIVEN** a finished check with one error, two warnings and no hint, 40 model calls, 12 cache hits and 3 unchecked pairs, lasting 125 seconds
- **WHEN** the report is written
- **THEN** after a separator line the summary shows 1 error, 2 warnings, 0 hints, 40 calls, 12 cache hits, 3 unchecked and the time 2m05s
- **AND** the last line gives the exit code and the failure level that set it

#### Scenario: Nothing cached and nothing unchecked
- **GIVEN** a finished check with no cache hit and no unchecked pair
- **WHEN** the report is written
- **THEN** the summary does not mention cache hits or unchecked pairs

### Requirement: Report with no findings
When a check finds nothing, the report SHALL show the header line and one line saying that no findings were found in the given number of pieces, then the summary.

#### Scenario: A clean check
- **GIVEN** a finished check of 34 pieces with no finding
- **WHEN** the report is written
- **THEN** the report shows a line saying no findings in 34 pieces
- **AND** the exit line gives exit code 0

### Requirement: Colour only on a terminal
The report SHALL be coloured only when the standard output is a terminal and colour is not turned off. The colour setting `always` SHALL force colour; `never`, the no-colour option, a non-empty `NO_COLOR` variable or a dumb terminal SHALL turn it off. Without colour the severity symbols SHALL become `[error]`, `[warn]` and `[hint]`, and the no-findings mark SHALL become `[ok]`.

#### Scenario: A terminal gets colour and symbols
- **GIVEN** a finished check with one error, one warning and one hint
- **WHEN** the report is written to a terminal
- **THEN** the report holds colour codes
- **AND** the severities show as the symbols for error, warning and hint

#### Scenario: A file gets plain text
- **GIVEN** a finished check with one error, one warning and one hint
- **WHEN** the report is written to a file
- **THEN** the report holds no colour codes
- **AND** the severities show as [error], [warn] and [hint]

#### Scenario: The no-colour variable wins over a terminal
- **GIVEN** a finished check with one error and a non-empty no-colour environment variable
- **WHEN** the report is written to a terminal
- **THEN** the report holds no colour codes

#### Scenario: Colour can be forced
- **GIVEN** a finished check with one error and the colour setting always
- **WHEN** the report is written to a file
- **THEN** the report holds colour codes

### Requirement: Progress on the error stream
While the model is asked, smartsa SHALL show a progress bar on the error stream with the done and total counts, the current rule and file and the time left, only when the error stream is a terminal; it SHALL clear the bar when the checks end. Progress SHALL never go to the standard output.

#### Scenario: Progress on a terminal
- **GIVEN** a check of 200 pairs with 128 done and the error stream a terminal
- **WHEN** a pair finishes
- **THEN** the error stream shows 128 of 200, the current rule and file and the time left
- **AND** the standard output holds no progress

#### Scenario: No progress in a pipe
- **GIVEN** a check of 200 pairs and the error stream sent to a file
- **WHEN** every pair finishes
- **THEN** the error stream holds no progress

### Requirement: Quiet and verbose output
In quiet mode the report SHALL hold only the summary line. In verbose mode the report SHALL also list, before the separator, each model call with its rule, file and line, its time, and whether it came from the cache.

#### Scenario: Quiet prints the summary only
- **GIVEN** a finished check with two findings
- **WHEN** the report is written in quiet mode
- **THEN** the report is one line: the summary

#### Scenario: Verbose lists the calls
- **GIVEN** a finished check with one model call of 1.2 seconds and one cache hit
- **WHEN** the report is written in verbose mode
- **THEN** before the separator the report lists both calls with their rule, file and line
- **AND** the first shows 1.2s and the second shows that it came from the cache

### Requirement: Exit code by failure level
The run SHALL exit with code 1 when at least one finding is at or above the failure level and with code 0 otherwise. The levels order as hint below warning below error; the level `never` SHALL never give code 1. The default level is error.

#### Scenario: A warning fails at level warning
- **GIVEN** a finished check with one warning and the failure level warning
- **WHEN** the exit code is decided
- **THEN** the exit code is 1

#### Scenario: A warning passes at level error
- **GIVEN** a finished check with one warning and the failure level error
- **WHEN** the exit code is decided
- **THEN** the exit code is 0

#### Scenario: A hint fails at level hint
- **GIVEN** a finished check with one hint and the failure level hint
- **WHEN** the exit code is decided
- **THEN** the exit code is 1

#### Scenario: Level never always passes
- **GIVEN** a finished check with one error and the failure level never
- **WHEN** the exit code is decided
- **THEN** the exit code is 0

### Requirement: A two-file finding shows its pair
A finding of a two-file rule SHALL show, after its reason, one more line with the path, first line and name of the other piece of its pair: the tested method for a finding in the test, the test for a finding in the tested method.

#### Scenario: A finding in the test shows the tested method
- **GIVEN** a finished check with a finding of a two-file rule in a test, paired with a tested method
- **WHEN** the report is written
- **THEN** after the finding's reason the report shows the tested method's path, first line and name

#### Scenario: A one-piece finding has no pair line
- **GIVEN** a finished check with a finding of a one-piece rule
- **WHEN** the report is written
- **THEN** the finding shows no pair line

### Requirement: A test with no pair is noted in verbose mode
In verbose mode, each piece that a two-file rule fits but that has no pair SHALL be noted on the error stream with the rule id, the file and line of the piece, its name and why no pair was found: no pair file, or no tested method. Out of verbose mode it SHALL not be noted.

#### Scenario: Verbose notes the missing pair
- **GIVEN** a git repository with a Go test file and no Go file of the same name
- **AND** a two-file rule for Go that fits its test
- **AND** a stub model server
- **WHEN** smartsa checks every file in verbose mode
- **THEN** the error output notes the rule id, the test's file, line and name and that no pair file was found
- **AND** the model server was not asked about the test

#### Scenario: No note out of verbose mode
- **GIVEN** a git repository with a Go test file and no Go file of the same name
- **AND** a two-file rule for Go that fits its test
- **AND** a stub model server
- **WHEN** smartsa checks every file
- **THEN** the error output holds no note about the test
