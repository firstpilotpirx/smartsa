@rule_check @component
Feature: Rule check
  How smartsa asks the model about each piece + rule pair, counts the votes,
  retries failed calls, runs calls side by side and keeps answers in a cache.

  Rule: Majority of votes

    Scenario: Two of three votes find a violation
      Given a rule with 3 votes
      And a model that answers violation, no violation, violation
      When the pair is checked
      Then the model is asked 3 times
      And one finding is reported, from the first answer

    Scenario: A tie is no violation
      Given a rule with 2 votes
      And a model that answers violation, no violation
      When the pair is checked
      Then the model is asked 2 times
      And no finding is reported

  Rule: Prompt for a change piece

    Scenario: The change placeholders are filled
      Given a change template that names the code before, the code after and the commit message
      And a change piece of a Go method with a commit message
      When the piece is checked against a change rule
      Then the model receives the method's code before the change, its code after it and the commit message
      And it does not receive the text of the shared prompt template

    Scenario: Other pieces keep the shared template
      Given a change template and a shared template with different texts
      When a method piece is checked against a method rule
      Then the model receives the text of the shared template

  Rule: The answer quotes the code after the change

    Scenario: A quote from the old code is dropped
      Given a change piece whose removed line is not in the code after the change
      And a rule that requires a quote and a model that quotes that removed line
      When the pair is checked
      Then no finding is reported

  Rule: Reading the answer with file lines

    Scenario: An unreadable answer leaves the pair unchecked
      Given a model that answers with plain text and no readable answer
      When the pair is checked
      Then no finding is reported
      And the summary counts 1 unchecked pair
      And nothing is kept in the cache

  Rule: Failed calls

    Scenario: A server error is retried
      Given a model that fails the first request with a server error and then answers violation
      And 1 retry allowed
      When the pair is checked
      Then the model is asked 2 times
      And one finding is reported, from the second answer

    Scenario: Retries run out
      Given 2 pairs and a model that fails 3 requests with a server error and then answers violation
      And 2 retries allowed
      And 1 call allowed at once
      When the pairs are checked
      Then the model is asked 4 times
      And the summary counts 1 unchecked pair
      And the second pair is still checked and gives its finding

  Rule: Calls at once

    Scenario: Calls run side by side
      Given 4 pairs and a model that takes a while to answer
      And 4 calls allowed at once
      When the pairs are checked
      Then 4 calls are open at the same time

    Scenario: One call at a time
      Given 4 pairs and a model that takes a while to answer
      And 1 call allowed at once
      When the pairs are checked
      Then the model is asked 4 times
      And no two calls are open at the same time

    Scenario: Findings keep the pair order
      Given 4 pairs whose calls end in reverse order and a model that answers violation
      And 4 calls allowed at once
      When the pairs are checked
      Then the findings are listed in the order of the pairs

  Rule: Result cache

    Scenario: A changed rule is asked again
      Given a pair checked once and kept in the cache
      When the rule's question changes and the pair is checked again
      Then the model is asked again for that pair

    Scenario: A cached answer is checked again
      Given a cached violation on a line the diff did not change, kept by a run that reported every line
      When the pair is checked again on the same diff with only changed lines reported
      Then the model is not asked again
      And no finding is reported for that pair

  Rule: Cache upkeep

    Scenario: The cache can be turned off
      Given a pair checked once and kept in the cache
      When the pair is checked again with the cache turned off
      Then the model is asked again
      And nothing is kept in the cache

    Scenario: Old entries are removed
      Given a cache entry last used 31 days ago and one used yesterday
      When the pair is checked
      Then only the entry used yesterday stays besides the checked pair

    Scenario: A broken cache is skipped
      Given a model server that reports a violation for every pair
      And a cache file that holds no valid cache
      When the pair is checked through the gateway
      Then the error stream holds a warning about the cache
      And the gateway reports one finding
