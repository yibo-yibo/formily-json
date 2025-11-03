// const COMPONENT_ARR: [&str] = [
//     "Input",
//     "TextArea",
//     "Radio.Group",
//     "Password",
//     "NumberPicker",
//     "Rate",
//     "Select",
//     "Slider",
//     "TreeSelect",
//     "Cascader",
//     "Transfer",
//     "Checkbox.Group",
//     "Radio.Group",
//     "DatePicker",
//     "DateRangePicker",
//     "TimePicker",
//     "TimeRangePicker",
//     "Upload",
//     "Upload.Dragger",
//     "Switch",
// ];

use std::collections::HashMap;

use serde_json::Number;

use super::SchemaItem;

// 过滤掉SchemaItem中 type == void 和 component不存在的 deep代表递归深度，从0开始
pub fn filter_schema_novoid(schema_item: &SchemaItem, deep: u64) -> Vec<SchemaItem> {
    let mut schema_vec: Vec<SchemaItem> = vec![];
    if schema_item.schema_type == "array" {
        let mut new_schema = schema_item.clone_base();
        if let Some(items) = &schema_item.items {
            let vec = filter_schema_array(&items, deep);
            if vec.len() > 0 {
                new_schema.items = Some(vec);
            }
        }
        schema_vec.push(new_schema);
    } else if schema_item.schema_type == "object" {
        let mut new_schema = schema_item.clone_base();
        if let Some(properties) = &schema_item.properties {
            let map = filter_schema_object(&properties, deep);
            if map.values().len() > 0 {
                new_schema.properties = Some(map);
            }
        }
        schema_vec.push(new_schema);
    } else if type_is_void(schema_item) {
        if let Some(properties) = &schema_item.properties {
            let map = filter_schema_object(&properties, deep);
            for (_key, mut value) in map.into_iter() {
                value.update_item_title(schema_item);
                value.index = calc_index(schema_item.index.clone(), value.index, deep + 1);
                schema_vec.push(value)
            }
        }
    } else {
        // if schema_item.id == "sczt" {
        //     println!("schema_item");
        // }
        schema_vec.push(schema_item.clone())
    }
    schema_vec
}

pub fn filter_schema_array(schema_items: &Vec<SchemaItem>, deep: u64) -> Vec<SchemaItem> {
    let mut schema_vec: Vec<SchemaItem> = vec![];

    for i in 0..schema_items.len() {
        let vec = filter_schema_novoid(&schema_items[i], deep + 1);
        for item in vec.into_iter() {
            schema_vec.push(item)
        }
    }
    schema_vec
}

pub fn filter_schema_object(
    schema_properties: &HashMap<String, SchemaItem>,
    deep: u64,
) -> HashMap<String, SchemaItem> {
    let mut schema_map: HashMap<String, SchemaItem> = HashMap::new();

    for (_key, value) in schema_properties.iter() {
        let vec = filter_schema_novoid(value, deep + 1);
        for item in vec.into_iter() {
            schema_map.insert(item.id.clone(), item);
        }
    }
    schema_map
}

// 判断当前元素是否是void
pub fn type_is_void(schema_item: &SchemaItem) -> bool {
    if schema_item.schema_type == "void" {
        return true;
    }
    return false;
}

pub fn calc_index(parent_index: Number, current_index: Number, deep: u64) -> Number {
    let parent = parent_index.as_f64().unwrap_or(0.0);
    let current = current_index.as_f64().unwrap_or(0.0);

    let res_num = parent + current as f64 * 10_f64.powi(-(deep as i32));

    Number::from_f64(res_num).unwrap_or(Number::from_f64(0.0).expect("Number::from_f64(0.0) 失败"))
}
