use std::collections::HashMap;

use super::SchemaItem;
use serde::Serialize;
use serde_json::{from_str, Map, Value};

#[derive(Debug, Clone, Serialize)]
pub struct PreOption {
    id: String,
    schema_type: String,
}

impl PreOption {
    fn from_schema(schema: &SchemaItem) -> Self {
        let mut id = schema.id.clone();
        if let Some(name) = &schema.name {
            id = name.clone();
        }
        Self {
            id,
            schema_type: schema.schema_type.clone(),
        }
    }
}

pub fn fill_value(
    value_json: &str,
    schema_map: &mut HashMap<String, SchemaItem>,
) -> Result<(), String> {
    let value_obj_res = from_str(value_json);
    let value_obj: Value = match value_obj_res {
        Ok(val) => val,
        Err(_) => return Err(String::from("json转换失败")),
    };
    let value_map: &Map<String, Value> = value_obj
        .as_object()
        .ok_or(String::from("value的json格式错误"))?;

    for (_id, schema) in schema_map.iter_mut() {
        fill_value_to_schema(value_map, schema, &mut [].to_vec())?
    }
    Ok(())
}

pub fn fill_value_to_schema(
    value_map: &Map<String, Value>,
    schema: &mut SchemaItem,
    pre_id_vec: &mut Vec<PreOption>,
) -> Result<(), String> {
    let mut new_pre = pre_id_vec.to_owned();
    new_pre.push(PreOption::from_schema(schema));

    if schema.schema_type == "object" {
        if let Some(properties) = &mut schema.properties {
            for (_key, val) in properties.iter_mut() {
                fill_value_to_schema(value_map, val, &mut new_pre)?;
            }
        }
    } else if schema.schema_type == "array" {
        if let Some(items) = &mut schema.items {
            for val in items.iter_mut() {
                fill_value_to_schema(value_map, val, &mut new_pre)?;
            }
        }
    } else {
        if schema.component.is_none() {
            return Ok(());
        }
    }
    let value = get_value_from_map(value_map, &mut new_pre)?;
    schema.values.push(value);
    Ok(())
}

fn get_value_from_map(
    value_map: &Map<String, Value>,
    id_vec: &mut Vec<PreOption>,
) -> Result<Value, String> {
    if id_vec.len() == 0 {
        return Ok(Value::Null);
    };
    let current_pre = id_vec.remove(0);
    let PreOption { id, schema_type } = current_pre;
    match value_map.get(&id) {
        Some(data) => {
            if schema_type == "array" {
                if data.is_array() {
                    if let Some(items) = data.as_array() {
                        return get_value_from_array(items, id_vec);
                    }
                }
                return Ok(Value::Array([].to_vec()));
            } else if schema_type == "object" {
                if data.is_object() {
                    if let Some(val) = data.as_object() {
                        return get_value_from_map(val, id_vec);
                    }
                }
                return Ok(Value::Null);
            } else {
                // println!("{:#?}", data);
                return Ok(data.clone());
            }
        }
        None => {
            return Ok(Value::Null);
        }
    }
}

fn get_value_from_array(array: &Vec<Value>, id_vec: &mut Vec<PreOption>) -> Result<Value, String> {
    if id_vec.len() == 0 {
        return Ok(Value::Array([].to_vec()));
    };
    let current_pre = id_vec.remove(0);
    let schema_type = current_pre.schema_type;
    let mut arr: Vec<Value> = vec![];
    for item in array {
        if schema_type == "object" && item.is_object() {
            let item_obj = item.as_object().ok_or(String::from("对象json转换失败"))?;
            let obj = get_value_from_map(item_obj, &mut id_vec.clone())?;
            arr.push(obj);
        } else {
            arr.push(item.clone());
        }
    }
    return Ok(Value::Array(arr));
}
