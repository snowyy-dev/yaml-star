mod cvals;
mod yaml2node;

use std::path::{Path, PathBuf};
use cvals::{CppHeader, CppNode};
use yaml_serde::{Value, from_str};
use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about = "Turns yaml config files into compilable cpp")]
struct Args {
    input: PathBuf,

    #[arg(short, long)]
    output: Option<PathBuf>,

    #[arg(short, long, default_value = "Config")]
    namespace: String,
}

fn parse_yaml_file(path: &Path, namespace: String) -> CppHeader {
    let content = std::fs::read_to_string(path).expect(&format!("Failed to read YAML file: {:?}", path));

    let yaml: Value = from_str(&content).expect("Failed to parse YAML content");

    let mut header = CppHeader::new(namespace, path.to_path_buf());

    yaml2node::traverse(&yaml, "", &mut header);

    header
}

fn main() {
    let args = Args::parse();

    let output_path = args.output.unwrap_or_else(|| {
        args.input.with_extension("hpp")
    });

    println!("Processing {:?} -> {:?}", args.input, output_path);
    let header = parse_yaml_file(&args.input, args.namespace);

    let header_str_cpp = header.to_cpp();
    std::fs::write(&output_path, header_str_cpp).expect(&format!("Failed to write C++ header to {:?}", output_path));

    println!("Success! Created namespace '{}' in {:?}", header.namespace, output_path);
}