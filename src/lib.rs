/*!
tool-output-schema: validate JSON tool outputs against a schema.

```rust
use tool_output_schema::{SchemaValidator, FieldSpec, FieldType};
use serde_json::json;

let mut v = SchemaValidator::new();
v.require("name", FieldType::String);
v.require("age", FieldType::Number);
let result = v.validate(&json!({"name": "Alice", "age": 30}));
assert!(result.is_ok());
```
*/

use serde_json::Value;
use std::collections::HashMap;
use std::fmt;

/// Supported field types for schema validation.
#[derive(Debug, Clone, PartialEq)]
pub enum FieldType {
    String,
    Number,
    Boolean,
    Array,
    Object,
    Null,
    Any,
}

impl FieldType {
    fn matches(&self, v: &Value) -> bool {
        match (self, v) {
            (FieldType::String, Value::String(_)) => true,
            (FieldType::Number, Value::Number(_)) => true,
            (FieldType::Boolean, Value::Bool(_)) => true,
            (FieldType::Array, Value::Array(_)) => true,
            (FieldType::Object, Value::Object(_)) => true,
            (FieldType::Null, Value::Null) => true,
            (FieldType::Any, _) => true,
            _ => false,
        }
    }

    fn name(&self) -> &str {
        match self {
            FieldType::String => "string",
            FieldType::Number => "number",
            FieldType::Boolean => "boolean",
            FieldType::Array => "array",
            FieldType::Object => "object",
            FieldType::Null => "null",
            FieldType::Any => "any",
        }
    }
}

/// A field specification in the schema.
#[derive(Debug, Clone)]
pub struct FieldSpec {
    pub field_type: FieldType,
    pub required: bool,
    pub description: Option<String>,
}

impl FieldSpec {
    pub fn required(t: FieldType) -> Self {
        Self { field_type: t, required: true, description: None }
    }

    pub fn optional(t: FieldType) -> Self {
        Self { field_type: t, required: false, description: None }
    }

    pub fn with_description(mut self, desc: &str) -> Self {
        self.description = Some(desc.to_string());
        self
    }
}

/// A validation violation.
#[derive(Debug, Clone)]
pub struct Violation {
    pub field: String,
    pub message: String,
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.field, self.message)
    }
}

/// Returned when validation fails.
#[derive(Debug)]
pub struct ValidationFailed {
    pub violations: Vec<Violation>,
}

impl fmt::Display for ValidationFailed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let msgs: Vec<String> = self.violations.iter().map(|v| v.to_string()).collect();
        write!(f, "validation failed: {}", msgs.join("; "))
    }
}

impl std::error::Error for ValidationFailed {}

/// Validates a JSON object against a set of field specs.
#[derive(Debug, Default)]
pub struct SchemaValidator {
    fields: HashMap<String, FieldSpec>,
    /// If true, extra fields not in schema are violations.
    strict: bool,
}

impl SchemaValidator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn strict(mut self) -> Self {
        self.strict = true;
        self
    }

    /// Add a required field.
    pub fn require(&mut self, name: &str, t: FieldType) {
        self.fields.insert(name.to_string(), FieldSpec::required(t));
    }

    /// Add an optional field.
    pub fn allow(&mut self, name: &str, t: FieldType) {
        self.fields.insert(name.to_string(), FieldSpec::optional(t));
    }

    /// Add a field spec directly.
    pub fn add(&mut self, name: &str, spec: FieldSpec) {
        self.fields.insert(name.to_string(), spec);
    }

    /// Validate a JSON value.
    pub fn validate(&self, value: &Value) -> Result<(), ValidationFailed> {
        let obj = match value.as_object() {
            Some(o) => o,
            None => {
                return Err(ValidationFailed {
                    violations: vec![Violation { field: "$".to_string(), message: "expected an object".to_string() }],
                });
            }
        };

        let mut violations = Vec::new();

        // Check required fields and type mismatches.
        for (name, spec) in &self.fields {
            match obj.get(name) {
                None if spec.required => {
                    violations.push(Violation { field: name.clone(), message: "required field missing".to_string() });
                }
                Some(v) if !spec.field_type.matches(v) => {
                    violations.push(Violation {
                        field: name.clone(),
                        message: format!("expected {} got {}", spec.field_type.name(), value_type_name(v)),
                    });
                }
                _ => {}
            }
        }

        // Strict mode: extra fields are violations.
        if self.strict {
            for key in obj.keys() {
                if !self.fields.contains_key(key) {
                    violations.push(Violation { field: key.clone(), message: "unexpected field".to_string() });
                }
            }
        }

        if violations.is_empty() { Ok(()) } else { Err(ValidationFailed { violations }) }
    }

    /// True if value is valid.
    pub fn is_valid(&self, value: &Value) -> bool {
        self.validate(value).is_ok()
    }
}

fn value_type_name(v: &Value) -> &'static str {
    match v {
        Value::String(_) => "string",
        Value::Number(_) => "number",
        Value::Bool(_) => "boolean",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
        Value::Null => "null",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn valid_object() {
        let mut v = SchemaValidator::new();
        v.require("name", FieldType::String);
        v.require("age", FieldType::Number);
        assert!(v.validate(&json!({"name": "Alice", "age": 30})).is_ok());
    }

    #[test]
    fn missing_required_field() {
        let mut v = SchemaValidator::new();
        v.require("name", FieldType::String);
        let r = v.validate(&json!({}));
        assert!(r.is_err());
        let e = r.unwrap_err();
        assert!(e.violations[0].field == "name");
    }

    #[test]
    fn wrong_type() {
        let mut v = SchemaValidator::new();
        v.require("age", FieldType::Number);
        let r = v.validate(&json!({"age": "thirty"}));
        assert!(r.is_err());
    }

    #[test]
    fn optional_field_absent_ok() {
        let mut v = SchemaValidator::new();
        v.allow("note", FieldType::String);
        assert!(v.validate(&json!({})).is_ok());
    }

    #[test]
    fn optional_field_present_wrong_type() {
        let mut v = SchemaValidator::new();
        v.allow("note", FieldType::String);
        let r = v.validate(&json!({"note": 42}));
        assert!(r.is_err());
    }

    #[test]
    fn non_object_input_fails() {
        let v = SchemaValidator::new();
        assert!(v.validate(&json!([1, 2, 3])).is_err());
    }

    #[test]
    fn strict_mode_rejects_extra_fields() {
        let mut v = SchemaValidator::new().strict();
        v.require("name", FieldType::String);
        let r = v.validate(&json!({"name": "Bob", "extra": true}));
        assert!(r.is_err());
    }

    #[test]
    fn non_strict_extra_fields_ok() {
        let mut v = SchemaValidator::new();
        v.require("name", FieldType::String);
        assert!(v.validate(&json!({"name": "Bob", "extra": true})).is_ok());
    }

    #[test]
    fn field_type_any_matches_all() {
        let mut v = SchemaValidator::new();
        v.require("x", FieldType::Any);
        assert!(v.validate(&json!({"x": 1})).is_ok());
        assert!(v.validate(&json!({"x": "hello"})).is_ok());
        assert!(v.validate(&json!({"x": []})).is_ok());
    }

    #[test]
    fn boolean_field() {
        let mut v = SchemaValidator::new();
        v.require("ok", FieldType::Boolean);
        assert!(v.validate(&json!({"ok": true})).is_ok());
        assert!(v.validate(&json!({"ok": 1})).is_err());
    }

    #[test]
    fn array_field() {
        let mut v = SchemaValidator::new();
        v.require("items", FieldType::Array);
        assert!(v.validate(&json!({"items": [1, 2]})).is_ok());
        assert!(v.validate(&json!({"items": {}})).is_err());
    }

    #[test]
    fn object_field() {
        let mut v = SchemaValidator::new();
        v.require("meta", FieldType::Object);
        assert!(v.validate(&json!({"meta": {}})).is_ok());
    }

    #[test]
    fn violation_display() {
        let viol = Violation { field: "name".to_string(), message: "missing".to_string() };
        assert!(viol.to_string().contains("name"));
    }

    #[test]
    fn error_display() {
        let e = ValidationFailed {
            violations: vec![Violation { field: "x".to_string(), message: "bad".to_string() }],
        };
        assert!(e.to_string().contains("validation failed"));
    }

    #[test]
    fn is_valid_shortcut() {
        let mut v = SchemaValidator::new();
        v.require("n", FieldType::Number);
        assert!(v.is_valid(&json!({"n": 5})));
        assert!(!v.is_valid(&json!({"n": "five"})));
    }

    #[test]
    fn add_spec_with_description() {
        let mut v = SchemaValidator::new();
        v.add("note", FieldSpec::optional(FieldType::String).with_description("a note"));
        assert!(v.validate(&json!({})).is_ok());
    }
}
