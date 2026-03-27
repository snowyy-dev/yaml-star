use std::path::PathBuf;

static CPP_HEADER_TEMPLATE: &str = r#"#pragma once
#include <string_view>
#include <cstdint>
#include <array>

namespace %namespace% {
%body%
}
"#;

pub struct CppHeader {
    pub namespace: String,
    pub path: PathBuf,
    pub nodes: Vec<CppNode>,
}

pub enum CppNode {
    Bool{
        name: String,
        value: bool
    },
    String{
        name: String,
        value: String
    },
    Integer{
        name: String,
        value: i64
    },
    Float{
        name: String,
        value: f64
    },
    FloatList{
        name: String,
        value: Vec<f64>
    },
    IntegerList{
        name: String,
        value: Vec<i64>
    },
    BoolList{
        name: String,
        value: Vec<bool>
    },
    StringList{
        name: String,
        value: Vec<String>
    }
}

impl CppNode {
    pub fn to_cpp(&self) -> String {
        let mut line = String::new();

        match self {
            CppNode::Bool { name, value } => {
                format!("inline constexpr bool {} = {};", name, value)
            },
            CppNode::String { name, value } => {
                format!("inline constexpr std::string_view {} = \"{}\";", name, value)
            },
            CppNode::Integer { name, value } => {
                format!("inline constexpr int64_t {} = {};", name, value)
            },
            CppNode::Float { name, value } => {
                format!("inline constexpr double {} = {};", name, value)
            },
            CppNode::FloatList { name, value } => {
                let values = value.iter().map(|v| v.to_string()).collect::<Vec<String>>().join(", ");
                format!("inline constexpr std::array<double,{}> {} = {{{}}};", value.len() ,name, values)
            },
            CppNode::IntegerList { name, value } => {
                let values = value.iter().map(|v| v.to_string()).collect::<Vec<String>>().join(", ");
                format!("inline constexpr std::array<int64_t,{}> {} = {{{}}};", value.len() ,name, values)
            },
            CppNode::BoolList { name, value } => {
                let values = value.iter().map(|v| v.to_string()).collect::<Vec<String>>().join(", ");
                format!("inline constexpr std::array<bool,{}> {} = {{{}}};", value.len() ,name, values)
            },
            CppNode::StringList { name, value } => {
                let values = value.iter().map(|v| format!("\"{}\"", v)).collect::<Vec<String>>().join(", ");
                format!("inline constexpr std::array<std::string_view,{}> {} = {{{}}};", value.len() ,name, values)
            }
        }
    }
}

impl CppHeader {
    pub fn new(namespace: String, path: PathBuf) -> Self {
        CppHeader {
            namespace,
            path,
            nodes: vec![],
        }
    }
    pub fn to_cpp(&self) -> String {
        let body = self.nodes.iter().map(|node| node.to_cpp()).collect::<Vec<String>>().join("\n");
        CPP_HEADER_TEMPLATE.replace("%namespace%", &self.namespace).replace("%body%", &body)
    }
}