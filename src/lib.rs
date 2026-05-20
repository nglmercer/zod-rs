#[macro_use]
extern crate napi_derive;

mod arrow_serde;
mod codegen;
mod parser;
mod schema;
mod validators;

use napi::bindgen_prelude::*;
use parking_lot::RwLock;
use parser::validate;
use schema::{BuiltinValidator, JsonValue, ZodSchema};
use serde_json::Value;
use std::sync::Arc;

type SharedSchema = Arc<RwLock<ZodSchema>>;

#[napi]
pub struct ZodSchemaJs {
    inner: SharedSchema,
}

#[napi(object)]
pub struct JsParseResult {
    pub success: bool,
    pub data: Option<Value>,
    pub errors: Option<Vec<JsParseIssue>>,
}

#[napi(object)]
pub struct JsParseIssue {
    pub error_type: String,
    pub message: String,
    pub path: String,
}

impl From<schema::ValidationError> for JsParseIssue {
    fn from(e: schema::ValidationError) -> Self {
        let (etype, msg) = match &e {
            schema::ValidationError::TypeError { expected, got, .. } => ("type_error", format!("Expected {expected}, got {got}")),
            schema::ValidationError::ConstraintViolation { message, .. } => ("constraint_violation", message.clone()),
            schema::ValidationError::MissingField { field } => ("missing_field", format!("Missing field: {field}")),
            schema::ValidationError::UnknownField { field } => ("unknown_field", format!("Unknown field: {field}")),
            schema::ValidationError::Custom { message } => ("custom", message.clone()),
        };
        JsParseIssue { error_type: etype.into(), message: msg, path: e.path() }
    }
}

#[napi]
impl ZodSchemaJs {
    #[napi(constructor)]
    pub fn new(schema_json: String) -> Result<Self> {
        let schema: ZodSchema = serde_json::from_str(&schema_json)
            .map_err(|e| Error::from_reason(format!("Invalid schema: {e}")))?;
        Ok(ZodSchemaJs { inner: Arc::new(RwLock::new(schema)) })
    }

    #[napi]
    pub fn parse(&self, data: Value) -> JsParseResult {
        let schema = self.inner.read();
        match validate(&schema, &data) {
            Ok(val) => JsParseResult { success: true, data: Some(val), errors: None },
            Err(errs) => JsParseResult { success: false, data: None, errors: Some(errs.into_iter().map(Into::into).collect()) },
        }
    }

    #[napi]
    pub fn safe_parse(&self, data: Value) -> JsParseResult {
        self.parse(data)
    }
}

// ── Schema builders ────────────────────────────────

macro_rules! base_z_fn {
    ($name:ident, $body:expr) => {
        #[napi] pub fn $name() -> String { serde_json::to_string(&$body).unwrap() }
    };
}

base_z_fn!(z_string, ZodSchema::string());
base_z_fn!(z_number, ZodSchema::number());
base_z_fn!(z_integer, ZodSchema::integer());
base_z_fn!(z_boolean, ZodSchema::boolean());
base_z_fn!(z_null, ZodSchema::null());
base_z_fn!(z_any, ZodSchema::any());
base_z_fn!(z_unknown, ZodSchema::unknown());

#[napi]
pub fn z_optional(schema_json: String) -> String {
    serde_json::from_str(&schema_json).map(|i: ZodSchema| serde_json::to_string(&ZodSchema::optional(i)).unwrap()).unwrap()
}

#[napi]
pub fn z_nullable(schema_json: String) -> String {
    serde_json::from_str(&schema_json).map(|i: ZodSchema| serde_json::to_string(&ZodSchema::nullable(i)).unwrap()).unwrap()
}

#[napi]
pub fn z_array(schema_json: String) -> String {
    serde_json::from_str(&schema_json).map(|i: ZodSchema| serde_json::to_string(&ZodSchema::array(i)).unwrap()).unwrap()
}

#[napi]
pub fn z_object(fields_json: String) -> String {
    serde_json::from_str::<Vec<(String, String)>>(&fields_json).map(|fields| {
        let parsed: Vec<(String, ZodSchema)> = fields.into_iter().map(|(n, j)| (n, serde_json::from_str(&j).unwrap())).collect();
        serde_json::to_string(&ZodSchema::object(parsed)).unwrap()
    }).unwrap()
}

#[napi]
pub fn z_enum(variants: Vec<String>) -> String { serde_json::to_string(&ZodSchema::enum_of(variants)).unwrap() }

#[napi]
pub fn z_union(schemas_json: Vec<String>) -> String {
    let schemas: Vec<ZodSchema> = schemas_json.iter().map(|j| serde_json::from_str(j).unwrap()).collect();
    serde_json::to_string(&ZodSchema::union(schemas)).unwrap()
}

#[napi]
pub fn z_literal(value_json: String) -> String {
    let v: Value = serde_json::from_str(&value_json).unwrap();
    let jv = match &v {
        Value::String(s) => JsonValue::String(s.clone()),
        Value::Number(n) => JsonValue::Number(n.as_f64().unwrap_or(0.0)),
        Value::Bool(b) => JsonValue::Boolean(*b),
        _ => JsonValue::Null,
    };
    serde_json::to_string(&ZodSchema::literal(jv)).unwrap()
}

// ── Constraint builder ─────────────────────────────

#[napi]
pub fn z_to_integer(schema_json: String) -> String {
    let mut schema: ZodSchema = serde_json::from_str(&schema_json).unwrap();
    schema.type_def = schema::ZodType::Integer;
    serde_json::to_string(&schema).unwrap()
}

#[napi]
pub fn z_add_constraint(schema_json: String, constraint_type: String, value: String) -> String {
    let mut schema: ZodSchema = serde_json::from_str(&schema_json).unwrap();
    match constraint_type.as_str() {
        "min" => schema.min = value.parse().ok(),
        "max" => schema.max = value.parse().ok(),
        "min_length" => schema.min_length = value.parse().ok(),
        "max_length" => schema.max_length = value.parse().ok(),
        "regex" => schema.regex = Some(value),
        "description" => schema.description = Some(value),
        "positive" => schema.positive = Some(true),
        "negative" => schema.negative = Some(true),
        "nonnegative" => schema.nonnegative = Some(true),
        "nonpositive" => schema.nonpositive = Some(true),
        "multiple_of" => schema.multiple_of = value.parse().ok(),
        "finite" => schema.finite = Some(true),
        "safe" => schema.safe = Some(true),
        "nonempty" => schema.nonempty = Some(true),
        "coerce" => schema.coerce = Some(value),
        _ => {}
    }
    serde_json::to_string(&schema).unwrap()
}

#[napi]
pub fn z_set_validator(schema_json: String, validator_type: String, param: Option<String>) -> String {
    let mut schema: ZodSchema = serde_json::from_str(&schema_json).unwrap();
    let v = match validator_type.as_str() {
        "email" => Some(BuiltinValidator::Email),
        "url" => Some(BuiltinValidator::Url),
        "uuid" => Some(BuiltinValidator::Uuid),
        "uuidv4" => Some(BuiltinValidator::UuidV4),
        "uuidv7" => Some(BuiltinValidator::UuidV7),
        "date" => Some(BuiltinValidator::Date),
        "datetime" => Some(BuiltinValidator::DateTime),
        "time" => Some(BuiltinValidator::Time),
        "ipv4" => Some(BuiltinValidator::Ipv4),
        "ipv6" => Some(BuiltinValidator::Ipv6),
        "ip" => Some(BuiltinValidator::Ip),
        "credit_card" => Some(BuiltinValidator::CreditCard),
        "phone" => Some(BuiltinValidator::Phone),
        "hex_color" => Some(BuiltinValidator::HexColor),
        "emoji" => Some(BuiltinValidator::Emoji),
        "base64" => Some(BuiltinValidator::Base64),
        "cuid" => Some(BuiltinValidator::Cuid),
        "cuid2" => Some(BuiltinValidator::Cuid2),
        "nanoid" => Some(BuiltinValidator::NanoId),
        "startsWith" => param.map(BuiltinValidator::StartsWith),
        "endsWith" => param.map(BuiltinValidator::EndsWith),
        "includes" => param.map(BuiltinValidator::Includes),
        _ => None,
    };
    if let Some(v) = v { schema.builtin_validator = Some(v); }
    serde_json::to_string(&schema).unwrap()
}

#[napi]
pub fn z_set_default(schema_json: String, default_json: String) -> String {
    let mut schema: ZodSchema = serde_json::from_str(&schema_json).unwrap();
    if let Ok(val) = serde_json::from_str(&default_json) {
        schema.default_value = Some(val);
    }
    serde_json::to_string(&schema).unwrap()
}

#[napi]
pub fn z_set_catch(schema_json: String, catch_json: String) -> String {
    let mut schema: ZodSchema = serde_json::from_str(&schema_json).unwrap();
    if let Ok(val) = serde_json::from_str(&catch_json) {
        schema.catch_value = Some(val);
    }
    serde_json::to_string(&schema).unwrap()
}

// ── Object operations ──────────────────────────────

fn parse_schema(json: &str) -> ZodSchema { serde_json::from_str(json).unwrap() }

#[napi]
pub fn z_pick(schema_json: String, keys: Vec<String>) -> String {
    let schema = parse_schema(&schema_json);
    let key_refs: Vec<&str> = keys.iter().map(|k| k.as_str()).collect();
    serde_json::to_string(&schema.pick(&key_refs)).unwrap()
}

#[napi]
pub fn z_omit(schema_json: String, keys: Vec<String>) -> String {
    let schema = parse_schema(&schema_json);
    let key_refs: Vec<&str> = keys.iter().map(|k| k.as_str()).collect();
    serde_json::to_string(&schema.omit(&key_refs)).unwrap()
}

#[napi]
pub fn z_partial(schema_json: String) -> String {
    serde_json::to_string(&parse_schema(&schema_json).partial()).unwrap()
}

#[napi]
pub fn z_required(schema_json: String) -> String {
    serde_json::to_string(&parse_schema(&schema_json).required()).unwrap()
}

#[napi]
pub fn z_extend(schema_json: String, fields_json: String) -> String {
    let schema = parse_schema(&schema_json);
    let fields: Vec<(String, String)> = serde_json::from_str(&fields_json).unwrap();
    let parsed: Vec<(String, ZodSchema)> = fields.into_iter().map(|(n, j)| (n, serde_json::from_str(&j).unwrap())).collect();
    serde_json::to_string(&schema.extend(&parsed)).unwrap()
}

// ── Parsing ────────────────────────────────────────

#[napi]
pub fn z_parse(schema_json: String, data_json: String) -> JsParseResult {
    let schema: ZodSchema = match serde_json::from_str(&schema_json) {
        Ok(s) => s,
        Err(e) => return JsParseResult { success: false, data: None, errors: Some(vec![JsParseIssue { error_type: "schema_error".into(), message: format!("Invalid schema: {e}"), path: String::new() }]) },
    };
    let data: Value = match serde_json::from_str(&data_json) {
        Ok(d) => d,
        Err(e) => return JsParseResult { success: false, data: None, errors: Some(vec![JsParseIssue { error_type: "parse_error".into(), message: format!("Invalid JSON: {e}"), path: String::new() }]) },
    };
    match validate(&schema, &data) {
        Ok(val) => JsParseResult { success: true, data: Some(val), errors: None },
        Err(errs) => JsParseResult { success: false, data: None, errors: Some(errs.into_iter().map(Into::into).collect()) },
    }
}

#[napi]
pub fn z_safe_parse(schema_json: String, data_json: String) -> JsParseResult { z_parse(schema_json, data_json) }

// ── Arrow Buffer ───────────────────────────────────

#[napi]
pub fn z_schema_to_buffer(schema_json: String) -> Result<Buffer> {
    let schema: ZodSchema = serde_json::from_str(&schema_json).map_err(|e| Error::from_reason(format!("Schema parse: {e}")))?;
    arrow_serde::zodschema_to_ipc_buffer(&schema).map_err(Error::from_reason).map(|b| b.into())
}

#[napi]
pub fn z_schema_from_buffer(buffer: Buffer) -> Result<String> {
    let schema = arrow_serde::ipc_buffer_to_zodschema(&buffer).map_err(Error::from_reason)?;
    serde_json::to_string(&schema).map_err(|e| Error::from_reason(format!("Serialization: {e}")))
}

// ── Arrow Data Encoding ──────────────────────────

#[napi]
pub fn z_encode_to_arrow(data_json: String, schema_json: String) -> Result<Buffer> {
    let schema: ZodSchema = serde_json::from_str(&schema_json)
        .map_err(|e| Error::from_reason(format!("Schema parse: {e}")))?;
    let data: serde_json::Value = serde_json::from_str(&data_json)
        .map_err(|e| Error::from_reason(format!("Data parse: {e}")))?;
    let buf = arrow_serde::json_to_arrow_ipc(&data, &schema)
        .map_err(Error::from_reason)?;
    Ok(buf.into())
}

#[napi]
pub fn z_decode_from_arrow(buffer: Buffer) -> Result<String> {
    let val = arrow_serde::arrow_ipc_to_json(&buffer)
        .map_err(Error::from_reason)?;
    serde_json::to_string(&val)
        .map_err(|e| Error::from_reason(format!("Serialization: {e}")))
}

#[napi]
pub fn z_get_arrow_schema(schema_json: String) -> Result<String> {
    let schema: ZodSchema = serde_json::from_str(&schema_json)
        .map_err(|e| Error::from_reason(format!("Schema parse: {e}")))?;
    arrow_serde::arrow_schema_to_json(&schema)
        .map_err(Error::from_reason)
}

// ── Codegen ────────────────────────────────────────

#[napi]
pub fn z_generate_types(schema_json: String, type_name: String) -> String {
    match serde_json::from_str::<ZodSchema>(&schema_json) {
        Ok(s) => codegen::generate_typescript(&s, &type_name),
        Err(e) => format!("// Error: {e}"),
    }
}

#[napi]
pub fn z_schema_to_json_schema(schema_json: String) -> Result<String> {
    let schema: ZodSchema = serde_json::from_str(&schema_json).map_err(|e| Error::from_reason(format!("Schema parse: {e}")))?;
    serde_json::to_string_pretty(&codegen::generate_json_schema(&schema)).map_err(|e| Error::from_reason(format!("Serialization: {e}")))
}

// ── Legacy types ───────────────────────────────────

#[napi(object)]
#[derive(Clone)]
pub struct JsValidationResult { pub success: bool, pub data: Option<String>, pub errors: Option<Vec<JsValidationError>> }

#[napi(object)]
#[derive(Clone)]
pub struct JsValidationError { pub error_type: String, pub message: String, pub path: String }
