# SmartSA

Smart Static Analyzer: a linter that runs a local LLM to find semantic bugs that rule-based linters cannot see.

A rule-based linter checks syntax and fixed patterns. SmartSA asks a local model one yes/no question per rule about a small piece of code, for example:

- Does a method named like a query (`getUser`) write data or send events?
- Does a doc comment say the opposite of what the code does?
- Does an error message contradict the condition that throws it?

Each answer comes with a quote from the code, so a person can check it in seconds.

## Status

Early stage: no code yet. Work is planned as OpenSpec changes in [`openspec/`](openspec/).

Research drafts:

- [Rule catalog](docs/rule-catalog.md): every rule the linter may check.
- [Spec](docs/smartsa-spec.md): goals, decisions, config format and how the linter works.
- [Example config](docs/smartsa.example.yaml): the agreed config format with 10 rules.

## Principles

- **Local first.** The model runs on your machine; your code is not sent to a remote service.
- **Cheap pre-filters.** A fast deterministic check decides whether a rule runs at all, so the model is called only where it can matter.
- **Measured rules.** A rule stays enabled only when its precision is measured on real code.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
