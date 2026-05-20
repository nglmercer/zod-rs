use serde_json::Value;
use crate::schema::{ZodSchema, ZodType, JsonValue, ValidationError};
use crate::validators;

pub fn validate(schema: &ZodSchema, value: &Value) -> Result<Value, Vec<ValidationError>> {
    let mut errors = Vec::new();
    let val = validate_inner(schema, value, "", &mut errors);
    if errors.is_empty() {
        Ok(val.unwrap_or(value.clone()))
    } else {
        Err(errors)
    }
}

fn err_type(expected: &str, got: &str, path: &str) -> ValidationError {
    ValidationError::TypeError { expected: expected.into(), got: got.into(), path: path.into() }
}

fn err_c(msg: String, path: &str) -> ValidationError {
    ValidationError::ConstraintViolation { message: msg, path: path.into() }
}

fn type_of(value: &Value) -> String {
    match value {
        Value::Null => "null".to_string(),
        Value::Bool(_) => "boolean".to_string(),
        Value::Number(n) => { if n.is_i64() || n.is_u64() { "integer".into() } else { "number".into() } }
        Value::String(_) => "string".to_string(),
        Value::Array(_) => "array".to_string(),
        Value::Object(_) => "object".to_string(),
    }
}

fn validate_inner(schema: &ZodSchema, value: &Value, path: &str, errors: &mut Vec<ValidationError>) -> Option<Value> {
    let value = if value.is_null() && schema.default_value.is_some() {
        schema.default_value.clone().unwrap()
    } else {
        value.clone()
    };

    // Coerce if needed
    let value = if let Some(coerce) = &schema.coerce {
        match coerce.as_str() {
            "string" => Value::String(match value {
                Value::String(ref s) => s.clone(),
                Value::Number(n) => n.to_string(),
                Value::Bool(b) => b.to_string(),
                Value::Null => String::new(),
                _ => return Some(value.clone()),
            }),
            "number" => match value {
                Value::Number(_) => value.clone(),
                Value::String(ref s) => {
                    if let Ok(n) = s.parse::<f64>() { Value::Number(serde_json::Number::from_f64(n).unwrap_or(serde_json::Number::from(0))) }
                    else { return Some(value.clone()); }
                }
                Value::Bool(true) => Value::Number(serde_json::Number::from(1)),
                Value::Bool(false) => Value::Number(serde_json::Number::from(0)),
                _ => return Some(value.clone()),
            },
            "boolean" => match value {
                Value::Bool(_) => value.clone(),
                Value::String(ref s) => Value::Bool(s == "true" || s == "1" || s == "yes"),
                Value::Number(n) => Value::Bool(n.as_f64().is_some_and(|f| f != 0.0)),
                _ => return Some(value.clone()),
            },
            _ => value.clone(),
        }
    } else { value.clone() };

    match &schema.type_def {
        ZodType::String => {
            if let Value::String(s) = &value {
                check_string_constraints(schema, s, path, errors);
                if let Some(v) = &schema.builtin_validator {
                    if let Some(msg) = validators::validate_builtin(v, s) {
                        errors.push(err_c(msg, path));
                    }
                }
            } else {
                errors.push(err_type("string", &type_of(&value), path));
            }
        }
        ZodType::Number | ZodType::Integer => {
            if let Value::Number(n) = &value {
                let f = n.as_f64().unwrap_or(0.0);
                if matches!(schema.type_def, ZodType::Integer) && f.fract() != 0.0 {
                    errors.push(err_type("integer", "float", path)); return None;
                }
                if let Some(min) = schema.min { if f < min { errors.push(err_c(format!("{f} < min {min}"), path)); } }
                if let Some(max) = schema.max { if f > max { errors.push(err_c(format!("{f} > max {max}"), path)); } }
                if schema.positive == Some(true) && f <= 0.0 { errors.push(err_c("must be positive".into(), path)); }
                if schema.negative == Some(true) && f >= 0.0 { errors.push(err_c("must be negative".into(), path)); }
                if schema.nonnegative == Some(true) && f < 0.0 { errors.push(err_c("must be non-negative".into(), path)); }
                if schema.nonpositive == Some(true) && f > 0.0 { errors.push(err_c("must be non-positive".into(), path)); }
                if let Some(m) = schema.multiple_of { if f % m != 0.0 { errors.push(err_c(format!("{f} not multiple of {m}"), path)); } }
                if schema.finite == Some(true) && !f.is_finite() { errors.push(err_c("must be finite".into(), path)); }
                if schema.safe == Some(true)
                    && !(-(2i64.pow(53)) + 1..=2i64.pow(53) - 1).contains(&(f as i64)) {
                        errors.push(err_c("must be safe integer".into(), path));
                    }
            } else {
                let expected = if matches!(schema.type_def, ZodType::Integer) { "integer" } else { "number" };
                errors.push(err_type(expected, &type_of(&value), path));
            }
        }
        ZodType::Boolean => {
            if !value.is_boolean() { errors.push(err_type("boolean", &type_of(&value), path)); }
        }
        ZodType::Null => {
            if !value.is_null() { errors.push(err_type("null", &type_of(&value), path)); }
        }
        ZodType::Optional(inner) => {
            if value.is_null() { return None; }
            return validate_inner(inner, &value, path, errors);
        }
        ZodType::Nullable(inner) => {
            if value.is_null() { return None; }
            return validate_inner(inner, &value, path, errors);
        }
        ZodType::Array(inner) => {
            if let Value::Array(arr) = &value {
                if schema.nonempty == Some(true) && arr.is_empty() { errors.push(err_c("array must be non-empty".into(), path)); }
                if let Some(min) = schema.min_length { if arr.len() < min { errors.push(err_c(format!("len {} < min {min}", arr.len()), path)); } }
                if let Some(max) = schema.max_length { if arr.len() > max { errors.push(err_c(format!("len {} > max {max}", arr.len()), path)); } }
                for (i, item) in arr.iter().enumerate() {
                    validate_inner(inner, item, &format!("{path}[{i}]"), errors);
                }
            } else {
                errors.push(err_type("array", &type_of(&value), path));
            }
        }
        ZodType::Object(fields) => {
            if let Value::Object(obj) = &value {
                for (field_name, field_schema) in fields {
                    let fp = if path.is_empty() { field_name.clone() } else { format!("{path}.{field_name}") };
                    match obj.get(field_name) {
                        Some(val) => { validate_inner(field_schema, val, &fp, errors); }
                        None => {
                            let is_optional = matches!(&field_schema.type_def, ZodType::Optional(_) | ZodType::Nullable(_));
                            if !is_optional {
                                errors.push(ValidationError::MissingField { field: field_name.clone() });
                            }
                        }
                    }
                }
            } else {
                errors.push(err_type("object", &type_of(&value), path));
            }
        }
        ZodType::Enum(variants) => {
            if let Value::String(s) = &value {
                if !variants.contains(s) { errors.push(err_c(format!("'{s}' not in enum {variants:?}"), path)); }
            } else { errors.push(err_type("string", &type_of(&value), path)); }
        }
        ZodType::Union(choices) => {
            let mut matched = false;
            for choice in choices {
                let mut ie = Vec::new();
                validate_inner(choice, &value, path, &mut ie);
                if ie.is_empty() { matched = true; break; }
            }
            if !matched { errors.push(err_c("no union variant matched".into(), path)); }
        }
        ZodType::Literal(lit) => {
            let matches = match (lit, &value) {
                (JsonValue::String(s), Value::String(v)) => s == v,
                (JsonValue::Number(n), Value::Number(v)) => v.as_f64().is_some_and(|vf| (vf - n).abs() < f64::EPSILON),
                (JsonValue::Boolean(b), Value::Bool(v)) => b == v,
                (JsonValue::Null, Value::Null) => true,
                _ => false,
            };
            if !matches { errors.push(err_c(format!("not literal {lit:?}"), path)); }
        }
        ZodType::Any | ZodType::Unknown => {}
    }

    if let Some(custom) = &schema.custom_validator {
        errors.push(ValidationError::Custom { message: format!("custom '{custom}' failed") });
    }

    // Catch value replaces on error
    if !errors.is_empty() {
        if let Some(catch_val) = &schema.catch_value {
            if is_catchable_error(errors) {
                errors.clear();
                return Some(catch_val.clone());
            }
        }
    }

    Some(value.clone())
}

fn is_catchable_error(errors: &[ValidationError]) -> bool {
    errors.iter().any(|e| matches!(e, ValidationError::TypeError { .. } | ValidationError::ConstraintViolation { .. } | ValidationError::MissingField { .. }))
}

fn check_string_constraints(schema: &ZodSchema, s: &str, path: &str, errors: &mut Vec<ValidationError>) {
    if schema.nonempty == Some(true) && s.is_empty() { errors.push(err_c("string must be non-empty".into(), path)); }
    if let Some(min) = schema.min_length { if s.len() < min { errors.push(err_c(format!("len {} < min {min}", s.len()), path)); } }
    if let Some(max) = schema.max_length { if s.len() > max { errors.push(err_c(format!("len {} > max {max}", s.len()), path)); } }
    if let Some(pattern) = &schema.regex {
        if let Ok(re) = regex_lite::Regex::new(pattern) {
            if !re.is_match(s) { errors.push(err_c(format!("no match: {pattern}"), path)); }
        }
    }
}
