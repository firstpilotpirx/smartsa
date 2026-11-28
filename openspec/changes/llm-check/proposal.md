## Why

The core of smartsa: ask the LLM one yes/no question per piece + rule pair and keep only answers that hold up. This change joins the pieces, the rules and the report into a working run.

## What Changes

- The Rule checker (`docs/modules/rule-checker/`): the prompt is built from `prompt_template` with the known placeholders only; the LLM is asked through an OpenAI-compatible API at `llm_url` (default Ollama, `http://localhost:11434/v1`), with the model and temperature from the settings and the API key from the environment variable `llm_api_key_env` names.
- `votes` above 1 asks that many times and takes the majority.
- The answer is parsed as JSON (violation, line, quote, reason); a JSON object wrapped in a markdown code fence is accepted, since the local Qwen2.5-Coder model answers that way. When the rule sets `quote_required`, a finding is kept only when its quote is found in the piece; with `only_changed_lines`, the finding's line must be a changed line. The rule's `callee_signatures` field is read but has no effect yet.
- Timeouts and 5xx are retried `llm_retries` times; then the pair is unchecked and counted in the summary. An unreachable server or an unknown model stops the run with exit code 2.
- Calls run `parallel` at a time.
- The result cache (`docs/architecture/result-cache.page.yaml`): SQLite through sqlx at `<cache_dir>/verdicts.sqlite`, one table `verdict` keyed by SHA-256 of the full prompt + model + temperature + votes; it keeps the parsed answer, so the quote check runs again on a hit; unchecked pairs are not written; rows unused for 30 days are deleted at the end of a run; `--no-cache` neither reads nor writes; a broken or newer file gives a warning and the run goes on without it.
- The full run: settings → diff → pieces → rules → checks → report → exit code.

Current stage: PoC. Target stage: PoC.
Scope: prompt, LLM client, votes, JSON answer, quote check, retries, parallel calls, the SQLite cache, the full run.
Acceptance bar: against a stub OpenAI-compatible server, a full run reports the planted findings, drops an answer whose quote is not in the piece, counts an unchecked pair, and a second run answers from the cache; the tests prove it.
Out of scope: the five-language acceptance set (`five-language-e2e`); measuring precision on real code; putting the signatures of called methods before the code (`callee_signatures`), which needs a search for declarations across the project.
Interface: CLI.

## Capabilities

### New Capabilities

- `rule-check`: how a pair is asked, voted, checked and cached.

## Impact

- The rule checker module, the OpenAI-compatible client, the SQLite cache and its migration.

## Open points

- None.

## Release

SemVer: MINOR — a new feature: smartsa finds violations.
Target version: 0.4.0 (0.3.0 was taken by text-report).
