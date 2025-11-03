pub mod schema;

use std::collections::HashMap;

use schema::{deconstruct_form, fill::fill_value, flat_form};
use serde_json::{from_str, Value};
use wasm_bindgen::prelude::*; // 用于加载 Prelude（预导入）模块

// 解析表单
#[wasm_bindgen]
pub fn analysis_form(form_design: &str) -> String {
    // 假设 deconstruct_form 返回的是 Result<HashMap<String, String>, String>
    let map = match deconstruct_form(form_design) {
        Ok(map) => map,
        Err(err) => {
            // 抛出 JavaScript 异常
            wasm_bindgen::throw_val(JsValue::from(err));
        }
    };

    serde_json::to_string(&map).unwrap_or_else(|err| {
        // 如果序列化失败，也抛出 JavaScript 异常
        wasm_bindgen::throw_val(JsValue::from(err.to_string()));
    })
}

// 往解析的表单里面填值
#[wasm_bindgen]
pub fn fill_value_in_form(form_map_str: &str, value_list_str: &str) -> String {
    // 解析表单结构json
    let mut form_map: HashMap<String, schema::SchemaItem> =
        from_str(form_map_str).unwrap_or_else(|err| {
            wasm_bindgen::throw_val(JsValue::from(err.to_string()));
        });
    let value_val: Value = from_str(value_list_str).unwrap_or_else(|err| {
        wasm_bindgen::throw_val(JsValue::from(err.to_string()));
    });
    let value_arr = value_val.as_array().unwrap_or_else(|| {
        wasm_bindgen::throw_val(JsValue::from("Error converting to array"));
    });

    for val in value_arr.iter() {
        fill_value(&val.to_string(), &mut form_map).expect("fill_value 错误");
    }

    serde_json::to_string(&form_map).unwrap_or_else(|err| {
        // 如果序列化失败，也抛出 JavaScript 异常
        wasm_bindgen::throw_val(JsValue::from(err.to_string()));
    })
}

// 将表单map变成list
#[wasm_bindgen]
pub fn to_flat_list(form_map_str: &str) -> String {
    // 解析表单结构json
    let form_map: HashMap<String, schema::SchemaItem> =
        from_str(form_map_str).unwrap_or_else(|err| {
            wasm_bindgen::throw_val(JsValue::from(err.to_string()));
        });

    let vec = flat_form(form_map).unwrap_or_else(|err| {
        wasm_bindgen::throw_val(JsValue::from(err.to_string()));
    });
    serde_json::to_string(&vec).unwrap_or_else(|err| {
        // 如果序列化失败，也抛出 JavaScript 异常
        wasm_bindgen::throw_val(JsValue::from(err.to_string()));
    })
}

// 上面全过程合并的方法
#[wasm_bindgen]
pub fn analysis(form_design: &str, value_list_str: &str) -> String {
    let mut form_map = match deconstruct_form(form_design) {
        Ok(map) => map,
        Err(err) => {
            // 抛出 JavaScript 异常
            wasm_bindgen::throw_val(JsValue::from(err));
        }
    };
    let value_val: Value = from_str(value_list_str).unwrap_or_else(|err| {
        wasm_bindgen::throw_val(JsValue::from(err.to_string()));
    });
    let value_arr = value_val.as_array().unwrap_or_else(|| {
        wasm_bindgen::throw_val(JsValue::from("Error converting to array"));
    });

    for val in value_arr.iter() {
        fill_value(&val.to_string(), &mut form_map).expect("fill_value 错误");
    }

    let vec = flat_form(form_map).unwrap_or_else(|err| {
        wasm_bindgen::throw_val(JsValue::from(err.to_string()));
    });
    serde_json::to_string(&vec).unwrap_or_else(|err| {
        // 如果序列化失败，也抛出 JavaScript 异常
        wasm_bindgen::throw_val(JsValue::from(err.to_string()));
    })
}
