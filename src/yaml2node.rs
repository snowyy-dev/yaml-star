use yaml_serde::{Value};
use std::path::PathBuf;
use crate::cvals::{CppHeader, CppNode};

fn try_get_list(seq: &Vec<Value>) -> Option<CppNode> {
    if seq.is_empty() { return None; }

    match seq.first()? {
        Value::Bool(_) => {
            let vals: Vec<bool> = seq.iter().filter_map(|v| v.as_bool()).collect();
            if vals.len() == seq.len() { return Some(CppNode::BoolList { name: "".into(), value: vals }); }
        }
        Value::Number(n) if n.is_i64() || n.is_u64() => {
            let vals: Vec<i64> = seq.iter().filter_map(|v| v.as_i64()).collect();
            if vals.len() == seq.len() { return Some(CppNode::IntegerList { name: "".into(), value: vals }); }
        }
        Value::Number(_) => {
            let vals: Vec<f64> = seq.iter().filter_map(|v| v.as_f64()).collect();
            if vals.len() == seq.len() { return Some(CppNode::FloatList { name: "".into(), value: vals }); }
        }
        Value::String(_) => {
            let vals: Vec<String> = seq.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect();
            if vals.len() == seq.len() { return Some(CppNode::StringList { name: "".into(), value: vals }); }
        }
        _ => return None,
    }
    None
}

pub fn traverse(value: &Value, prefix: &str, header: &mut CppHeader) {
    match value {
        Value::Mapping(map) => {
            for (k, v) in map {
                let key_str = k.as_str().unwrap_or("unknown_key");
                let new_name = if prefix.is_empty() {
                    key_str.to_string()
                } else {
                    format!("{}_{}", prefix, key_str)
                };

                if v.is_mapping() {
                    traverse(v, &new_name, header);
                } else {
                    if let Some(node) = create_node(&new_name, v) {
                        header.nodes.push(node);
                    }
                }
            }
        }
        _ => {
            if let Some(node) = create_node("root", value) {
                header.nodes.push(node);
            }
        }
    }
}

fn create_node(name: &str, v: &Value) -> Option<CppNode> {
    match v {
        Value::Bool(b) => Some(CppNode::Bool { name: name.to_string(), value: *b }),
        Value::Number(n) if n.is_i64() || n.is_u64() => {
            Some(CppNode::Integer { name: name.to_string(), value: n.as_i64().unwrap() })
        }
        Value::Number(n) => Some(CppNode::Float { name: name.to_string(), value: n.as_f64().unwrap() }),
        Value::String(s) => Some(CppNode::String { name: name.to_string(), value: s.clone() }),
        Value::Sequence(seq) => {
            if let Some(mut list_node) = try_get_list(seq) {
                match &mut list_node {
                    CppNode::BoolList { name: n, .. } |
                    CppNode::StringList { name: n, .. } |
                    CppNode::IntegerList { name: n, .. } |
                    CppNode::FloatList { name: n, .. } => *n = name.to_string(),
                    _ => {}
                }
                Some(list_node)
            } else {
                None
            }
        }
        _ => None,
    }
}