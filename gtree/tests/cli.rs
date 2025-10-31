use std::collections::{HashMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::process::Command;
use assert_cmd::prelude::*;
use predicates::prelude::*;
use regex::Regex;

// DOT言語の出力を正規化するヘルパー関数
fn normalize_dot_output(dot_str: &str) -> Result<String, Box<dyn Error>> {
    let node_re = Regex::new(r#"\s*(n\d+)\s*\[label="([^"]+)"\];"#)?;
    let edge_re = Regex::new(r#"\s*(n\d+)\s*->\s*(n\d+);"#)?;

    let mut id_to_label = HashMap::new();
    for cap in node_re.captures_iter(dot_str) {
        id_to_label.insert(cap[1].to_string(), cap[2].to_string());
    }

    let mut edges = BTreeSet::new();
    for cap in edge_re.captures_iter(dot_str) {
        let parent_label = id_to_label.get(&cap[1]).ok_or("Invalid parent id")?;
        let child_label = id_to_label.get(&cap[2]).ok_or("Invalid child id")?;
        edges.insert(format!("\"{}\" -> \"{}\";", parent_label, child_label));
    }
    
    let mut result = String::from("digraph G {\n");
    result.push_str("  rankdir=LR;\n");
    for edge in edges {
        result.push_str(&format!("  {}\n", edge));
    }
    result.push('}');
    Ok(result)
}

// --- テストケース ---

const ZOO_PATH: &str = "/tmp/zoo";

#[test]
fn test_text_output_zoo() -> Result<(), Box<dyn Error>> {
    let expected = fs::read_to_string("tests/expected/zoo_tree.txt")?;
    let mut cmd = Command::cargo_bin("gtree")?;
    cmd.arg(ZOO_PATH)
       .assert()
       .success()
       .stdout(predicate::eq(expected.as_str()));
    Ok(())
}

#[test]
fn test_text_output_zoo_all() -> Result<(), Box<dyn Error>> {
    let expected = fs::read_to_string("tests/expected/zoo_tree_all.txt")?;
    let mut cmd = Command::cargo_bin("gtree")?;
    cmd.arg("-a").arg(ZOO_PATH)
       .assert()
       .success()
       .stdout(predicate::eq(expected.as_str()));
    Ok(())
}

#[test]
fn test_dot_output_zoo() -> Result<(), Box<dyn Error>> {
    let expected_raw = fs::read_to_string("tests/expected/zoo_graph.dot")?;
    let mut cmd = Command::cargo_bin("gtree")?;
    let output = cmd.arg("--dot").arg(ZOO_PATH).output()?;
    
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout)?;
    let normalized_output = normalize_dot_output(&stdout)?;

    assert_eq!(normalized_output.trim(), expected_raw.trim());
    Ok(())
}

#[test]
fn test_dot_output_zoo_all() -> Result<(), Box<dyn Error>> {
    let expected_raw = fs::read_to_string("tests/expected/zoo_graph_all.dot")?;
    let mut cmd = Command::cargo_bin("gtree")?;
    let output = cmd.arg("--dot").arg("-a").arg(ZOO_PATH).output()?;

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout)?;
    let normalized_output = normalize_dot_output(&stdout)?;
    
    assert_eq!(normalized_output.trim(), expected_raw.trim());
    Ok(())
}

#[test]
fn test_invalid_path() -> Result<(), Box<dyn Error>> {
    let mut cmd = Command::cargo_bin("gtree")?;
    cmd.arg("path/that/does/not/exist")
       .assert()
       .failure()
       .stderr(predicate::str::contains("is not a directory"));
    Ok(())
}
