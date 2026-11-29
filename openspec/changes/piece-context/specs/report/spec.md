## MODIFIED Requirements

### Requirement: Findings grouped by file
The text report SHALL start with a header line: the name and version, the check mode, and the counts of files, pieces and rules, and the model. It SHALL then list the findings grouped by file, files in path order, each file after a blank line; within a file, findings in line and column order. Each finding SHALL show its line:column, its severity, the rule id and name, the place it stands in, the quoted code and the reason. The place SHALL be the finding's package, class and function joined by the language's separator, `::` for Rust and `.` for the other languages, leaving out the parts the piece does not have and, for TypeScript, the package, which the file path already shows; a finding with no part SHALL show no place.

#### Scenario: Findings in two files
- **GIVEN** a finished check with two findings in one file and one finding in another file
- **WHEN** the report is written
- **THEN** the report starts with a header line naming smartsa, its version, the mode, the file, piece and rule counts and the model
- **AND** each file path appears once, followed by its findings in line order
- **AND** each finding shows its line and column, its severity, its rule id and name, its quote and its reason

#### Scenario: Positions are aligned
- **GIVEN** a finished check with a finding at line 7 of one file and a finding at line 142 of another file
- **WHEN** the report is written
- **THEN** the severities of both findings start in the same column

#### Scenario: A finding shows its place
- **GIVEN** a finished check with a finding in the Java method total of the class Order in the package com.acme.billing
- **AND** a finding in the Rust method total of the type Order in the module billing::order
- **WHEN** the report is written
- **THEN** the Java finding shows the place com.acme.billing.Order.total
- **AND** the Rust finding shows the place billing::order::Order::total

#### Scenario: A file finding shows its package only
- **GIVEN** a finished check with a finding in a Java file piece of the package com.acme.billing
- **WHEN** the report is written
- **THEN** the finding shows the place com.acme.billing
