# rule-check Specification

## Purpose
How smartsa asks an LLM one yes/no question per piece + rule pair: it builds the prompt, counts the votes, checks the quote and changed lines, retries failed calls, runs calls side by side and keeps answers in a result cache.

## Requirements

### Requirement: Prompt from the template
For each piece + rule pair, smartsa SHALL build the prompt from the shared prompt template by replacing only the known placeholders: the rule's name, question, violation signs, allowed cases, examples, the piece's language and code. The examples SHALL be those of the language set that holds the piece's language. List values SHALL be written one item per line. Any other curly braces in the template SHALL stay as they are.

#### Scenario: Placeholders are filled
- **GIVEN** a template that names the rule, its question, its violation signs, its allowed cases, the examples, the language and the code
- **AND** a rule with two violation signs and one example of each verdict for Java
- **WHEN** a Java method is checked against that rule
- **THEN** the model receives the rule's name, question and both violation signs on their own lines
- **AND** it receives the Java examples, each followed by its sample answer
- **AND** it receives the language name and the method's code

#### Scenario: Other braces stay
- **GIVEN** a template that holds a JSON answer sample in curly braces and an unknown placeholder
- **WHEN** a piece is checked
- **THEN** the model receives the JSON answer sample and the unknown placeholder unchanged

### Requirement: Examples in the prompt
Each example SHALL be written as its code followed by a sample answer in the answer format: built from its quote and reason for a violation, and a plain no-violation answer for an allowed case.

#### Scenario: Examples carry sample answers
- **GIVEN** a rule with one violation example and one allowed example for Java
- **WHEN** a Java method is checked against that rule
- **THEN** the violation example is followed by an answer that reports a violation with its quote and reason
- **AND** the allowed example is followed by an answer that reports no violation

### Requirement: Asking the model
smartsa SHALL ask the model through an OpenAI-compatible chat API at the configured server address, with the configured model and temperature. When the environment variable named by the settings holds a value, smartsa SHALL send it as the API key; the key SHALL never be shown in any output. One call SHALL wait at most the configured timeout.

#### Scenario: The configured model is asked
- **GIVEN** a stub model server and settings naming its address, a model and a temperature
- **WHEN** a pair is checked
- **THEN** the server receives one chat request with that model, that temperature and the built prompt

#### Scenario: The API key is sent from the environment
- **GIVEN** a stub model server and the API key variable set to a test key
- **WHEN** a pair is checked
- **THEN** the server receives the test key as the bearer token
- **AND** neither the report nor the error stream shows the test key

### Requirement: Majority of votes
When a rule asks for more than one vote, smartsa SHALL ask the model that many times for the pair and SHALL report a violation only when more than half of the valid answers report one; the finding SHALL come from the first answer that reports the violation. Answers that cannot be read SHALL not count as votes.

#### Scenario: Two of three votes find a violation
- **GIVEN** a rule with three votes and a model that answers violation, no violation, violation
- **WHEN** the pair is checked
- **THEN** the model is asked three times
- **AND** one finding is reported, from the first answer

#### Scenario: A tie is no violation
- **GIVEN** a rule with two votes and a model that answers violation, then no violation
- **WHEN** the pair is checked
- **THEN** no finding is reported

### Requirement: Reading the answer
smartsa SHALL read the model's answer as a JSON object with a violation flag and, for a violation, a line inside the piece, a quote and a reason. A JSON object wrapped in a markdown code fence, or surrounded by other text, SHALL be accepted. The line inside the piece SHALL be turned into the line of the file. An answer with no readable JSON object SHALL make that call unchecked.

#### Scenario: A fenced answer is read
- **GIVEN** a model that wraps its JSON answer in a markdown code fence
- **WHEN** a pair is checked
- **THEN** the answer is read and its finding is reported

#### Scenario: The line is counted from the piece
- **GIVEN** a method that starts at line 40 of its file
- **AND** a model that reports a violation at line 3 of the piece
- **WHEN** the pair is checked
- **THEN** the finding is reported at line 42 of the file

#### Scenario: An unreadable answer leaves the pair unchecked
- **GIVEN** a model that answers with plain text and no JSON object
- **WHEN** a pair is checked
- **THEN** no finding is reported for the pair
- **AND** the summary counts one unchecked pair
- **AND** nothing is kept in the cache

### Requirement: Quote and changed-line check
When the rule requires a quote, smartsa SHALL keep a violation only when its quote, without surrounding spaces, appears word for word in the piece; the finding's line SHALL be the line that holds the quote, the one the model named when several do, and its column SHALL be where the quote starts in that line. When only changed lines are reported, smartsa SHALL keep a violation only when its line is a changed line. These checks SHALL also run on answers taken from the result cache.

#### Scenario: A made-up quote is dropped
- **GIVEN** a rule that requires a quote and a model that reports a violation with a quote that is not in the piece
- **WHEN** the pair is checked
- **THEN** no finding is reported

#### Scenario: The quote sets the line and column
- **GIVEN** a rule that requires a quote and a model that reports a quote found at line 5 of the piece, at a wrong line number
- **WHEN** the pair is checked
- **THEN** the finding is reported at the file line of piece line 5, at the column where the quote starts

#### Scenario: A finding on an unchanged line is dropped
- **GIVEN** only changed lines are reported and a model that reports a violation on a line the diff did not change
- **WHEN** the pair is checked
- **THEN** no finding is reported

#### Scenario: A quote is not checked when the rule does not require one
- **GIVEN** a rule that does not require a quote and a model that reports a violation with no quote
- **WHEN** the pair is checked
- **THEN** the finding is reported at the line the model named

### Requirement: Failed calls
A call that times out or gets a server error SHALL be retried up to the configured number of retries. When every try fails, the pair SHALL be left unchecked, counted in the summary, and the run SHALL go on. When the model server cannot be reached, or it does not know the configured model, the run SHALL stop before checking with exit code 2, an error naming the server or the model, and a hint.

#### Scenario: A server error is retried
- **GIVEN** a stub model server that fails the first request with a server error and then answers
- **AND** one retry allowed
- **WHEN** a pair is checked
- **THEN** the server receives two requests
- **AND** the answer of the second is used

#### Scenario: Retries run out
- **GIVEN** two pairs, two retries allowed, one call at a time and a stub model server that fails the first three requests with a server error and then answers violation
- **WHEN** the check runs
- **THEN** the server receives four requests
- **AND** the summary counts one unchecked pair
- **AND** the second pair is still checked and gives its finding

#### Scenario: No server stops the run
- **GIVEN** settings naming a server address where nothing listens and a change with one pair
- **WHEN** smartsa runs
- **THEN** the run exits with code 2
- **AND** the error stream names the server address and gives a hint

#### Scenario: An unknown model stops the run
- **GIVEN** a stub model server that does not list the configured model and a change with one pair
- **WHEN** smartsa runs
- **THEN** the run exits with code 2
- **AND** the error stream names the model and gives a hint that lists at most five of the server's models

### Requirement: Calls at once
smartsa SHALL run at most the configured number of model calls at the same time, and SHALL report the findings in the same order whatever order the calls end in.

#### Scenario: Calls run side by side
- **GIVEN** four pairs, a model that takes a while to answer and four calls allowed at once
- **WHEN** the check runs
- **THEN** four calls are open at the same time

#### Scenario: One call at a time
- **GIVEN** four pairs and one call allowed at once
- **WHEN** the check runs
- **THEN** no two calls are open at the same time

#### Scenario: Findings keep the pair order
- **GIVEN** four pairs whose calls end in reverse order and four calls allowed at once
- **WHEN** the check runs
- **THEN** the findings are listed in the order of the pairs

### Requirement: Result cache
smartsa SHALL keep the read answer of every checked pair in a result cache in the configured cache folder, keyed by the full prompt, the model, the temperature and the number of votes. A pair whose key is in the cache SHALL not be asked again and SHALL count as a cache hit. Unchecked pairs SHALL not be kept.

#### Scenario: A second run answers from the cache
- **GIVEN** a change with two pairs checked once against a stub model server
- **WHEN** smartsa runs again on the same change
- **THEN** the server receives no new request
- **AND** the report shows the same findings and two cache hits

#### Scenario: A changed rule is asked again
- **GIVEN** a pair checked once and kept in the cache
- **WHEN** the rule's question changes and smartsa runs again
- **THEN** the model is asked again for that pair

#### Scenario: A cached answer is checked again
- **GIVEN** a cached violation whose line is not changed in the new diff
- **WHEN** smartsa runs again with only changed lines reported
- **THEN** no finding is reported for that pair

### Requirement: Cache upkeep
Entries not used for 30 days SHALL be removed at the end of a run. With the cache turned off, smartsa SHALL neither read nor write it. When the cache cannot be opened or was written by a newer smartsa, smartsa SHALL warn on the error stream and run without it.

#### Scenario: The cache can be turned off
- **GIVEN** a pair checked once and kept in the cache
- **WHEN** smartsa runs again with the cache turned off
- **THEN** the model is asked again
- **AND** nothing is kept in the cache

#### Scenario: A broken cache is skipped
- **GIVEN** a cache file that holds no valid cache
- **WHEN** smartsa runs
- **THEN** the error stream holds a warning about the cache
- **AND** the run checks every pair and reports its findings

#### Scenario: Old entries are removed
- **GIVEN** a cache entry last used 31 days ago and one used yesterday
- **WHEN** a run ends
- **THEN** only the entry used yesterday stays

### Requirement: The full run
Without a dry run, smartsa SHALL read the settings and the changed code, cut the pieces, pair them with the rules, check every pair, write the text report to the standard output with the progress on the error stream, and exit with the code the report's failure level gives. A run with no pair SHALL ask nothing and report no findings.

#### Scenario: Planted findings are reported
- **GIVEN** a git repository with a branch that adds a method breaking a rule and a method that does not
- **AND** a stub model server that reports a violation only for the breaking method
- **WHEN** smartsa runs with no mode option
- **THEN** the report lists one finding for the breaking method with its rule, quote and reason
- **AND** the run exits with code 1

#### Scenario: Nothing to check
- **GIVEN** a git repository with no change against the base
- **WHEN** smartsa runs
- **THEN** the model server receives no request
- **AND** the report says no findings in 0 pieces
- **AND** the run exits with code 0
