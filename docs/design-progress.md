# Design progress — SmartSA

Idea: a CLI linter that asks a local LLM one yes/no question per rule about a piece of code, to find semantic bugs. Language: Rust. Board: http://192.168.100.151:8765/.

Board format: 7

## Elements

Each element: `- [ ]` open, `- [ ] … — dialogue` items in progress, `- [ ] … — gate` waiting for acceptance, `- [x]` accepted; its pages follow as links. Nested as the C4 tree.

- [x] L0 System Landscape — [landscape](architecture/landscape.page.yaml)
- [x] L1 System Context — [context](architecture/context.page.yaml)
- [x] L2 Container — [overview](architecture/overview.page.yaml)
  - [x] L3 Component — smartsa CLI — [smartsa-cli](architecture/smartsa-cli.page.yaml)
    - [x] L4 Code — Command line — [command-line](modules/command-line/overview.page.yaml)
    - [x] L4 Code — Config loader — [config-loader](modules/config-loader/overview.page.yaml)
    - [x] L4 Code — Diff reader — [diff-reader](modules/diff-reader/overview.page.yaml)
    - [x] L4 Code — Code cutter — [code-cutter](modules/code-cutter/overview.page.yaml)
    - [x] L4 Code — Rule selector — [rule-selector](modules/rule-selector/overview.page.yaml)
    - [x] L4 Code — Rule checker — [rule-checker](modules/rule-checker/overview.page.yaml)
    - [x] L4 Code — Report writer — [report-writer](modules/report-writer/overview.page.yaml)
    - [x] Input and output — [cli-io](architecture/cli-io.page.yaml)
    - [x] Built-in and user rules — [rule-sources](architecture/rule-sources.page.yaml)
  - [x] Result cache — [result-cache](architecture/result-cache.page.yaml)

## To discuss

1. Go and Rust language sets for each of the 10 start rules (Java, TypeScript and Python sets exist): regexes and examples, so every rule runs on all five languages

## Later, not now

- Post findings as review comments on GitHub PRs and GitLab MRs (a later version)
- Report formats beyond text: JSON, SARIF, YAML and others, each a new report writer
- Run time budget: measured on real runs later
- Built-in rule catalog and layered rule files (options B and C of the rules page)

## Decisions

2026-11-28 — the design language is Rust, from AGENTS.md (system)
2026-11-28 — actors: a developer and a CI pipeline, both run the CLI (L1 System Context)
2026-11-28 — check modes: a branch against its base branch, two commits, all code of the repository (L1 System Context)
2026-11-28 — more check modes: uncommitted changes (all, staged, unstaged), the last commit, a diff between any two refs (commits, branches, tags), a diff from a file or stdin; more modes later (L1 System Context)
2026-11-28 — GitHub PR and GitLab MR comments are for a later version (L1 System Context)
2026-11-28 — v1 reports plain text only, through one report-writer interface; JSON, SARIF, YAML come later as new writers (L1 System Context)
2026-11-28 — the v1 text report: coloured, grouped by file, with a progress bar and a summary; colour off when not a terminal or NO_COLOR (L1 System Context)
2026-11-28 — exit codes: 0 passed, 1 findings at or above --fail-on (default error), 2 the run failed (L1 System Context)
2026-11-28 — v1 languages are the stack only: Java, Go, Rust, Python, TypeScript; Kotlin and C++ removed from smartsa.example.yaml (L1 System Context)
2026-11-28 — the start rules are the 10 of smartsa.example.yaml (U02 and S03, not L09 and C12); the lint-cli-poc proposal now matches, and allows a cloud LLM (L1 System Context)
2026-11-28 — the LLM is any server with an OpenAI-compatible API, local or cloud (L1 System Context)
2026-11-28 — every C4 level is drawn, L0 and L2 too, even when it repeats the level above (system)
2026-11-28 — L2: one smartsa CLI binary plus its own result cache; it reads smartsa.yaml and git from the checked project (L2 Container)
2026-11-28 — L0: the regular linters run first, then SmartSA; SmartSA uses the LLM server and git; GitHub and GitLab later (L0 System Landscape)
2026-11-28 — L2 follows the C4 standard: only containers (the CLI, the result cache) inside the boundary; smartsa.yaml stays in the Git repository box (L2 Container)
2026-11-28 — the user accepted the L2 picture with the result cache in v1 (L2 Container)
2026-11-28 — L3 of the smartsa CLI: command line, config loader, diff reader, code cutter, rule selector, rule checker (calls the LLM and the cache), report writer (L3 Component — smartsa CLI)

2026-11-28 — Input and output: settings layers default < smartsa.yaml < SMARTSA_* env < flag, --set for any key; LLM by llm_url (OpenAI-compatible), API key only from an env variable; mode flags, no flag = branch against base; report to stdout, progress and errors to stderr; new settings llm_url, llm_api_key_env, llm_timeout_seconds, llm_retries, parallel, base, fail_on, color, cache, cache_dir (Input and output)
2026-11-28 — Each of the 10 start rules runs on all five languages: Java, Go, Rust, TypeScript, Python (Rules)
2026-11-28 — Run time budget: not set now, measured later (Rules)
2026-11-28 — Scopes in v1: all of them: a fragment of changed lines inside a method (diff), a method or function, a class, a file (Code cutter)
2026-11-28 — Code cutter parses with tree-sitter, one grammar per language (Code cutter)
2026-11-28 — Result cache: SQLite through sqlx, one table verdict keyed by SHA-256 of the prompt + model + temperature + votes (Result cache)
2026-11-28 — L4 Code of the 7 CLI components accepted (L4 Code)
2026-11-28 — L1, L2 and L3 accepted
2026-11-28 — lint-cli-poc gets end-to-end tests per language: sample code in each of the five languages, the start rules run on it (lint-cli-poc)
2026-11-28 — Rules in v1: every rule lives in the project's smartsa.yaml; a project starts from a copy of docs/smartsa.example.yaml and adds its own; no built-in catalog, no rule layers (Built-in and user rules)

## Review

No mismatch

## Plan

The slice order is drawn in `docs/index.page.yaml` § Plan as a `gantt` or `pipeline` block.

| Slice | Change | Release | Depends on |
|---|---|---|---|
