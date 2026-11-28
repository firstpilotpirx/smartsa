# Design progress — SmartSA

Idea: a CLI linter that asks a local LLM one yes/no question per rule about a piece of code, to find semantic bugs. Language: Rust. Board: http://192.168.100.151:8765/.

Board format: 7

## Elements

Each element: `- [ ]` open, `- [ ] … — dialogue` items in progress, `- [ ] … — gate` waiting for acceptance, `- [x]` accepted; its pages follow as links. Nested as the C4 tree.

- [ ] L1 System Context — [context](architecture/context.page.yaml)
- [ ] L2 Container — [overview](architecture/overview.page.yaml)

## To discuss

1. L1 System Context: who uses SmartSA and which external systems it talks to
2. L2 Container: the apps and stores SmartSA runs as

## Later, not now

Nothing postponed yet.

## Decisions

2026-11-28 — the design language is Rust, from AGENTS.md (system)

## Review

No mismatch

## Plan

The slice order is drawn in `docs/index.page.yaml` § Plan as a `gantt` or `pipeline` block.

| Slice | Change | Release | Depends on |
|---|---|---|---|
