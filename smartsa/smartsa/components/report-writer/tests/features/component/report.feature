@report @component
Feature: Report
  How smartsa shows the result of a check: the text report, the progress
  while the model is asked, and the exit code CI reads.

  Rule: Findings grouped by file

    Scenario: Findings in two files
      Given a finished check with two findings in one file and one finding in another file
      When the report is written
      Then the report starts with a header line naming smartsa, its version, the mode, the file, piece and rule counts and the model
      And each file path appears once, followed by its findings in line order
      And each finding shows its line and column, its severity, its rule id and name, its quote and its reason

  Rule: Summary and exit line

    Scenario: Summary counts every kind
      Given a finished check with one error, two warnings and no hint, 40 model calls, 12 cache hits and 3 unchecked pairs, lasting 125 seconds
      When the report is written
      Then after a separator line the summary shows 1 error, 2 warnings, 0 hints, 40 calls, 12 cache hits, 3 unchecked and the time 2m05s
      And the last line gives the exit code and the failure level that set it

  Rule: Report with no findings

    Scenario: A clean check
      Given a finished check of 34 pieces with no finding
      When the report is written
      Then the report shows a line saying no findings in 34 pieces
      And the exit line gives exit code 0

  Rule: Colour only on a terminal

    Scenario: A terminal gets colour and symbols
      Given a finished check with one error, one warning and one hint
      When the report is written to a terminal
      Then the report holds colour codes
      And the severities show as the symbols for error, warning and hint

    Scenario: A file gets plain text
      Given a finished check with one error, one warning and one hint
      When the report is written to a file
      Then the report holds no colour codes
      And the severities show as [error], [warn] and [hint]

  Rule: Quiet and verbose output

    Scenario: Quiet prints the summary only
      Given a finished check with two findings
      When the report is written in quiet mode
      Then the report is one line: the summary

    Scenario: Verbose lists the calls
      Given a finished check with one model call of 1.2 seconds and one cache hit
      When the report is written in verbose mode
      Then before the separator the report lists both calls with their rule, file and line
      And the first shows 1.2s and the second shows that it came from the cache
