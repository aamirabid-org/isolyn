//! The published JSON schema and a minimal validator for it.

use crate::support::*;

pub(crate) fn schema() -> &'static Value {
    static SCHEMA: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    SCHEMA.get_or_init(|| {
        serde_json::from_str(include_str!("../../docs/api/isolyn-v1.schema.json")).unwrap()
    })
}

/// Validates a document against a definition in the published schema. Only
/// the keywords the schema uses are implemented.
pub(crate) fn validate(definition: &str, value: &Value) {
    fn check(rule: &Value, value: &Value, at: &str, errors: &mut Vec<String>) {
        if let Some(reference) = rule["$ref"].as_str() {
            let name = reference.strip_prefix("#/$defs/").unwrap();
            let target = &schema()["$defs"][name];
            assert!(target.is_object(), "unknown definition {name}");
            check(target, value, at, errors);
        }
        if let Some(options) = rule["enum"].as_array()
            && !options.contains(value)
        {
            errors.push(format!("{at}: {value} is not one of {options:?}"));
        }
        if let Some(kind) = rule["type"].as_str() {
            let matches = match kind {
                "object" => value.is_object(),
                "array" => value.is_array(),
                "string" => value.is_string(),
                "integer" => value.is_i64() || value.is_u64(),
                "boolean" => value.is_boolean(),
                other => panic!("unsupported type {other}"),
            };
            if !matches {
                errors.push(format!("{at}: {value} is not {kind}"));
                return;
            }
        }
        if let (Some(minimum), Some(number)) = (rule["minimum"].as_i64(), value.as_i64())
            && number < minimum
        {
            errors.push(format!("{at}: {number} < {minimum}"));
        }
        if let Some(text) = value.as_str() {
            let length = text.chars().count() as u64;
            if rule["minLength"].as_u64().is_some_and(|min| length < min)
                || rule["maxLength"].as_u64().is_some_and(|max| length > max)
            {
                errors.push(format!("{at}: length {length} out of bounds"));
            }
        }
        if let Some(items) = value.as_array() {
            if rule["minItems"]
                .as_u64()
                .is_some_and(|min| (items.len() as u64) < min)
                || rule["maxItems"]
                    .as_u64()
                    .is_some_and(|max| items.len() as u64 > max)
            {
                errors.push(format!("{at}: {} items out of bounds", items.len()));
            }
            if rule.get("items").is_some() {
                for (i, item) in items.iter().enumerate() {
                    check(&rule["items"], item, &format!("{at}[{i}]"), errors);
                }
            }
        }
        if let Some(object) = value.as_object() {
            for required in rule["required"].as_array().into_iter().flatten() {
                if !object.contains_key(required.as_str().unwrap()) {
                    errors.push(format!("{at}: missing {required}"));
                }
            }
            for (key, field) in object {
                match rule["properties"].get(key) {
                    Some(property) => check(property, field, &format!("{at}.{key}"), errors),
                    None if rule["additionalProperties"] == false => {
                        errors.push(format!("{at}: unexpected field {key}"))
                    }
                    None => {}
                }
            }
        }
    }
    let rule = &schema()["$defs"][definition];
    assert!(rule.is_object(), "unknown definition {definition}");
    let mut errors = Vec::new();
    check(rule, value, definition, &mut errors);
    assert!(errors.is_empty(), "{errors:#?}\n{value}");
}

#[test]
pub(crate) fn schema_validation_rejects_contract_violations() {
    let decision = json!({"selected": null, "candidates": [
        {"runtime": "wasmtime", "status": "unavailable"},
        {"runtime": "gvisor", "status": "unavailable"}]});
    validate(
        "Rejection",
        &json!({"error": {"code": "queue_full", "message": "full"}}),
    );
    for (definition, document) in [
        (
            "Rejection",
            json!({"error": {"code": "queue_full", "message": "full"}, "extra": 1}),
        ),
        (
            "Rejection",
            json!({"error": {"code": "queue_overflow", "message": "full"}}),
        ),
        ("Rejection", json!({"error": {"code": "queue_full"}})),
        (
            "SelectionResult",
            json!({"decision": {"selected": "docker", "candidates": []}}),
        ),
        (
            "ExecutionRequest",
            json!({"workload": "echo", "limits": {"timeout_ms": -1}}),
        ),
        ("ExecutionRequest", json!({"workload": ""})),
        (
            "ExecutionResult",
            json!({"execution_id": "1", "workload": "echo", "decision": decision,
                                   "outcome": "succeeded", "admission_us": "5"}),
        ),
    ] {
        let result = std::panic::catch_unwind(|| validate(definition, &document));
        assert!(result.is_err(), "{definition} accepted {document}");
    }
}

/// Validates a CLI or HTTP execution response by its status.
pub(crate) fn validate_response(status: u16, body: &Value) {
    validate(
        if status == 200 {
            "ExecutionResult"
        } else {
            "Rejection"
        },
        body,
    );
}
