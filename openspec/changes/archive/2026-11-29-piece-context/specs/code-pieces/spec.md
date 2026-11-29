## ADDED Requirements

### Requirement: A piece knows where it stands
Every piece SHALL carry, from the parser and the file path alone and never from the model, its path, package, class, function, signature, scope, first and last line and changed lines. The class SHALL be the chain of the types that hold it, outermost first. The signature SHALL be the declaration without body, doc comments, annotations, attributes or decorators, its white space collapsed. A fact the language or scope does not have SHALL be empty.

#### Scenario: A method's facts in each language
- **GIVEN** a git repository with one Java, Go, Rust, Python and TypeScript file, each holding a method of a type
- **AND** a commit that changes one line inside that method in each file
- **WHEN** the user checks the last commit with a method rule for all five languages
- **THEN** for each method the model receives its path, its package, its type as the class, its name as the function and its signature

#### Scenario: A nested class gives the full chain
- **GIVEN** a Java method total inside the class Inner nested in the class Outer
- **WHEN** a changed line in total is cut
- **THEN** the method piece's class is Outer.Inner and its function is total

### Requirement: The package of a piece per language
The package SHALL be the Java package declaration, the Go package clause, the Rust module path built from the file path below `src/`, the Python module built from the file path below a leading `src/`, and the TypeScript file path without its extension.

#### Scenario: Package per language
- **GIVEN** a Java file declaring the package com.acme.billing, a Go file declaring the package billing, a Rust file at src/billing/order.rs, a Python file at src/acme/billing/order.py and a TypeScript file at src/billing/order.ts
- **WHEN** a changed method of each file is cut
- **THEN** the packages are com.acme.billing, billing, billing::order, acme.billing.order and src/billing/order

### Requirement: Class and function per scope
A method piece SHALL have its enclosing type chain as its class and its own name as its function; a Go method SHALL have its receiver type as its class. A class piece SHALL have its own chain as its class and no function or signature. A file piece SHALL have no class, function or signature. A diff piece SHALL take the class, function and signature of the innermost method or class that holds its first line.

#### Scenario: A diff piece takes its method's facts
- **GIVEN** a changed line inside the Java method total of the class Order
- **WHEN** the diff piece of that line is cut
- **THEN** its class is Order, its function is total and its signature is the signature of total

#### Scenario: A Go method's class is its receiver
- **GIVEN** a Go method Total with the receiver (o *Order)
- **WHEN** a changed line in Total is cut
- **THEN** the method piece's class is Order and its signature is func (o *Order) Total() int

#### Scenario: A file piece has no class or function
- **GIVEN** a changed Java file with one class
- **WHEN** the file piece is cut
- **THEN** its path and package are set and its class, function and signature are empty
