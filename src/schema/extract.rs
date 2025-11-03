use super::SchemaItem;

use serde_json::{from_str, Map, Value};
// use std::collections::HashMap;

pub fn get_schema(json: &str) -> Result<Map<String, Value>, String> {
    let obj_res = from_str(&json);
    let obj_value: Value = match obj_res {
        Ok(val) => val,
        Err(_) => return Err(String::from("json转换失败")),
    };
    if let Some(object) = obj_value.as_object() {
        for (key, value) in object.iter() {
            if key == "schema" {
                if let Some(schema) = value.as_object() {
                    if let Some(properties) = schema.get("properties") {
                        return properties
                            .as_object()
                            .map(|val| val.clone())
                            .ok_or_else(|| String::from("schema的properties字段错误"));
                    }
                }
                return Err(String::from("表单json格式错误、不存在 schema 字段"));
            }
        }
        return Err(String::from("表单json格式错误、不存在 schema 字段"));
    }
    return Err(String::from("表单json格式错误、格式不是一个对象"));
}

pub fn analysis_schema(map: &Map<String, Value>) -> Result<SchemaItem, String> {
    // let unknown = Value::from("unknown");
    let schema = match map.get("type") {
        Some(value) => match value.as_str() {
            Some(schema_type) => match schema_type {
                "object" => analysis_schema_object(map),
                "array" => analysis_schema_array(map),
                "void" => analysis_schema_void(map),
                _ => analysis_schema_other(map),
            },
            None => return Err(String::from("analysis_schema")),
        },
        None => analysis_schema_other(map),
    };

    schema
}

pub fn analysis_schema_object(map: &Map<String, Value>) -> Result<SchemaItem, String> {
    let mut schema_object = create_schem_item(map)?;

    let properties_res = map
        .get("properties")
        .ok_or(String::from("object类型的properties错误"));
    match properties_res {
        Ok(properties_obj) => {
            if properties_obj.is_object() {
                let properties_map_res = properties_obj
                    .as_object()
                    .ok_or(String::from("properties 对象转换失败"));
                match properties_map_res {
                    Ok(properties) => {
                        for (key, value) in properties.iter() {
                            if let Some(value_obj) = value.as_object() {
                                let item = analysis_schema(value_obj)?;
                                schema_object.set_property(key, item);
                            }
                        }
                    }
                    Err(msg) => return Err(msg),
                }
            }
        }
        Err(msg) => return Err(msg),
    }
    set_schema_item(&mut schema_object, map);
    Ok(schema_object)
}

pub fn analysis_schema_array(map: &Map<String, Value>) -> Result<SchemaItem, String> {
    let mut schema_object = create_schem_item(map)?;

    let items = map.get("items").ok_or("array类型的items错误")?;
    if items.is_array() {
        let arr = items.as_array().ok_or(String::from("items 数组转换失败"))?;
        for value_obj in arr.iter().filter_map(|v| v.as_object()) {
            let item = analysis_schema(value_obj)?;
            schema_object.set_item(item);
        }
    } else if items.is_object() {
        if let Some(value_obj) = items.as_object() {
            let item = analysis_schema(value_obj)?;
            schema_object.set_item(item);
        }
    }
    set_schema_item(&mut schema_object, map);
    Ok(schema_object)
}

pub fn analysis_schema_void(map: &Map<String, Value>) -> Result<SchemaItem, String> {
    let mut schema_object = create_schem_item(map)?;

    if let Some(properties) = map.get("properties") {
        if let Some(properties_object) = properties.as_object() {
            for (key, value) in properties_object.iter() {
                if let Some(value_obj) = value.as_object() {
                    let item = analysis_schema(value_obj)?;
                    schema_object.set_property(key, item);
                }
            }
        }
    }
    set_schema_item(&mut schema_object, map);
    Ok(schema_object)
}

pub fn analysis_schema_other(map: &Map<String, Value>) -> Result<SchemaItem, String> {
    let mut schema_object = create_schem_item(map)?;
    set_schema_item(&mut schema_object, map);
    Ok(schema_object)
}

// 根据id或名字以及type创建一个SchemaItem
pub fn create_schem_item(map: &Map<String, Value>) -> Result<SchemaItem, String> {
    let design_id_res = map
        .get("x-designable-id")
        .ok_or(String::from("x-designable-id不存在"));
    let design_id = match design_id_res {
        Ok(val) => val,
        Err(msg) => return Err(msg),
    };
    let id = value_to_string(design_id);
    let schema_type = value_to_string(map.get("type").unwrap_or(&Value::from("unknown")));
    let mut schema_name: Option<String> = None;
    if let Some(name) = map.get("name") {
        schema_name = Some(value_to_string(name));
    }
    let schema_object = SchemaItem::new(id, schema_name, schema_type);
    Ok(schema_object)
}

// 设置SchemaItem的值
pub fn set_schema_item(item: &mut SchemaItem, item_map: &Map<String, Value>) {
    let default = item_map.get("default");
    match default {
        Some(val) => {
            item.set_default(val);
        }
        None => {}
    }

    // 组件
    match item_map.get("x-component") {
        Some(component) => {
            item.set_component(&value_to_string(component));
        }
        None => {}
    }
    // 标题
    match item_map.get("title") {
        Some(title) => {
            item.set_title(&value_to_string(title));
        }
        None => {}
    }
    // props
    match item_map.get("x-component-props") {
        Some(props) => {
            let props_obj = props.as_object();
            if let Some(props_map) = props_obj {
                // 组件标题
                if let Some(title) = props_map.get("title") {
                    item.set_title(&value_to_string(title));
                }
                // 后缀
                if let Some(addon_after) = props_map.get("addonAfter") {
                    item.set_addon_after(&value_to_string(addon_after));
                }
            }
        }
        None => {}
    }
    // 描述
    match item_map.get("description") {
        Some(description) => {
            item.set_description(&value_to_string(description));
        }
        None => {}
    }

    // 索引
    match item_map.get("x-index") {
        Some(index) => {
            item.set_index(index);
        }
        None => {}
    }

    // 必填
    match item_map.get("required") {
        Some(index) => {
            item.set_required(index);
        }
        None => {}
    }

    // 必填
    match item_map.get("ref_field") {
        Some(index) => {
            item.set_ref_field(&value_to_string(index));
        }
        None => {}
    }

    // 选项
    if let Some(enum_value) = item_map.get("enum") {
        if let Some(enum_arr) = enum_value.as_array() {
            for enum_item in enum_arr {
                if let Some(options_map) = enum_item.as_object() {
                    if let Some(label) = options_map.get("label") {
                        item.set_option(
                            &value_to_string(label),
                            // "value字段有问题"
                            options_map.get("value").unwrap_or(&Value::Null).clone(),
                        );
                    }
                }
            }
        }
    }

    // let props = item_map.get("x-component-props");
    // match props {
    //     Some(val) => {
    //         let obj_option = val.as_object();

    //         match obj_option {
    //             Some(obj) => {
    //                 match obj.get("title") {
    //                     Some(title) => {
    //                         item.title = Some(title.to_string());
    //                     }
    //                     None => {}
    //                 }

    //                 match obj.get("description") {
    //                     Some(description) => {
    //                         item.description = Some(description.to_string());
    //                     }
    //                     None => {}
    //                 }
    //             }
    //             None => {}
    //         }
    //     }
    //     None => {}
    // }
}

// Value值转换成字符串
pub fn value_to_string(val: &Value) -> String {
    val.to_string().replace("\"", "")
}
