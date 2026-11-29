## 1. Trim the start rules: remove L01, T02, K06, K09; add K01

Files: `smartsa/smartsa/components/config-loader/rules/`, `smartsa/smartsa/components/config-loader/src/adapters/secondary/rule_files/built_in/`, `smartsa/e2e/tests/features/start_rules.feature`, `smartsa/e2e/tests/steps/start_rules.rs`, `smartsa/e2e/tests/fixtures/start-rules/`, `docs/smartsa.example.yaml`
Needs: none

- [ ] 1.1 Red: in `start_rules.feature`, rewrite "Each language's samples are reported" and "Each language's samples reach the model with their rules" for the eight five-language code start rules, and drop the L01 and T02 rows of every language's `expected.tsv` and their sample code
- [ ] 1.2 Red: rewrite "A config start rule runs with no rule path" for K14, add "A removed start rule is unknown", and rewrite "The config samples are reported", "The config samples reach the model with their rules" and "A config rule does not reach code" for K14 and K01, with a planted and a near-miss `application.yml` and without the Dockerfiles and the Cargo manifest; run only these scenarios and see them fail
- [ ] 1.3 Green: delete `L01.yaml`, `T02.yaml`, `K06.yaml`, `K09.yaml`; add `K01.yaml` (file scope, `application*.yml`, `application*.yaml`, `application*.properties`); update the built-in list, its unit test and the example settings rule list; make "A start rule runs with no rule path" pass with the new list
- [ ] 1.4 Commit the group

## 2. Real cases for the samples

Files: `openspec/changes/java-base-rules/sources.md`
Needs: none

- [ ] 2.1 Search, with a small budget (a few searches per rule group, no full reading of projects), bug-fix commits, issues and pull requests of popular open-source Java and Spring Boot projects for real violations of the 35 rules and their fixed forms
- [ ] 2.2 Write `sources.md`: per rule, the case links found and which sample each one shapes, or "invented"
- [ ] 2.3 Commit the group

## 3. The base rules test and the naming rules

Files: `smartsa/e2e/tests/features/base_rules.feature`, `smartsa/e2e/tests/steps/`, `smartsa/e2e/tests/fixtures/base-rules/java/`, `smartsa/smartsa/components/config-loader/rules/`
Needs: 1, 2

- [ ] 3.1 Red: add `base_rules.feature` (`@start_rules @e2e`) with "The Java base samples are reported" and "The Java base samples reach the model with their rules", its steps reusing the `expected.tsv` format, and the sample project with 3 planted violations and 3 near misses, each with its `source:` comment, for N01, N03, N04, N06, N12, N14, N13, N09, N13P; run only these scenarios and see them fail
- [ ] 3.2 Green: write the Java sets of `N01.yaml` (narrowed) and new `N03`, `N04`, `N06`, `N12`, `N14`, `N13`, `N09`, `N13P` with the question, lists, detectors and examples of design § Java rules; add them to the built-in list and the example settings
- [ ] 3.3 Commit the group

## 4. Docs, messages, calls, errors and units rules

Files: `smartsa/e2e/tests/fixtures/base-rules/java/`, `smartsa/smartsa/components/config-loader/rules/`, the built-in list, `docs/smartsa.example.yaml`
Needs: 3

- [ ] 4.1 Red: add the samples and `expected.tsv` rows of D01, L05, L06, C06, C01, E03, U02, U03; run the two base scenarios and see them fail
- [ ] 4.2 Green: rewrite `D01`, `L05`, `C06`, `C01`, `U02` to their narrowed meaning and add `L06`, `E03`, `U03`; add the new ones to the built-in list and the example settings
- [ ] 4.3 Commit the group

## 5. Security, order and Spring rules

Files: `smartsa/e2e/tests/fixtures/base-rules/java/`, `smartsa/smartsa/components/config-loader/rules/`, the built-in list, `docs/smartsa.example.yaml`
Needs: 4

- [ ] 5.1 Red: add the samples and `expected.tsv` rows of S01, S03, S10, P08, P03, J12, J13, J16; run the two base scenarios and see them fail
- [ ] 5.2 Green: rewrite `S01`, `S03` and add `S10`, `P08`, `P03`, `J12`, `J13`, `J16`; add the new ones to the built-in list and the example settings
- [ ] 5.3 Commit the group

## 6. Tests, config and DDD rules

Files: `smartsa/e2e/tests/fixtures/base-rules/java/`, `smartsa/smartsa/components/config-loader/rules/`, the built-in list, `docs/smartsa.example.yaml`
Needs: 5

- [ ] 6.1 Red: add the samples and `expected.tsv` rows of T17 (each test with its tested method), T01, K14 (three CI files), K01 (three `application.yml` files), DD4, DD1, DD3; run the two base scenarios and see them fail
- [ ] 6.2 Green: rewrite `T17` and `K14` to their narrowed meaning and add `T01`, `DD4`, `DD1`, `DD3`; add the new ones to the built-in list and the example settings
- [ ] 6.3 Commit the group

## 7. Change rules X01, X05, X08

Files: `smartsa/e2e/tests/features/base_rules.feature`, `smartsa/e2e/tests/steps/`, `smartsa/e2e/tests/fixtures/base-rules/java-change/`, `smartsa/smartsa/components/config-loader/rules/`
Needs: 6

- [ ] 7.1 Red: add "The Java base change samples are reported" and "The Java base change samples reach the model with their rules", with the change sample project: a base commit and a last commit that changes three planted and three near-miss methods for each of X01, X05 and X08; run only these scenarios and see them fail
- [ ] 7.2 Green: rewrite `X01` and add `X05` and `X08`; add the new ones to the built-in list and the example settings
- [ ] 7.3 Commit the group

## 8. Noisy base rules are warnings

Files: `smartsa/e2e/tests/features/base_rules.feature`, `smartsa/e2e/tests/steps/`, `smartsa/smartsa/components/config-loader/rules/`
Needs: 7

- [ ] 8.1 Red: add "A warning base rule does not fail the run"; run only it and see it fail if N04 is not yet a warning
- [ ] 8.2 Green: make N04, N13, C01, P03, X05, S03, DD1 and DD3 warnings
- [ ] 8.3 Commit the group

## 9. The chosen model and the real-model measurement

Files: `docs/smartsa.example.yaml`, `docs/smartsa-spec.md`, `openspec/changes/java-base-rules/measurement.md`, `smartsa/smartsa/components/config-loader/rules/`
Needs: 8

- [ ] 9.1 Name `qwen3-30b-a3b-thinking-2507-mlx` and the LM Studio URL in `docs/smartsa.example.yaml`, and record it as the chosen model in `docs/smartsa-spec.md`
- [ ] 9.2 Run the base samples and the change samples against LM Studio with the chosen model, in the background; write `measurement.md`: per rule, found, missed and false findings
- [ ] 9.3 For each rule with a miss or a false finding, fix its question, lists or examples once, run that rule again and add the second result to `measurement.md`
- [ ] 9.4 Commit the group

## 10. Release

Files: `smartsa/smartsa/Cargo.toml`
Needs: 1, 2, 3, 4, 5, 6, 7, 8, 9

- [ ] 10.1 Bump `[workspace.package] version` in `smartsa/smartsa/Cargo.toml` to 0.16.0
- [ ] 10.2 Commit the group
