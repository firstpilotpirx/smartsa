# rule-check Specification

## Purpose
How smartsa asks an LLM one yes/no question per piece + rule pair: it builds the prompt, counts the votes, checks the quote and changed lines, retries failed calls, runs calls side by side and keeps answers in a result cache.

## Requirements

### Requirement: Prompt from the template
For a piece that is not a change piece or a class change piece, smartsa SHALL build the prompt from the prompt template, or the pair prompt template for a two-file rule, filling only the known placeholders: the rule's name, question, violation signs, allowed cases and its language set's examples, one list item per line, and the piece's language, code and facts. The pair template SHALL also fill `{pair_path}`, `{pair_lines}`, `{pair_function}`, `{pair_signature}` and numbered `{pair_code}`. Other braces SHALL stay.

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

#### Scenario: Both pieces are in the prompt
- **GIVEN** a two-file rule and a test piece with its tested method as its pair
- **WHEN** the prompt is built
- **THEN** the prompt holds the test's path, lines and numbered code
- **AND** the prompt holds the tested method's path, lines, name, signature and numbered code

### Requirement: Piece facts in the prompt
The prompt SHALL be filled with the piece's facts: `{path}`, `{package}`, `{class}`, `{function}`, `{signature}`, `{scope}`, `{lines}` and `{changed_lines}`. The class SHALL be its chain joined by the language's separator (`::` for Rust, `.` else), the lines `first-last`, the changed lines runs such as `42-44, 50`. A fact the piece does not have SHALL be filled with an empty text.

#### Scenario: Piece facts are filled
- **GIVEN** a template that names the path, package, class, function, signature, scope, lines and changed lines
- **AND** a Java method total of the class Order in the package com.acme.billing at lines 40 to 52 of src/Order.java, with lines 42, 43 and 50 changed
- **WHEN** the method is checked
- **THEN** the model receives src/Order.java, com.acme.billing, Order, total, the method's signature, method, 40-52 and 42-43, 50

#### Scenario: A missing fact is empty
- **GIVEN** a template that names the class and the function
- **WHEN** a file piece is checked
- **THEN** the model receives an empty text in place of both

### Requirement: Examples in the prompt
Each example SHALL be written as its code, each line prefixed with its number counted from 1, followed by a sample answer in the answer format. The sample answer SHALL put the reason before the verdict: for a violation, its reason, then the violation flag, the line that holds the quote and the quote; for an allowed case, a plain no-violation answer.

#### Scenario: Examples carry sample answers
- **GIVEN** a rule with one violation example and one allowed example for Java
- **WHEN** a Java method is checked against that rule
- **THEN** the violation example is followed by an answer that reports a violation with its quote and reason
- **AND** the allowed example is followed by an answer that reports no violation

#### Scenario: The reason comes before the verdict
- **GIVEN** a rule with one violation example
- **WHEN** a pair with that example is checked
- **THEN** the example's sample answer gives its reason before it reports the violation

#### Scenario: Example lines are numbered
- **GIVEN** a violation example of three lines whose quote stands on its second line
- **WHEN** a pair with that example is checked
- **THEN** the example's lines are prefixed with the numbers 1, 2 and 3
- **AND** its sample answer names line 2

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

### Requirement: Quote and changed-line check
When the rule requires a quote, smartsa SHALL keep a violation only when its quote, trimmed and without a copied line-number prefix, is word for word in the piece; for a two-file rule, in the named piece, else the other. The finding SHALL take that piece's file, the file line of the quote (the named one when several hold it) and its column. With only changed lines reported, a violation in the main piece SHALL be kept only on a changed line, unless the rule reports unchanged lines. Cached answers SHALL be checked alike.

#### Scenario: A made-up quote is dropped
- **GIVEN** a rule that requires a quote and a model that reports a violation with a quote that is not in the piece
- **WHEN** the pair is checked
- **THEN** no finding is reported

#### Scenario: The quote sets the line and column
- **GIVEN** a rule that requires a quote and a model that reports a quote found at file line 44, at a wrong line number
- **WHEN** the pair is checked
- **THEN** the finding is reported at line 44, at the column where the quote starts

#### Scenario: A copied number prefix is stripped
- **GIVEN** a rule that requires a quote and a model that quotes `> 43 | return total;` from the code
- **WHEN** the pair is checked
- **THEN** the finding is kept with the quote `return total;` at line 43

#### Scenario: A finding on an unchanged line is dropped
- **GIVEN** only changed lines are reported and a model that reports a violation on a line the diff did not change
- **WHEN** the pair is checked
- **THEN** no finding is reported

#### Scenario: A rule that reports unchanged lines keeps the name line
- **GIVEN** only changed lines are reported and a method rule that reports unchanged lines
- **AND** a method whose body changed and whose name line did not
- **AND** a model that reports a violation quoting the name line
- **WHEN** the pair is checked
- **THEN** the finding is reported at the name line

#### Scenario: A quote is not checked when the rule does not require one
- **GIVEN** a rule that does not require a quote and a model that reports a violation with no quote
- **WHEN** the pair is checked
- **THEN** the finding is reported at the line the model named

#### Scenario: A quote in the other piece is kept
- **GIVEN** a two-file rule that requires a quote, and a test piece with its pair
- **AND** a model answer that names piece 1 but quotes a line of the tested method
- **WHEN** the answer is checked
- **THEN** the finding is kept at the tested method's file and the line of the quote

#### Scenario: A made-up quote in neither piece is dropped
- **GIVEN** a two-file rule that requires a quote, and a test piece with its pair
- **AND** a model answer whose quote is in neither piece
- **WHEN** the answer is checked
- **THEN** no finding is made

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
- **GIVEN** a cached violation on a line the diff did not change, kept by a run that reported every line
- **WHEN** smartsa runs again on the same diff with only changed lines reported
- **THEN** the model is not asked again
- **AND** no finding is reported for that pair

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

### Requirement: Code lines carry file line numbers
The `{code}` placeholder SHALL be filled with the piece's code, each line prefixed with its line number in the file, right-aligned to the widest number of the piece, and a ` | ` separator; a changed line SHALL start with `>` and any other line with a space, as in `  42 | ` and `> 43 | `. A short form SHALL number each line with its own file line, and a quote in it SHALL take that line; a package piece SHALL number its lines from 1.

#### Scenario: File lines and changed marks
- **GIVEN** a method at lines 9 to 11 of its file with line 10 changed
- **WHEN** the method is checked
- **THEN** the model receives its lines prefixed with `   9 | `, `> 10 | ` and `  11 | `

#### Scenario: A short form keeps its file lines
- **GIVEN** the short form of a Java class of the lines 12, 40 and 95 of its file
- **AND** a model that quotes the line 40
- **WHEN** the pair is checked
- **THEN** the model receives the three lines prefixed with 12, 40 and 95
- **AND** the finding is reported at line 40

### Requirement: Reading the answer with file lines
smartsa SHALL read the model's answer as a JSON object with a violation flag and, for a violation, a line of the file, a quote and a reason. A JSON object wrapped in a markdown code fence, or surrounded by other text, SHALL be accepted. A line outside the piece SHALL count as no line; for a short form, so SHALL a line that is not one of its lines. An answer with no readable JSON object SHALL make that call unchecked.

#### Scenario: A fenced answer is read
- **GIVEN** a model that wraps its JSON answer in a markdown code fence
- **WHEN** a pair is checked
- **THEN** the answer is read and its finding is reported

#### Scenario: The line is the file line
- **GIVEN** a method that starts at line 40 of its file
- **AND** a rule that does not require a quote and a model that reports a violation at line 42
- **WHEN** the pair is checked
- **THEN** the finding is reported at line 42 of the file

#### Scenario: A line outside the piece is the piece's first line
- **GIVEN** a method at lines 40 to 52 of its file
- **AND** a rule that does not require a quote and a model that reports a violation at line 3
- **WHEN** the pair is checked
- **THEN** the finding is reported at line 40 of the file

#### Scenario: An unreadable answer leaves the pair unchecked
- **GIVEN** a model that answers with plain text and no JSON object
- **WHEN** a pair is checked
- **THEN** no finding is reported for the pair
- **AND** the summary counts one unchecked pair
- **AND** nothing is kept in the cache

#### Scenario: A line missing from a short form is its first line
- **GIVEN** the short form of a Java class of the lines 12, 40 and 95 of its file
- **AND** a rule that does not require a quote and a model that reports a violation at line 41
- **WHEN** the pair is checked
- **THEN** the finding is reported at line 12 of the file

### Requirement: Prompt for a change piece
For a change piece and a class change piece, smartsa SHALL build the prompt from the change prompt template, in place of the shared one, by replacing the shared placeholders and three more: the code before the change, the code after it and the commit message. The code after the change SHALL also fill the code placeholder and SHALL be written as the code of any other piece; the code before SHALL be written the same way, with the line numbers of the old file. A piece with no commit message SHALL get an empty message.

#### Scenario: The change placeholders are filled
- **GIVEN** a change template that names the code before, the code after and the commit message
- **AND** a change piece of a Go method with a commit message
- **WHEN** the piece is checked against a change rule
- **THEN** the model receives the method's code before the change, its code after it and the commit message
- **AND** it does not receive the text of the shared prompt template

#### Scenario: A class change piece uses the change template
- **GIVEN** a change template that names the code before and the code after
- **AND** a class change piece of a Java class
- **WHEN** the piece is checked against a class change rule
- **THEN** the model receives the class's code before the change and its code after it

#### Scenario: Other pieces keep the shared template
- **GIVEN** a change template and a shared template with different texts
- **WHEN** a method piece is checked against a method rule
- **THEN** the model receives the text of the shared template

### Requirement: The answer quotes the code after the change
For a change piece and a class change piece, the quote and changed-line check SHALL look only in the code after the change: a violation whose quote appears only in the code before the change SHALL be dropped.

#### Scenario: A quote from the old code is dropped
- **GIVEN** a change piece whose removed line is not in the code after the change
- **AND** a rule that requires a quote and a model that quotes that removed line
- **WHEN** the pair is checked
- **THEN** no finding is reported

#### Scenario: A quote from the old class code is dropped
- **GIVEN** a class change piece whose removed line is not in the class code after the change
- **AND** a rule that requires a quote and a model that quotes that removed line
- **WHEN** the pair is checked
- **THEN** no finding is reported

### Requirement: The answer names the piece of its quote
The answer of a two-file rule MAY hold a piece field: 1 for the main piece, 2 for the pair piece. A missing or other value SHALL be read as 1. The answer's line SHALL be a file line of that piece.

#### Scenario: A quote from the tested method
- **GIVEN** a two-file rule and a test piece with its pair
- **AND** a model answer of a violation in piece 2 with a quote from the tested method
- **WHEN** the answer is read
- **THEN** the finding is at the tested method's file and the line of the quote there

#### Scenario: No piece field
- **GIVEN** a two-file rule and a test piece with its pair
- **AND** a model answer of a violation with no piece field and a quote from the test
- **WHEN** the answer is read
- **THEN** the finding is at the test's file and the line of the quote there
