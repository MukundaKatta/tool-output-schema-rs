# tool-output-schema

[![CI](https://github.com/MukundaKatta/tool-output-schema-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/MukundaKatta/tool-output-schema-rs/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](#license)

Validate and enforce a lightweight schema on JSON tool outputs — built for
checking the structured results that LLM agents return from tool/function
calls.

LLMs frequently return JSON that is *almost* right: a missing field, a number
where a string was expected, or an extra "hallucinated" key. This crate gives
you a tiny, dependency-light way to declare the shape you expect and get back a
clear list of every violation, so your agent can retry, repair, or reject the
output deterministically.

## Why

- **Tiny surface area.** One struct (`SchemaValidator`), a handful of methods,
  and an enum of field types. No proc macros, no DSL to learn.
- **Single dependency.** Only [`serde_json`].
- **Collects all errors.** `validate` reports *every* problem at once instead of
  failing on the first, which is exactly what you want when feeding feedback
  back to a model.
- **Strict mode.** Optionally reject fields that are not part of the schema —
  useful for catching extraneous keys an LLM invented.

## Installation

Add it to your `Cargo.toml`:

```toml
[dependencies]
tool-output-schema = "0.1"
serde_json = "1"
```

## Usage

```rust
use serde_json::json;
use tool_output_schema::{FieldType, SchemaValidator};

// Describe the shape you expect from a tool call.
let mut schema = SchemaValidator::new();
schema.require("location", FieldType::String);
schema.require("temperature_c", FieldType::Number);
schema.allow("humidity", FieldType::Number); // optional

// A well-formed tool output validates cleanly.
let good = json!({
    "location": "San Francisco",
    "temperature_c": 18.5
});
assert!(schema.validate(&good).is_ok());

// A malformed one reports every problem.
let bad = json!({ "temperature_c": "warm" });
let err = schema.validate(&bad).unwrap_err();
for violation in &err.violations {
    println!("{violation}");
}
// location: required field missing
// temperature_c: expected number got string
```

### Strict mode

Use `strict()` to reject keys that are not declared in the schema:

```rust
use serde_json::json;
use tool_output_schema::{FieldType, SchemaValidator};

let mut schema = SchemaValidator::new().strict();
schema.require("answer", FieldType::String);

let output = json!({ "answer": "42", "made_up_field": true });
let err = schema.validate(&output).unwrap_err();
assert!(err.violations.iter().any(|v| v.field == "made_up_field"));
```

### Describing fields

`FieldSpec` lets you build specs directly and attach a human-readable
description (handy for generating documentation or prompts):

```rust
use tool_output_schema::{FieldSpec, FieldType, SchemaValidator};

let mut schema = SchemaValidator::new();
schema.add(
    "id",
    FieldSpec::required(FieldType::String).with_description("the record identifier"),
);
```

## API

### `FieldType`

The set of JSON value kinds a field may hold:

| Variant   | Matches                          |
| --------- | -------------------------------- |
| `String`  | JSON strings                     |
| `Number`  | JSON numbers (integer or float)  |
| `Boolean` | `true` / `false`                 |
| `Array`   | JSON arrays                      |
| `Object`  | JSON objects                     |
| `Null`    | `null`                           |
| `Any`     | any JSON value                   |

### `SchemaValidator`

| Method                              | Description                                                        |
| ----------------------------------- | ----------------------------------------------------------------- |
| `new()`                             | Create an empty, non-strict validator.                            |
| `strict()`                          | Enable strict mode (rejects undeclared fields); chainable.        |
| `require(name, type)`               | Register a required field of the given type.                      |
| `allow(name, type)`                 | Register an optional field of the given type.                     |
| `add(name, spec)`                   | Register a field from a `FieldSpec` directly.                     |
| `validate(&value) -> Result<(), ValidationFailed>` | Validate a value, collecting all violations.       |
| `is_valid(&value) -> bool`          | Convenience boolean form of `validate`.                           |

### `FieldSpec`

Describes one field: its `field_type`, whether it is `required`, and an optional
`description`. Construct with `FieldSpec::required(type)` /
`FieldSpec::optional(type)` and optionally `.with_description("…")`.

### `ValidationFailed` and `Violation`

`validate` returns `Err(ValidationFailed)` when anything is wrong.
`ValidationFailed` implements `std::error::Error` and `Display`, and holds a
`Vec<Violation>`. Each `Violation` has a `field` (the offending key, or `$` for
a non-object top-level value) and a `message`.

## Development

```sh
cargo build
cargo test          # unit + integration + doc tests
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

CI runs all of the above on every push and pull request.

## License

Licensed under the [MIT License](https://opensource.org/licenses/MIT).
