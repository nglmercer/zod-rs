use arrow::array::*;
use arrow::buffer::*;
use arrow::datatypes::{DataType, Field, Schema};
use arrow::ipc::reader::FileReader;
use arrow::ipc::writer::FileWriter;
use arrow::json::ReaderBuilder as JsonReaderBuilder;
use arrow::record_batch::RecordBatch;
use std::sync::Arc;

use crate::schema::{JsonValue, ZodSchema, ZodType};

const ZOD_SCHEMA_META_KEY: &str = "zod:schema";

pub fn zodschema_to_arrow_schema(schema: &ZodSchema) -> Schema {
    let meta = metadata_for_zod(schema);
    let fields = zod_to_arrow_fields(schema);
    Schema::new_with_metadata(fields, meta)
}

fn metadata_for_zod(schema: &ZodSchema) -> std::collections::HashMap<String, String> {
    let mut meta = std::collections::HashMap::new();
    if let Ok(json_val) = serde_json::to_value(schema) {
        meta.insert(ZOD_SCHEMA_META_KEY.to_string(), json_val.to_string());
    }
    if let Some(desc) = &schema.description {
        meta.insert("zod:description".to_string(), desc.clone());
    }
    if let Some(min) = schema.min {
        meta.insert("zod:min".to_string(), min.to_string());
    }
    if let Some(max) = schema.max {
        meta.insert("zod:max".to_string(), max.to_string());
    }
    if let Some(re) = &schema.regex {
        meta.insert("zod:regex".to_string(), re.clone());
    }
    if let Some(minl) = schema.min_length {
        meta.insert("zod:min_length".to_string(), minl.to_string());
    }
    if let Some(maxl) = schema.max_length {
        meta.insert("zod:max_length".to_string(), maxl.to_string());
    }
    meta
}

fn zod_to_arrow_fields(schema: &ZodSchema) -> Vec<Field> {
    match &schema.type_def {
        ZodType::String => vec![Field::new("", DataType::Utf8, false)],
        ZodType::Number => vec![Field::new("", DataType::Float64, false)],
        ZodType::Integer => vec![Field::new("", DataType::Int64, false)],
        ZodType::Boolean => vec![Field::new("", DataType::Boolean, false)],
        ZodType::Null => vec![Field::new("", DataType::Null, true)],
        ZodType::Optional(inner) | ZodType::Nullable(inner) => zod_to_arrow_fields(inner)
            .into_iter()
            .map(|f| {
                let mut meta = f.metadata().clone();
                meta.insert("zod:nullable".to_string(), "true".to_string());
                Field::new(f.name(), f.data_type().clone(), true).with_metadata(meta)
            })
            .collect(),
        ZodType::Array(inner) => {
            let inner_fields = zod_to_arrow_fields(inner);
            let list_dt = if inner_fields.len() == 1 {
                inner_fields.into_iter().next().unwrap().data_type().clone()
            } else {
                DataType::Struct(inner_fields.into())
            };
            vec![Field::new(
                "",
                DataType::List(Arc::new(Field::new("item", list_dt, true))),
                true,
            )]
        }
        ZodType::Object(fields) => fields
            .iter()
            .map(|(name, field_schema)| {
                let inner = zod_to_arrow_fields(field_schema);
                let dt = if inner.len() == 1 {
                    inner.into_iter().next().unwrap().data_type().clone()
                } else {
                    DataType::Struct(inner.into())
                };
                let nullable = matches!(
                    field_schema.type_def,
                    ZodType::Optional(_) | ZodType::Nullable(_)
                );
                let mut f = Field::new(name, dt, nullable);
                if let Some(desc) = &field_schema.description {
                    f = f.with_metadata(std::collections::HashMap::from([(
                        "zod:description".to_string(),
                        desc.clone(),
                    )]));
                }
                f
            })
            .collect(),
        ZodType::Enum(variants) => {
            vec![Field::new("", DataType::Utf8, false).with_metadata(
                std::collections::HashMap::from([(
                    "zod:enum".to_string(),
                    serde_json::to_string(variants).unwrap_or_default(),
                )]),
            )]
        }
        ZodType::Union(_) => vec![Field::new("", DataType::Utf8, true)],
        ZodType::Literal(val) => {
            let dt = match val {
                JsonValue::String(_) => DataType::Utf8,
                JsonValue::Number(_) => DataType::Float64,
                JsonValue::Boolean(_) => DataType::Boolean,
                JsonValue::Null => DataType::Null,
            };
            vec![Field::new("", dt, false)]
        }
        ZodType::Any | ZodType::Unknown => vec![Field::new("", DataType::Utf8, true)],
    }
}

pub fn zodschema_to_ipc_buffer(schema: &ZodSchema) -> Result<Vec<u8>, String> {
    let arrow_schema = zodschema_to_arrow_schema(schema);
    let batch = empty_record_batch(&arrow_schema)?;
    let mut buf = Vec::new();
    {
        let mut writer = FileWriter::try_new(&mut buf, &arrow_schema)
            .map_err(|e| format!("Failed to create Arrow writer: {}", e))?;
        writer
            .write(&batch)
            .map_err(|e| format!("Failed to write batch: {}", e))?;
        writer
            .finish()
            .map_err(|e| format!("Failed to finish writer: {}", e))?;
    }
    Ok(buf)
}

pub fn ipc_buffer_to_zodschema(buf: &[u8]) -> Result<ZodSchema, String> {
    let reader = FileReader::try_new(std::io::Cursor::new(buf), None)
        .map_err(|e| format!("Failed to read Arrow IPC: {}", e))?;
    let schema = reader.schema();
    from_arrow_schema_with_meta(&schema)
}

fn from_arrow_schema_with_meta(schema: &arrow::datatypes::SchemaRef) -> Result<ZodSchema, String> {
    let meta = schema.metadata();

    if let Some(json_str) = meta.get(ZOD_SCHEMA_META_KEY) {
        serde_json::from_str(json_str)
            .map_err(|e| format!("Failed to deserialize Zod schema from metadata: {}", e))
    } else {
        let fields: Vec<Field> = schema.fields().iter().map(|f| f.as_ref().clone()).collect();
        from_arrow_fields(&fields, meta)
    }
}

fn from_arrow_fields(
    fields: &[Field],
    meta: &std::collections::HashMap<String, String>,
) -> Result<ZodSchema, String> {
    if fields.len() == 1 {
        let f = &fields[0];
        match f.data_type() {
            DataType::Utf8 | DataType::LargeUtf8 => {
                let mut s = if f.metadata().contains_key("zod:enum") {
                    let variants: Vec<String> =
                        serde_json::from_str(f.metadata().get("zod:enum").unwrap())
                            .unwrap_or_default();
                    ZodSchema::enum_of(variants)
                } else {
                    ZodSchema::string()
                };
                apply_meta(&mut s, meta, f);
                Ok(s)
            }
            DataType::Float64 | DataType::Int32 | DataType::Int64 => {
                let mut s = ZodSchema::number();
                apply_meta(&mut s, meta, f);
                Ok(s)
            }
            DataType::Boolean => {
                let s = ZodSchema::boolean();
                Ok(s)
            }
            DataType::Null => Ok(ZodSchema::null()),
            DataType::List(child_field) => {
                let dt = child_field.data_type();
                let inner = from_arrow_fields(
                    &[Field::new("", dt.clone(), child_field.is_nullable())],
                    meta,
                )?;
                Ok(ZodSchema::array(inner))
            }
            DataType::Struct(inner_fields) => {
                let inner: Vec<Field> = inner_fields.iter().map(|f| f.as_ref().clone()).collect();
                let mut obj_fields = Vec::new();
                for field in &inner {
                    let child_schema = from_arrow_fields(
                        &[Field::new(
                            field.name(),
                            field.data_type().clone(),
                            field.is_nullable(),
                        )],
                        &field.metadata().clone(),
                    )?;
                    let child = if field.is_nullable() {
                        ZodSchema::optional(child_schema)
                    } else {
                        child_schema
                    };
                    obj_fields.push((field.name().clone(), child));
                }
                Ok(ZodSchema::object(obj_fields))
            }
            _ => Ok(ZodSchema::unknown()),
        }
    } else {
        let mut obj_fields = Vec::new();
        for f in fields {
            let child_schema = from_arrow_fields(
                &[Field::new(f.name(), f.data_type().clone(), f.is_nullable())],
                &f.metadata().clone(),
            )?;
            let child = if f.is_nullable() {
                ZodSchema::optional(child_schema)
            } else {
                child_schema
            };
            obj_fields.push((f.name().clone(), child));
        }
        Ok(ZodSchema::object(obj_fields))
    }
}

fn apply_meta(s: &mut ZodSchema, _meta: &std::collections::HashMap<String, String>, f: &Field) {
    if let Some(desc) = f
        .metadata()
        .get("zod:description")
        .or(_meta.get("zod:description"))
    {
        s.description = Some(desc.clone());
    }
    if let Some(min) = f.metadata().get("zod:min").or(_meta.get("zod:min")) {
        s.min = min.parse().ok();
    }
    if let Some(max) = f.metadata().get("zod:max").or(_meta.get("zod:max")) {
        s.max = max.parse().ok();
    }
    if let Some(re) = f.metadata().get("zod:regex").or(_meta.get("zod:regex")) {
        s.regex = Some(re.clone());
    }
    if let Some(minl) = f
        .metadata()
        .get("zod:min_length")
        .or(_meta.get("zod:min_length"))
    {
        s.min_length = minl.parse().ok();
    }
    if let Some(maxl) = f
        .metadata()
        .get("zod:max_length")
        .or(_meta.get("zod:max_length"))
    {
        s.max_length = maxl.parse().ok();
    }
}

fn empty_array_for_field(field: &Field) -> ArrayRef {
    match field.data_type() {
        DataType::Utf8 => Arc::new(StringArray::new_null(0)),
        DataType::LargeUtf8 => Arc::new(LargeStringArray::new_null(0)),
        DataType::Float64 => Arc::new(Float64Array::new_null(0)),
        DataType::Float32 => Arc::new(Float32Array::new_null(0)),
        DataType::Boolean => Arc::new(BooleanArray::new_null(0)),
        DataType::Int32 => Arc::new(Int32Array::new_null(0)),
        DataType::Int64 => Arc::new(Int64Array::new_null(0)),
        DataType::UInt8 => Arc::new(UInt8Array::new_null(0)),
        DataType::UInt16 => Arc::new(UInt16Array::new_null(0)),
        DataType::UInt32 => Arc::new(UInt32Array::new_null(0)),
        DataType::UInt64 => Arc::new(UInt64Array::new_null(0)),
        DataType::Null => Arc::new(NullArray::new(0)),
        DataType::List(child) => {
            let child_array = empty_array_for_field(child);
            let offsets = OffsetBuffer::new(ScalarBuffer::from(vec![0i32]));
            let nulls = NullBuffer::new_null(0);
            Arc::new(ListArray::new(
                child.clone(),
                offsets,
                child_array,
                Some(nulls),
            ))
        }
        DataType::Struct(fields) => {
            let child_arrays: Vec<ArrayRef> =
                fields.iter().map(|f| empty_array_for_field(f)).collect();
            let nulls = NullBuffer::new_null(0);
            Arc::new(StructArray::new(fields.clone(), child_arrays, Some(nulls)))
        }
        _ => Arc::new(NullArray::new(0)),
    }
}

fn empty_record_batch(schema: &Schema) -> Result<RecordBatch, String> {
    let columns: Vec<ArrayRef> = schema
        .fields()
        .iter()
        .map(|f| empty_array_for_field(f))
        .collect();

    RecordBatch::try_new(Arc::new(schema.clone()), columns)
        .map_err(|e| format!("Failed to create empty batch: {}", e))
}

#[allow(dead_code)]
pub fn zodschema_to_json(schema: &ZodSchema) -> Result<String, String> {
    serde_json::to_string_pretty(schema).map_err(|e| format!("Serialization error: {}", e))
}

#[allow(dead_code)]
pub fn json_to_zodschema(json: &str) -> Result<ZodSchema, String> {
    serde_json::from_str(json).map_err(|e| format!("Deserialization error: {}", e))
}

// ── JSON ↔ Arrow IPC data encoding ─────────────────

pub fn json_to_arrow_ipc(data: &serde_json::Value, schema: &ZodSchema) -> Result<Vec<u8>, String> {
    // Convert data to NDJSON format expected by arrow_json::Reader
    let arrow_schema = zodschema_to_arrow_schema(schema);

    let json_str = match data {
        serde_json::Value::Array(arr) => {
            arr.iter().map(|v| serde_json::to_string(v).unwrap_or_default())
                .collect::<Vec<_>>()
                .join("\n")
        }
        other => serde_json::to_string(other).unwrap_or_default(),
    };

    let batch = json_str_to_batch(&json_str, &arrow_schema)?;

    let mut buf = Vec::new();
    {
        let mut writer = FileWriter::try_new(&mut buf, &arrow_schema)
            .map_err(|e| format!("Failed to create writer: {e}"))?;
        writer.write(&batch).map_err(|e| format!("Failed to write batch: {e}"))?;
        writer.finish().map_err(|e| format!("Failed to finish: {e}"))?;
    }
    Ok(buf)
}

fn json_str_to_batch(json_str: &str, schema: &Schema) -> Result<RecordBatch, String> {
    let reader = std::io::BufReader::new(json_str.as_bytes());
    let builder = JsonReaderBuilder::new(Arc::new(schema.clone()))
        .with_batch_size(1024);
    let mut json_reader = builder
        .build(reader)
        .map_err(|e| format!("Failed to create JSON reader: {e}"))?;
    json_reader.next().ok_or_else::<String, _>(|| "No batches from JSON reader".into())?
        .map_err(|e| format!("Failed to read JSON batch: {e}"))
}

pub fn arrow_ipc_to_json(buf: &[u8]) -> Result<serde_json::Value, String> {
    let reader = FileReader::try_new(std::io::Cursor::new(buf), None)
        .map_err(|e| format!("Failed to read Arrow IPC: {e}"))?;

    let schema = reader.schema();
    let mut results = Vec::new();

    for maybe_batch in reader {
        let batch = maybe_batch.map_err(|e| format!("Failed to read batch: {e}"))?;
        let rows = batch_to_json_objects(&batch, &schema);
        results.extend(rows);
    }

    Ok(serde_json::Value::Array(results))
}

fn batch_to_json_objects(batch: &RecordBatch, _schema: &Schema) -> Vec<serde_json::Value> {
    let num_rows = batch.num_rows();
    if num_rows == 0 { return vec![]; }
    let schema = batch.schema();

    let mut rows: Vec<serde_json::Map<String, serde_json::Value>> = (0..num_rows)
        .map(|_| serde_json::Map::new())
        .collect();

    for (col_idx, col) in batch.columns().iter().enumerate() {
        let field = schema.field(col_idx);
        let col_name = field.name().to_string();
        let values = array_to_json_values(col.as_ref());
        for (row_idx, val) in values.into_iter().enumerate() {
            if row_idx < rows.len() {
                rows[row_idx].insert(col_name.clone(), val);
            }
        }
    }

    rows.into_iter().map(serde_json::Value::Object).collect()
}

fn array_to_json_values(array: &dyn Array) -> Vec<serde_json::Value> {
    let len = array.len();
    let mut out = Vec::with_capacity(len);

    if let Some(arr) = array.as_any().downcast_ref::<StringArray>() {
        for i in 0..len {
            if arr.is_null(i) { out.push(serde_json::Value::Null); }
            else { out.push(serde_json::Value::String(arr.value(i).to_string())); }
        }
    } else if let Some(arr) = array.as_any().downcast_ref::<Float64Array>() {
        for i in 0..len {
            if arr.is_null(i) { out.push(serde_json::Value::Null); }
            else { out.push(serde_json::json!(arr.value(i))); }
        }
    } else if let Some(arr) = array.as_any().downcast_ref::<Int64Array>() {
        for i in 0..len {
            if arr.is_null(i) { out.push(serde_json::Value::Null); }
            else { out.push(serde_json::json!(arr.value(i))); }
        }
    } else if let Some(arr) = array.as_any().downcast_ref::<Int32Array>() {
        for i in 0..len {
            if arr.is_null(i) { out.push(serde_json::Value::Null); }
            else { out.push(serde_json::json!(arr.value(i))); }
        }
    } else if let Some(arr) = array.as_any().downcast_ref::<BooleanArray>() {
        for i in 0..len {
            if arr.is_null(i) { out.push(serde_json::Value::Null); }
            else { out.push(serde_json::Value::Bool(arr.value(i))); }
        }
    } else if let Some(arr) = array.as_any().downcast_ref::<ListArray>() {
        for i in 0..len {
            if arr.is_null(i) { out.push(serde_json::Value::Null); }
            else {
                let sub = arr.value(i);
                let vals = array_to_json_values(&sub);
                out.push(serde_json::Value::Array(vals));
            }
        }
    } else if let Some(arr) = array.as_any().downcast_ref::<StructArray>() {
        for i in 0..len {
            if arr.is_null(i) { out.push(serde_json::Value::Null); }
            else {
                let mut obj = serde_json::Map::new();
                for (col_idx, col) in arr.columns().iter().enumerate() {
                        let names = arr.column_names();
                        let name = names.get(col_idx).copied().unwrap_or("").to_string();
                    let vals = array_to_json_values(col.as_ref());
                    if i < vals.len() {
                        obj.insert(name, vals[i].clone());
                    }
                }
                out.push(serde_json::Value::Object(obj));
            }
        }
    } else {
        for _ in 0..len { out.push(serde_json::Value::Null); }
    }

    out
}

pub fn arrow_schema_to_json(schema: &ZodSchema) -> Result<String, String> {
    let arrow_schema = zodschema_to_arrow_schema(schema);
    let mut fields = Vec::new();
    for f in arrow_schema.fields() {
        fields.push(field_to_json(f));
    }
    let mut map = serde_json::Map::new();
    map.insert("fields".into(), serde_json::Value::Array(fields));
    map.insert("metadata".into(), serde_json::json!(arrow_schema.metadata()));
    serde_json::to_string_pretty(&map).map_err(|e| format!("Serialization: {e}"))
}

fn field_to_json(field: &Field) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    map.insert("name".into(), serde_json::json!(field.name()));
    map.insert("nullable".into(), serde_json::json!(field.is_nullable()));
    map.insert("type".into(), serde_json::json!(format!("{:?}", field.data_type())));
    if let DataType::Struct(children) = field.data_type() {
        let child_fields: Vec<serde_json::Value> = children.iter()
            .map(|c| field_to_json(c))
            .collect();
        map.insert("children".into(), serde_json::Value::Array(child_fields));
    }
    if let DataType::List(child) = field.data_type() {
        map.insert("item".into(), field_to_json(child));
    }
    if !field.metadata().is_empty() {
        map.insert("metadata".into(), serde_json::json!(field.metadata()));
    }
    serde_json::Value::Object(map)
}
