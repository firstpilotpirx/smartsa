# Manual run with the real model

- Date: 2026-11-28
- Server: LM Studio at http://127.0.0.1:1234/v1
- Model: `qwen2.5-coder-14b-instruct-mlx`
- Binary: smartsa 0.4.1 (debug build of this branch)
- Run: `smartsa --all --no-cache` with `docs/smartsa.example.yaml` as `smartsa.yaml`, on each sample folder copied into a fresh git repository.
- Nothing in the tests depends on this result.

## Counts

A planted piece counts as found when the report has a finding for its rule inside that piece. A near miss counts as reported when the report has a finding for its own rule inside it. "Other" is a finding for a rule on a piece planted for another rule.

| Language | Planted found | Near misses reported | Other findings | Model calls | Time |
|---|---|---|---|---|---|
| java | 9 / 10 | 3 / 10 | 5 | 72 | 2m07s |
| go | 9 / 10 | 4 / 10 | 8 | 70 (1 unchecked) | 2m18s |
| rust | 9 / 10 | 2 / 10 | 5 | 69 (1 unchecked) | 2m12s |
| python | 9 / 10 | 3 / 10 | 5 | 69 (1 unchecked) | 2m01s |
| typescript | 10 / 10 | 3 / 10 | 4 | 66 | 1m55s |
| all | 46 / 50 | 15 / 50 | 27 | | |

The acceptance bar holds: the model reports most planted violations (46 of 50).

## Misses

- java: S01 `signIn` (the password in a log line was not reported).
- go: L05 `MoveShelf` (the wrong entity in the message was not reported).
- rust: D01 `locate_shelf`.
- python: D01 `locate_seat`.

## Line differences on found pieces

- T02, all five languages: the model quotes a line inside the test, so the finding is on that line, not on the first line of the piece.
- java N01 `countReservedUnits`: line 22, one line above the planted line 23.

## False reports on near misses

- L01: every language (`withdrawUnits` and its peers): the model reads a correct guard as a contradiction.
- C01: every language (`refillShelf` and its peers): the arguments are in the right order, but the model reports them.
- S01: java, go, python (`resetPassword`): the method logs only the fact or an id.
- S03: go (`ChangeWishlistTitle`).

## Other findings, by rule

- L05: 13, mostly on pieces that throw or log for L01, S01 or N01.
- L01: 6, on the D01 and L05 pieces, which also throw.
- C06: 5, on the C01 pieces (two similar argument lines).
- C01: 2, on the C06 pieces.
- D01: 1, on go `DrainShelf`.

Many of these are noise of a 14B model on short samples; the L01, C01 and L05 rules are the noisiest.
