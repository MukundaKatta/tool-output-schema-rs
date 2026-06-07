//! Integration tests exercising the public API as an external consumer would.

use serde_json::json;
use tool_output_schema::{FieldSpec, FieldType, SchemaValidator};

/// A realistic LLM tool-output schema: a weather lookup result.
fn weather_validator() -> SchemaValidator {
    let mut v = SchemaValidator::new();
    v.require("location", FieldType::String);
    v.require("temperature_c", FieldType::Number);
    v.require("conditions", FieldType::String);
    v.allow("humidity", FieldType::Number);
    v
}

#[test]
fn well_formed_tool_output_passes() {
    let v = weather_validator();
    let output = json!({
        "location": "San Francisco",
        "temperature_c": 18.5,
        "conditions": "Foggy",
        "humidity": 80
    });
    assert!(v.validate(&output).is_ok());
}

#[test]
fn optional_field_may_be_omitted() {
    let v = weather_validator();
    let output = json!({
        "location": "San Francisco",
        "temperature_c": 18.5,
        "conditions": "Foggy"
    });
    assert!(v.is_valid(&output));
}

#[test]
fn missing_required_fields_are_all_reported() {
    let v = weather_validator();
    let output = json!({ "location": "San Francisco" });
    let err = v.validate(&output).unwrap_err();
    // Both temperature_c and conditions are missing.
    assert_eq!(err.violations.len(), 2);
    let mut fields: Vec<&str> = err.violations.iter().map(|x| x.field.as_str()).collect();
    fields.sort_unstable();
    assert_eq!(fields, vec!["conditions", "temperature_c"]);
}

#[test]
fn type_mismatch_message_names_both_types() {
    let v = weather_validator();
    let output = json!({
        "location": "San Francisco",
        "temperature_c": "warm",
        "conditions": "Foggy"
    });
    let err = v.validate(&output).unwrap_err();
    assert_eq!(err.violations.len(), 1);
    let msg = &err.violations[0].message;
    assert!(
        msg.contains("number"),
        "message should mention expected type: {msg}"
    );
    assert!(
        msg.contains("string"),
        "message should mention actual type: {msg}"
    );
}

#[test]
fn strict_mode_flags_hallucinated_fields() {
    let v = weather_validator().strict();
    let output = json!({
        "location": "San Francisco",
        "temperature_c": 18.5,
        "conditions": "Foggy",
        "wind_speed": 12
    });
    let err = v.validate(&output).unwrap_err();
    assert!(err
        .violations
        .iter()
        .any(|x| x.field == "wind_speed" && x.message.contains("unexpected")));
}

#[test]
fn non_strict_mode_ignores_extra_fields() {
    let v = weather_validator();
    let output = json!({
        "location": "San Francisco",
        "temperature_c": 18.5,
        "conditions": "Foggy",
        "wind_speed": 12
    });
    assert!(v.is_valid(&output));
}

#[test]
fn top_level_non_object_is_rejected() {
    let v = weather_validator();
    let err = v.validate(&json!([1, 2, 3])).unwrap_err();
    assert_eq!(err.violations.len(), 1);
    assert_eq!(err.violations[0].field, "$");
}

#[test]
fn add_with_description_does_not_change_validation() {
    let mut v = SchemaValidator::new();
    v.add(
        "id",
        FieldSpec::required(FieldType::String).with_description("the record identifier"),
    );
    assert!(v.validate(&json!({ "id": "abc" })).is_ok());
    assert!(v.validate(&json!({ "id": 7 })).is_err());
    assert!(v.validate(&json!({})).is_err());
}

#[test]
fn null_field_type_matches_only_null() {
    let mut v = SchemaValidator::new();
    v.require("deleted_at", FieldType::Null);
    assert!(v.is_valid(&json!({ "deleted_at": null })));
    assert!(!v.is_valid(&json!({ "deleted_at": "2024-01-01" })));
}

#[test]
fn any_field_type_accepts_every_json_value() {
    let mut v = SchemaValidator::new();
    v.require("payload", FieldType::Any);
    for value in [
        json!({ "payload": null }),
        json!({ "payload": 1 }),
        json!({ "payload": "x" }),
        json!({ "payload": [1, 2] }),
        json!({ "payload": { "k": "v" } }),
    ] {
        assert!(v.is_valid(&value), "Any should accept {value}");
    }
}

#[test]
fn error_display_joins_all_violations() {
    let v = weather_validator();
    let err = v.validate(&json!({})).unwrap_err();
    let rendered = err.to_string();
    assert!(rendered.starts_with("validation failed:"));
    // Three required fields are missing.
    assert_eq!(rendered.matches("required field missing").count(), 3);
}

#[test]
fn validation_failed_is_std_error() {
    // Confirm ValidationFailed can be used as a boxed std::error::Error.
    fn run(
        v: &SchemaValidator,
        value: &serde_json::Value,
    ) -> Result<(), Box<dyn std::error::Error>> {
        v.validate(value)?;
        Ok(())
    }
    let v = weather_validator();
    assert!(run(&v, &json!({})).is_err());
}
