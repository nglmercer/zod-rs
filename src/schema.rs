use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ZodType {
    String,
    Number,
    Integer,
    Boolean,
    Null,
    Optional(Box<ZodSchema>),
    Nullable(Box<ZodSchema>),
    Array(Box<ZodSchema>),
    Object(Vec<(String, ZodSchema)>),
    Enum(Vec<String>),
    Union(Vec<ZodSchema>),
    Literal(JsonValue),
    Any,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum JsonValue {
    String(String),
    Number(f64),
    Boolean(bool),
    Null,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BuiltinValidator {
    Email,
    Url,
    Uuid,
    UuidV4,
    UuidV7,
    Date,
    DateTime,
    Time,
    Ipv4,
    Ipv6,
    Ip,
    CreditCard,
    Phone,
    HexColor,
    Emoji,
    Base64,
    Cuid,
    Cuid2,
    NanoId,
    StartsWith(String),
    EndsWith(String),
    Includes(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZodSchema {
    pub type_def: ZodType,
    pub description: Option<String>,
    // numeric constraints
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub positive: Option<bool>,
    pub negative: Option<bool>,
    pub nonpositive: Option<bool>,
    pub nonnegative: Option<bool>,
    pub multiple_of: Option<f64>,
    pub finite: Option<bool>,
    pub safe: Option<bool>,
    // string constraints
    pub regex: Option<String>,
    pub min_length: Option<usize>,
    pub max_length: Option<usize>,
    pub nonempty: Option<bool>,
    // general
    pub custom_validator: Option<String>,
    pub builtin_validator: Option<BuiltinValidator>,
    pub default_value: Option<serde_json::Value>,
    pub catch_value: Option<serde_json::Value>,
    pub coerce: Option<String>,
}

fn base() -> ZodSchema {
    ZodSchema {
        type_def: ZodType::String,
        description: None,
        min: None,
        max: None,
        positive: None,
        negative: None,
        nonpositive: None,
        nonnegative: None,
        multiple_of: None,
        finite: None,
        safe: None,
        regex: None,
        min_length: None,
        max_length: None,
        nonempty: None,
        custom_validator: None,
        builtin_validator: None,
        default_value: None,
        catch_value: None,
        coerce: None,
    }
}

#[allow(dead_code)]
impl ZodSchema {
    pub fn string() -> Self { base() }
    pub fn number() -> Self { ZodSchema { type_def: ZodType::Number, ..base() } }
    pub fn integer() -> Self { ZodSchema { type_def: ZodType::Integer, ..base() } }
    pub fn boolean() -> Self { ZodSchema { type_def: ZodType::Boolean, ..base() } }
    pub fn null() -> Self { ZodSchema { type_def: ZodType::Null, ..base() } }

    pub fn optional(schema: ZodSchema) -> Self {
        ZodSchema { type_def: ZodType::Optional(Box::new(schema)), ..base() }
    }
    pub fn nullable(schema: ZodSchema) -> Self {
        ZodSchema { type_def: ZodType::Nullable(Box::new(schema)), ..base() }
    }
    pub fn array(schema: ZodSchema) -> Self {
        ZodSchema { type_def: ZodType::Array(Box::new(schema)), ..base() }
    }
    pub fn object(fields: Vec<(String, ZodSchema)>) -> Self {
        ZodSchema { type_def: ZodType::Object(fields), ..base() }
    }
    pub fn enum_of(variants: Vec<String>) -> Self {
        ZodSchema { type_def: ZodType::Enum(variants), ..base() }
    }
    pub fn union(schemas: Vec<ZodSchema>) -> Self {
        ZodSchema { type_def: ZodType::Union(schemas), ..base() }
    }
    pub fn literal(value: JsonValue) -> Self {
        ZodSchema { type_def: ZodType::Literal(value), ..base() }
    }
    pub fn any() -> Self { ZodSchema { type_def: ZodType::Any, ..base() } }
    pub fn unknown() -> Self { ZodSchema { type_def: ZodType::Unknown, ..base() } }

    pub fn with_description(mut self, desc: &str) -> Self { self.description = Some(desc.into()); self }
    pub fn with_min(mut self, min: f64) -> Self { self.min = Some(min); self }
    pub fn with_max(mut self, max: f64) -> Self { self.max = Some(max); self }
    pub fn with_regex(mut self, pattern: &str) -> Self { self.regex = Some(pattern.into()); self }
    pub fn with_min_length(mut self, min: usize) -> Self { self.min_length = Some(min); self }
    pub fn with_max_length(mut self, max: usize) -> Self { self.max_length = Some(max); self }
    pub fn with_validator(mut self, v: BuiltinValidator) -> Self { self.builtin_validator = Some(v); self }
    pub fn with_positive(mut self) -> Self { self.positive = Some(true); self }
    pub fn with_negative(mut self) -> Self { self.negative = Some(true); self }
    pub fn with_nonnegative(mut self) -> Self { self.nonnegative = Some(true); self }
    pub fn with_nonpositive(mut self) -> Self { self.nonpositive = Some(true); self }
    pub fn with_multiple_of(mut self, n: f64) -> Self { self.multiple_of = Some(n); self }
    pub fn with_finite(mut self) -> Self { self.finite = Some(true); self }
    pub fn with_safe(mut self) -> Self { self.safe = Some(true); self }
    pub fn with_nonempty(mut self) -> Self { self.nonempty = Some(true); self }
    pub fn with_default(mut self, val: serde_json::Value) -> Self { self.default_value = Some(val); self }
    pub fn with_catch(mut self, val: serde_json::Value) -> Self { self.catch_value = Some(val); self }
    pub fn with_coerce(mut self, kind: &str) -> Self { self.coerce = Some(kind.into()); self }

    pub fn pick(&self, keys: &[&str]) -> Self {
        match &self.type_def {
            ZodType::Object(fields) => {
                let picked: Vec<(String, ZodSchema)> = fields.iter()
                    .filter(|(name, _)| keys.contains(&name.as_str()))
                    .cloned()
                    .collect();
                ZodSchema { type_def: ZodType::Object(picked), ..self.clone_no_type() }
            }
            _ => self.clone(),
        }
    }

    pub fn omit(&self, keys: &[&str]) -> Self {
        match &self.type_def {
            ZodType::Object(fields) => {
                let omitted: Vec<(String, ZodSchema)> = fields.iter()
                    .filter(|(name, _)| !keys.contains(&name.as_str()))
                    .cloned()
                    .collect();
                ZodSchema { type_def: ZodType::Object(omitted), ..self.clone_no_type() }
            }
            _ => self.clone(),
        }
    }

    pub fn partial(&self) -> Self {
        match &self.type_def {
            ZodType::Object(fields) => {
                let wrapped: Vec<(String, ZodSchema)> = fields.iter()
                    .map(|(name, field)| {
                        (name.clone(), ZodSchema::optional(field.clone()))
                    })
                    .collect();
                ZodSchema { type_def: ZodType::Object(wrapped), ..self.clone_no_type() }
            }
            _ => self.clone(),
        }
    }

    pub fn required(&self) -> Self {
        match &self.type_def {
            ZodType::Object(fields) => {
                let unwrapped: Vec<(String, ZodSchema)> = fields.iter()
                    .map(|(name, field)| {
                        let inner = match &field.type_def {
                            ZodType::Optional(inner) => *inner.clone(),
                            _ => field.clone(),
                        };
                        (name.clone(), inner)
                    })
                    .collect();
                ZodSchema { type_def: ZodType::Object(unwrapped), ..self.clone_no_type() }
            }
            _ => self.clone(),
        }
    }

    pub fn extend(&self, other: &[(String, ZodSchema)]) -> Self {
        match &self.type_def {
            ZodType::Object(fields) => {
                let mut merged = fields.clone();
                for (name, schema) in other {
                    if let Some(pos) = merged.iter().position(|(n, _)| n == name) {
                        merged[pos] = (name.clone(), schema.clone());
                    } else {
                        merged.push((name.clone(), schema.clone()));
                    }
                }
                ZodSchema { type_def: ZodType::Object(merged), ..self.clone_no_type() }
            }
            _ => self.clone(),
        }
    }

    fn clone_no_type(&self) -> Self {
        ZodSchema {
            type_def: ZodType::Any, // placeholder, will be overwritten
            description: self.description.clone(),
            min: self.min,
            max: self.max,
            positive: self.positive,
            negative: self.negative,
            nonpositive: self.nonpositive,
            nonnegative: self.nonnegative,
            multiple_of: self.multiple_of,
            finite: self.finite,
            safe: self.safe,
            regex: self.regex.clone(),
            min_length: self.min_length,
            max_length: self.max_length,
            nonempty: self.nonempty,
            custom_validator: self.custom_validator.clone(),
            builtin_validator: self.builtin_validator.clone(),
            default_value: self.default_value.clone(),
            catch_value: self.catch_value.clone(),
            coerce: self.coerce.clone(),
        }
    }
}

#[allow(dead_code)]
pub struct Validator {
    pub validate: fn(&serde_json::Value) -> Result<(), ValidationError>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ValidationError {
    TypeError { expected: String, got: String, path: String },
    ConstraintViolation { message: String, path: String },
    MissingField { field: String },
    UnknownField { field: String },
    Custom { message: String },
}

impl ValidationError {
    pub fn path(&self) -> String {
        match self {
            ValidationError::TypeError { path, .. } => path.clone(),
            ValidationError::ConstraintViolation { path, .. } => path.clone(),
            ValidationError::MissingField { field } => field.clone(),
            ValidationError::UnknownField { field } => field.clone(),
            ValidationError::Custom { .. } => String::new(),
        }
    }
}

#[allow(dead_code)]
impl BuiltinValidator {
    pub fn label(&self) -> &str {
        match self {
            BuiltinValidator::Email => "email",
            BuiltinValidator::Url => "url",
            BuiltinValidator::Uuid => "uuid",
            BuiltinValidator::UuidV4 => "uuidv4",
            BuiltinValidator::UuidV7 => "uuidv7",
            BuiltinValidator::Date => "date",
            BuiltinValidator::DateTime => "datetime",
            BuiltinValidator::Time => "time",
            BuiltinValidator::Ipv4 => "ipv4",
            BuiltinValidator::Ipv6 => "ipv6",
            BuiltinValidator::Ip => "ip",
            BuiltinValidator::CreditCard => "credit_card",
            BuiltinValidator::Phone => "phone",
            BuiltinValidator::HexColor => "hex_color",
            BuiltinValidator::Emoji => "emoji",
            BuiltinValidator::Base64 => "base64",
            BuiltinValidator::Cuid => "cuid",
            BuiltinValidator::Cuid2 => "cuid2",
            BuiltinValidator::NanoId => "nanoid",
            BuiltinValidator::StartsWith(_) => "startsWith",
            BuiltinValidator::EndsWith(_) => "endsWith",
            BuiltinValidator::Includes(_) => "includes",
        }
    }

    pub fn param(&self) -> Option<&str> {
        match self {
            BuiltinValidator::StartsWith(s) | BuiltinValidator::EndsWith(s) | BuiltinValidator::Includes(s) => Some(s.as_str()),
            _ => None,
        }
    }
}
