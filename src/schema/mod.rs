pub mod component;
pub mod extract;
pub mod fill;
use serde::{Deserialize, Serialize};
use serde_json::{Number, Value};
use std::collections::HashMap;

use self::{
    component::filter_schema_novoid,
    extract::{analysis_schema, get_schema},
};
// const SCHEMA_TYPE_ARR: [&str; 8] = [
//     "string", "object", "array", "number", "boolean", "void", "date", "datetime",
// ];
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptionItem {
    label: String,
    value: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaItem {
    id: String,
    name: Option<String>,
    schema_type: String,
    default_value: Option<Value>,
    title: Option<String>,
    description: Option<String>,
    component: Option<String>,
    options: Option<Vec<OptionItem>>,
    properties: Option<HashMap<String, SchemaItem>>,
    items: Option<Vec<SchemaItem>>,
    index: Number,
    addon_after: Option<String>,
    required: bool,
    ref_field: Option<String>,
    // 字段的值
    values: Vec<Value>,
}

impl SchemaItem {
    fn new(id: String, name: Option<String>, schema_type: String) -> Self {
        Self {
            id,
            schema_type,
            name: name,
            default_value: None,
            component: None,
            title: None,
            description: None,
            options: None,
            properties: None,
            items: None,
            index: Number::from(0),
            addon_after: None,
            ref_field: None,
            required: false,
            values: vec![],
        }
    }

    fn set_index(&mut self, val: &Value) {
        self.index = val.as_number().unwrap_or(&Number::from(0)).clone();
    }

    fn set_ref_field(&mut self, val: &str) {
        self.ref_field = Some(val.to_string());
    }

    fn set_required(&mut self, val: &Value) {
        self.required = val.as_bool().unwrap_or(false)
    }

    fn set_addon_after(&mut self, val: &str) {
        self.addon_after = Some(val.to_string());
    }

    fn set_default(&mut self, val: &Value) {
        self.default_value = Some(val.clone());
    }

    fn set_component(&mut self, val: &str) {
        self.component = Some(val.to_string());
    }

    fn set_title(&mut self, title: &str) {
        self.title = Some(title.to_string());
    }

    fn set_description(&mut self, description: &str) {
        self.description = Some(description.to_string());
    }

    fn set_option(&mut self, label: &str, val: Value) {
        match &mut self.options {
            Some(item_list) => {
                item_list.push(OptionItem {
                    label: label.to_string(),
                    value: val,
                });
            }
            None => {
                self.options = Some(vec![OptionItem {
                    label: label.to_string(),
                    value: val,
                }])
            }
        }
    }

    fn set_property(&mut self, key: &str, children: Self) {
        match &mut self.properties {
            Some(item_map) => {
                item_map.insert(key.to_string(), children);
            }
            None => {
                let mut map: HashMap<String, SchemaItem> = HashMap::new();
                map.insert(key.to_string(), children);
                self.properties = Some(map);
            }
        }
    }

    fn set_item(&mut self, children: Self) {
        match &mut self.items {
            Some(item_vec) => {
                item_vec.push(children);
            }
            None => {
                let vec = vec![children];
                self.items = Some(vec);
            }
        }
    }

    fn clone_base(&self) -> SchemaItem {
        let mut new_schema =
            SchemaItem::new(self.id.clone(), self.name.clone(), self.schema_type.clone());
        new_schema.default_value = self.default_value.clone();
        new_schema.component = self.component.clone();
        new_schema.title = self.title.clone();
        new_schema.description = self.description.clone();
        new_schema.options = self.options.clone();
        new_schema.index = self.index.clone();
        new_schema.addon_after = self.addon_after.clone();
        return new_schema;
    }

    // copy一个基本值
    fn update_item_title(&mut self, source: &SchemaItem) {
        if let Some(title) = &source.title {
            if let Some(self_title) = &self.title {
                self.set_title(&format!("{}-{}", title, self_title));
            } else {
                self.set_title(&title);
            }
        }
        if let Some(description) = &source.description {
            self.set_description(&description);
        }
        if let Some(addon_after) = &source.addon_after {
            self.set_addon_after(&addon_after);
        }
    }
}

pub fn deconstruct_form(json: &str) -> Result<HashMap<String, SchemaItem>, String> {
    let schema = get_schema(&json);
    let mut schema_map: HashMap<String, SchemaItem> = HashMap::new();
    match schema {
        Ok(obj) => {
            for (_key, value) in obj {
                let map = value
                    .as_object()
                    .ok_or(String::from("顶层json格式不是object"))?;
                let schema_item = &analysis_schema(map)?;
                // if map.get("name").unwrap_or(&Value::from("0000")).to_string() == "\"sczt\"" {
                //     println!("{:#?}", schema_item);
                // }
                let vec = filter_schema_novoid(schema_item, 0);
                for item in vec.into_iter() {
                    schema_map.insert(item.id.clone(), item);
                }
            }
            Ok(schema_map)
        }
        Err(msg) => Err(msg),
    }
}

pub fn flat_form(schema_map: HashMap<String, SchemaItem>) -> Result<Vec<SchemaItem>, String> {
    let mut schema_arr: Vec<SchemaItem> = vec![];

    for (_key, item) in schema_map.into_iter() {
        if item.schema_type == "array" {
            let arr = flat_form_array(item, &mut vec![], 0.0)?;
            for index in 0..arr.len() {
                schema_arr.push(arr[index].clone())
            }
        } else if item.schema_type == "object" {
            let arr = flat_form_object(item, &mut vec![], 0.0)?;
            for index in 0..arr.len() {
                schema_arr.push(arr[index].clone())
            }
        } else {
            schema_arr.push(item)
        }
    }

    return Ok(schema_arr);
}

pub fn flat_form_array(
    schema: SchemaItem,
    deep: &mut Vec<String>,
    pre_index: f64,
) -> Result<Vec<SchemaItem>, String> {
    let mut schema_arr: Vec<SchemaItem> = vec![];
    let current_pre = pre_index
        + schema
            .index
            .as_f64()
            .ok_or(String::from("index.as_f64 失败"))?
            * 10.0f64.powf(-(deep.len() as f64));
    add_deep(deep, &schema);
    if let Some(items) = schema.items {
        for mut item in items.into_iter() {
            if item.schema_type == "array" {
                let arr = flat_form_array(item, deep, current_pre)?;
                for index in 0..arr.len() {
                    schema_arr.push(arr[index].clone())
                }
            } else if item.schema_type == "object" {
                let arr = flat_form_object(item, deep, current_pre)?;
                for index in 0..arr.len() {
                    schema_arr.push(arr[index].clone())
                }
            } else {
                item.index = Number::from_f64(
                    current_pre
                        + item
                            .index
                            .as_f64()
                            .ok_or(String::from("index.as_f64 失败"))?
                            * 10.0f64.powf(-(deep.len() as f64)),
                )
                .ok_or(String::from("Number::from_f64 失败"))?;
                set_pre_to_schema(&deep, &mut item);
                schema_arr.push(item)
            }
        }
    }

    return Ok(schema_arr);
}

pub fn flat_form_object(
    schema: SchemaItem,
    deep: &mut Vec<String>,
    pre_index: f64,
) -> Result<Vec<SchemaItem>, String> {
    let mut schema_arr: Vec<SchemaItem> = vec![];
    let current_pre = pre_index
        + schema
            .index
            .as_f64()
            .ok_or(String::from("index.as_f64 失败"))?
            * 10.0f64.powf(-(deep.len() as f64));
    add_deep(deep, &schema);
    println!("vec {:?}", &deep);
    if let Some(properties) = schema.properties {
        for (_key, mut item) in properties.into_iter() {
            if item.schema_type == "array" {
                let arr = flat_form_array(item, deep, current_pre)?;
                for index in 0..arr.len() {
                    schema_arr.push(arr[index].clone())
                }
            } else if item.schema_type == "object" {
                let arr = flat_form_object(item, deep, current_pre)?;
                for index in 0..arr.len() {
                    schema_arr.push(arr[index].clone())
                }
            } else {
                item.index = Number::from_f64(
                    current_pre
                        + item
                            .index
                            .as_f64()
                            .ok_or(String::from("index.as_f64 失败"))?
                            * 10.0f64.powf(-(deep.len() as f64)),
                )
                .ok_or(String::from("Number::from_f64 失败"))?;
                set_pre_to_schema(&deep, &mut item);
                schema_arr.push(item)
            }
        }
    }

    return Ok(schema_arr);
}

pub fn add_deep(vec: &mut Vec<String>, schema: &SchemaItem) {
    if let Some(name) = &schema.name {
        vec.push(name.clone())
    } else {
        vec.push(schema.id.clone())
    }
}

pub fn set_pre_to_schema(vec: &Vec<String>, schema: &mut SchemaItem) {
    // println!("vec {:?}", vec);
    if vec.len() != 0 {
        let pre_str = vec.join(".");
        if let Some(name) = &schema.name {
            schema.name = Some(String::from(pre_str + "." + name));
        } else {
            schema.id = String::from(pre_str + "." + &schema.id);
        }
    }
}
