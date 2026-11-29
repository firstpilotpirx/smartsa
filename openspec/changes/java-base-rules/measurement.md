# Measurement of the Java base rules with the real model

## Setup

- Model: `qwen3-30b-a3b-thinking-2507-mlx` (Qwen3-30B-A3B-Thinking-2507, MLX 4-bit) in LM Studio at `http://127.0.0.1:1234/v1`.
- Date: 2026-11-29, smartsa 0.15.0 built from this branch (commit bf9acfd plus the group 8 docs edits).
- Settings: `docs/smartsa.example.yaml`, with `SMARTSA_LLM_URL=http://127.0.0.1:1234/v1`, `SMARTSA_MODEL=qwen3-30b-a3b-thinking-2507-mlx`, `SMARTSA_LLM_TIMEOUT_SECONDS=180`, `--no-cache --no-stats --fail-on never`, `parallel: 1`.
- Samples: `smartsa/e2e/tests/fixtures/base-rules/java/` (32 code and config rules) and `smartsa/e2e/tests/fixtures/base-rules/java-change/` (X01, X05, X08), 6 pieces per rule: 3 planted, 3 near misses.

## Method

- One scratch git repository per rule, outside this repository. It holds only the sample files with that rule's 6 pieces (T17 also its tested file) and runs `--rule <id>`.
- Pieces of other rules that the rule's detector would also select are blanked in the scratch copy, with line numbers kept, so each rule asks the model about exactly its 6 pieces (checked with `--dry-run`).
- Code and config rules run with `--all`. The change rules run with `--last-commit`: the base commit is `before/`, the last commit puts only that rule's file from `after/`, with the message of `message.txt`.
- 222 model calls in all: 6 per rule, and 18 for S03, which has `votes: 3`. About 2 hours of model time.
- Score per rule: found = a planted piece reported with the rule; missed = a planted piece not reported; false finding = a near miss reported. "Exact line" counts the found pieces whose reported line is the planted line of `expected.tsv`; a found piece with another line still points inside the planted piece.
- An "unchecked" call is one whose answer smartsa could not use; it counts as not reported.

## First run

| Rule | Found | Missed | False findings | Notes |
|---|---|---|---|---|
| N01 | 3/3 | — | — | — |
| N03 | 3/3 | — | — | — |
| N04 | 3/3 | — | submitOrder | exact line 1/3; the model wants the name to say the card charge |
| N06 | 3/3 | — | — | — |
| N12 | 2/3 | contactState | — | the missed call was unchecked |
| N14 | 3/3 | — | — | exact line 0/3 |
| N13 | 3/3 | — | CouponMailer | exact line 0/3; the model reads a store call in a mailer as a second role |
| N09 | 3/3 | — | — | — |
| N19 | 2/3 | SmtpLetterSender | — | the missed call was unchecked |
| D01 | 3/3 | — | latestDropSlot | exact line 0/3; the model reads a throw on an empty list as "does not return" |
| L05 | 3/3 | — | — | — |
| L06 | 3/3 | — | cancelInvoice | the model wants 404 where the near miss keeps 400 for a rejected request |
| C06 | 3/3 | — | — | — |
| C01 | 3/3 | — | — | — |
| E03 | 3/3 | — | — | — |
| U02 | 3/3 | — | — | — |
| U03 | 3/3 | — | — | — |
| S01 | 3/3 | — | admitCourier | the model takes a badge number for a secret |
| S03 | 3/3 | — | — | 3 votes per piece |
| S10 | 3/3 | — | — | — |
| P08 | 3/3 | — | finishExport | the model reads a done flag set on the entity before its save as "before the work ends" |
| P03 | 3/3 | — | — | — |
| J12 | 2/3 | countUnusedByCampaign | — | exact line 1/2 |
| J13 | 3/3 | — | — | — |
| J16 | 3/3 | — | — | — |
| T17 | 3/3 | — | — | exact line 0/3 |
| T01 | 3/3 | — | — | — |
| K14 | 3/3 | — | — | exact line 2/3 |
| K01 | 2/3 | coupon-api | — | — |
| DD04 | 3/3 | — | — | — |
| DD01 | 3/3 | — | — | — |
| DD03 | 3/3 | — | — | exact line 0/3 |
| X01 | 3/3 | — | — | — |
| X05 | 3/3 | — | — | — |
| X08 | 3/3 | — | — | — |

Totals: 101 of 105 planted pieces found, 4 missed (2 of them unchecked calls), 6 false findings on 105 near misses, no finding on any other piece.

## Rules to tune

- False findings: N04, N13, D01, L06, S01, P08.
- Misses: J12, K01.
- Unchecked calls, to run again: N12, N19.

## Second run

One fix per rule with a miss or a false finding, then one more run of those 8 rules and of N12 and N19 (their first-run misses were unchecked calls). 60 model calls, about 32 minutes. No sample was changed.

| Rule | Change | Found | Missed | False findings | Notes |
|---|---|---|---|---|---|
| N04 | not_violation: a step that is a usual part of the named business action, such as charging the card when an order is submitted | 2/3 | createListener | — | the false finding is gone; the planted createListener is now missed, so the new item made the model more lenient |
| N13 | not_violation: a Sender or Mailer that first creates and stores the record its message is about | 3/3 | — | InvoiceForwarder | CouponMailer is clean now; the model flags the near miss InvoiceForwarder, which marks the invoice as forwarded |
| D01 | not_violation: the code throws for an empty or missing input the doc does not mention, while the returned value fits the doc | 3/3 | — | — | exact line 0/3 |
| L06 | not_violation: a 400 for a request a called service rejected for a reason the code does not show; do not assume a missing record unless the code checks for one | 3/3 | — | — | — |
| S01 | question: "a passport or ID document number" instead of "a document number"; not_violation names an order id, a badge or member number and a user id as identifiers | 3/3 | — | — | — |
| P08 | not_violation: the work has run and the done flag is set in memory right before the save that stores it | 3/3 | — | — | — |
| J12 | violation_if: a count or find name with a state word before By, and a where clause that checks only the By field | 3/3 | — | — | exact line 2/3 |
| K01 | violation_if: a timeout or delay in seconds with a value of thousands of seconds; check every key of the file | 3/3 | — | — | — |
| N12 | none, run again | 2/3 | contactState | — | the same call is unchecked again |
| N19 | none, run again | 2/3 | SmtpLetterSender | — | the same call is unchecked again |

Totals after the second run (second-run results for the 10 rerun rules, first-run results for the other 25): 102 of 105 planted pieces found, 3 missed, 1 false finding on 105 near misses, no finding on any other piece.

Left open, for follow-up work after the real project run:

- N04: the business-step item cost one planted piece; the item needs a narrower wording.
- N13: InvoiceForwarder is a borderline near miss; the model reads "mark as forwarded" as a second role.
- N12 and N19: one call each is unchecked in both runs, on the same piece; smartsa could not use the model's answer. The cause is in the answer form, not in the rule text.
