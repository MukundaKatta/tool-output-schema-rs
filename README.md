# tool-output-schema

A small, dependency-light Rust library for validating and enforcing a JSON schema
on the outputs returned by LLM tools / function calls.

When an agent invokes a tool, the model is expected to return structured JSON. In
practice those outputs drift: required fields go missing, types come back wrong
(a number as a string), or extra unexpected keys sneak in. `tool-output-schema`
lets you declare the shape you expect and validate JSON values against it, surfacing
precise, per-field violations.

## Features

- Declare required and optional fields with expected types.
- Supported field types: `String`, `Number`, `Boolean`, `Array`, `Object`, `Null`,
  and `Any`.
- Optional **strict mode** that rejects fields not present in the schema.
- Detailed `Violation` reporting (field name plus a human-readable message).
- A `ValidationFailed` error type that implements `std::error::Error` and `Display`.
- Built on top of `serde_json` with no other runtime dependencies.

## Installation

Add the crate to your `Cargo.toml`:

```toml
[dependencies]
tool-output-schema = "0.1"
serde_json = "1"
```

## Usage

```rust
use tool_output_schema::{SchemaValidator, FieldType};
use serde_json::json;

let mut v = SchemaValidator::new();
v.require("name", FieldType::String);
v.require("age", FieldType::Number);

let result = v.validate(&json!({"name": "Alice", "age": 30}));
assert!(result.is_ok());
```

### Optional fields

```rust
use tool_output_schema::{SchemaValidator, FieldType};
use serde_json::json;

let mut v = SchemaValidator::new();
v.require("name", FieldType::String);
v.allow("note", FieldType::String); // optional, but typed when present

assert!(v.validate(&json!({"name": "Bob"})).is_ok());
assert!(v.validate(&json!({"name": "Bob", "note": 42})).is_err());
```

### Strict mode

Strict mode treats any field that is not declared in the schema as a violation:

```rust
use tool_output_schema::{SchemaValidator, FieldType};
use serde_json::json;

let mut v = SchemaValidator::new().strict();
v.require("name", FieldType::String);

// "extra" is not in the schema, so this fails in strict mode.
assert!(v.validate(&json!({"name": "Bob", "extra": true})).is_err());
```

### Inspecting violations

```rust
use tool_output_schema::{SchemaValidator, FieldType};
use serde_json::json;

let mut v = SchemaValidator::new();
v.require("age", FieldType::Number);

if let Err(failed) = v.validate(&json!({"age": "thirty"})) {
    for violation in &failed.violations {
        eprintln!("{}", violation); // e.g. "age: expected number got string"
    }
}
```

### Field specs with descriptions

```rust
use tool_output_schema::{SchemaValidator, FieldSpec, FieldType};

let mut v = SchemaValidator::new();
v.add("note", FieldSpec::optional(FieldType::String).with_description("a note"));
```

## API overview

- `SchemaValidator::new()` / `SchemaValidator::default()` — create a validator.
- `.strict()` — enable strict mode (rejects undeclared fields).
- `.require(name, type)` — add a required field.
- `.allow(name, type)` — add an optional field.
- `.add(name, FieldSpec)` — add a field spec directly.
- `.validate(&value) -> Result<(), ValidationFailed>` — validate a JSON value.
- `.is_valid(&value) -> bool` — convenience boolean check.

## Building and testing

```sh
cargo build
cargo test
```

## Tech stack

- **Language:** Rust (edition 2021)
- **Dependency:** [`serde_json`](https://crates.io/crates/serde_json)

## License

Licensed under the MIT License.
