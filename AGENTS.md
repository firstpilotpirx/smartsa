# smartsa — AI agent instructions

## Project rules

Engineering rules and skills are global (`~/.claude/`, installed from agent-kit). The rule index in `~/.claude/rules/index.md` is always loaded; individual rules are lazy-loaded from `~/.claude/rules-custom/` when their trigger fires.

### Tech Stack & Workflow

- **Primary language:** Rust. Use the `~/.claude/rules-custom/*-<lang>.md` variants (architecture, naming-conventions, tech-matrix, testing-unit/integration/e2e) wherever a rule links to a per-language file.
- **Change workflow:** OpenSpec (`openspec/` directory, `opsx:*` commands/skills — `new`, `continue`, `apply`, `verify`, `archive`, etc.). All feature/change work goes through OpenSpec artifacts, not ad-hoc research/design/plan/implement docs.
- **Sources of truth, in order:** (1) the specification — the OpenSpec artifacts under `openspec/`; (2) the code. Nothing else outranks them.
- **No glossary.** The project keeps no vocabulary document of any kind. A term that needs defining is defined in the spec that uses it; a name that needs deciding is decided in that capability's spec and design artifacts.

## What this project is

smartsa (Smart Static Analyzer) is a linter that asks an LLM one yes/no question per rule about a small piece of code, to find semantic bugs that rule-based linters cannot see. The LLM is any server with an OpenAI-compatible API: a local one by default, so the code need not leave the machine, or a cloud one the user picks. No code yet; the first change sets up the Cargo workspace.

The repository is public open source from the first commit: never commit secrets, personal data or code quoted from private repositories; test fixtures use fake values only.

**Product lifecycle stage:** PoC.

## Local LLM for manual runs

Automated tests never call a real model: they use a stub OpenAI-compatible server. A manual run against a real model uses LM Studio on the developer's machine:

- Server: [http://127.0.0.1:1234/v1](http://127.0.0.1:1234/v1), OpenAI-compatible, no API key.
- Model id: `qwen2.5-coder-14b-instruct-mlx` (Qwen2.5-Coder-14B-Instruct, MLX 4-bit). `qwen2.5-7b-instruct-mlx` is also downloaded, for comparison only. Check the ids with `curl -s http://127.0.0.1:1234/v1/models`.
- The model wraps its JSON answer in a ```json code fence, even when told to answer with JSON only.
- Run smartsa with `SMARTSA_LLM_URL=http://127.0.0.1:1234/v1 SMARTSA_MODEL=qwen2.5-coder-14b-instruct-mlx`.
- When the server does not answer, ask the user to start it in LM Studio; never start, stop or download models yourself.

## Workflow — OpenSpec

Every feature, bug fix and behavior change runs through the stages below, in order. Changes without behavior change (typos, formatting, renames, docs, dependency bumps) skip stages 1–3 and 6–7; they still go through a branch, the checks, a PR and a merge.

| # | Stage | How | Done when |
|---|---|---|---|
| 1 | Explore (always) | `/opsx:explore` | the idea is clear and the scope settled; no files written |
| 2 | Propose | `/opsx:new`, then `/opsx:continue` per artifact (proposal → specs → design → tasks) | `kit proposal-lint <name>` and `openspec validate <name>` pass; the `plan-reviewer` agent answers `RESULT: PASS` |
| 3 | Approval | show the proposal to the user | the user approved it — **stop and wait**; no code before this |
| 4 | Branch | `kit branch <type>/<name>` (`feat`, `fix`, `chore`) | |
| 5 | Apply | `/opsx:apply`, test-first (§ TDD) | every task in `tasks.md` is checked; one commit per task group (`kit ship`) |
| 6 | Verify | `/opsx:verify`; then the `spec-test-reviewer` agent once, only for a change that is not small | no CRITICAL issues; for a reviewed change, `RESULT: PASS` |
| 7 | Archive | `/opsx:archive`, then commit | specs merged into `openspec/specs/`, change in `openspec/changes/archive/` |
| 8 | Full check | `kit verify` (§ How to verify a change) | passes on the final commit |
| 9 | Pull request | `kit pr` | the PR body lists the checks that ran |
| 10 | Manual run | the user, only for the areas `manual_run` in `.claude/kit.yaml` lists | the user confirmed it works |
| 11 | Merge | `kit land` | the change is on `main` and the main checkout is updated |
| 12 | Release | the release command of § Release, when `kit release-needed` names a version | tag `vX.Y.Z` and its release exist |

- Stages 4–12 are pre-authorized: commit, push, open the PR, squash-merge, tag and release without asking.
- Skills (agent-kit): `/create-change` files a change for later; `/proceed-change <name>` runs every stage, stopping only at the gates picked at start.

## TDD

Every behavior change in stage 5 is test-first (`tdd` skill):

1. **Red** — write the test for the new behavior and run only it; it fails because the behavior is missing.
2. **Green** — write the smallest code that makes it pass.
3. **Refactor** — clean up with the test green.

- `tasks.md` lists the Red task before the Green task for each behavior.
- A bug fix starts with a test that reproduces the bug.

## Gherkin

Not decided yet: the first code change decides which test levels are written as Gherkin `.feature` scenarios and where they live. Each `.feature` scenario matches a spec scenario by meaning (`~/.claude/rules-custom/gherkin.md`); the design of each change names the test level of every scenario.

## How to verify a change

| When | Command |
|---|---|
| At TDD Red and Green, on the new test | not set yet: the first code change sets it |
| Once per change, after the last task group | not set yet (`kit verify` in the background runs the level `kit checks-needed` names) |
| Before merge | not set yet |

No check after an edit or a task group beyond the tests `tdd` writes; the checks run once per change.

## Release

The version is not set yet: the first code change adds it to `Cargo.toml` (SemVer, `~/.claude/rules-custom/semver.md`).

- Every change with behavior change states its bump and target version in the proposal and bumps the version in its last task group; `kit version-check <name>` checks both.
- A change without behavior change states "no release" and leaves the version alone.
- After `kit land`, when `kit release-needed` names a version, run `kit release` (or the project's own release command named here).
