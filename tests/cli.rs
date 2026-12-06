//! Behaviour of the `ruml` binary as described in the README.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const GOOD: &str = r#"
entity { name = "Foo" }
entity { name = "Bar" }
entity_relationship { title = "t" body { Foo o2o Bar } }
"#;
const BAD: &str = "entity { name = ";

/// Fresh workspace under the system temp dir.
fn workspace(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ruml-cli-{}-{test}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(root: &Path, rel: &str, content: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

fn ruml(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ruml")).args(args).current_dir(root).output().unwrap()
}

#[test]
fn transpile_writes_dot_next_to_ruml_in_current_directory_only() {
    let root = workspace("transpile");
    write(&root, "a.ruml", GOOD);
    write(&root, "sub/b.ruml", GOOD);

    let out = ruml(&root, &[]);

    assert!(out.status.success());
    let dot = fs::read_to_string(root.join("a.dot")).unwrap();
    assert!(dot.starts_with("digraph"));
    assert!(dot.contains("\"Foo\" -> \"Bar\""));
    assert!(!root.join("sub/b.dot").exists());
}

#[test]
fn recursively_transpiles_sub_directories() {
    let root = workspace("recursive");
    write(&root, "a.ruml", GOOD);
    write(&root, "sub/deep/b.ruml", GOOD);

    assert!(ruml(&root, &["--recursively"]).status.success());

    assert!(root.join("a.dot").exists());
    assert!(root.join("sub/deep/b.dot").exists());
}

#[test]
fn output_writes_dot_files_to_the_given_directory() {
    let root = workspace("output");
    write(&root, "a.ruml", GOOD);
    write(&root, "sub/b.ruml", GOOD);

    assert!(ruml(&root, &["--output", "out"]).status.success());

    assert!(root.join("out/a.dot").exists());
    assert!(!root.join("a.dot").exists());
    assert!(!root.join("out/sub").exists());
}

#[test]
fn recursively_with_output_keeps_the_directory_structure() {
    let root = workspace("recursive-output");
    write(&root, "a.ruml", GOOD);
    write(&root, "sub/a.ruml", GOOD);

    assert!(ruml(&root, &["--recursively", "--output", "out"]).status.success());

    assert!(root.join("out/a.dot").exists());
    assert!(root.join("out/sub/a.dot").exists());
    assert!(!root.join("sub/a.dot").exists());
}

#[test]
fn check_passes_without_writing_files() {
    let root = workspace("check-ok");
    write(&root, "a.ruml", GOOD);

    let out = ruml(&root, &["check"]);

    assert!(out.status.success());
    assert!(!root.join("a.dot").exists());
}

#[test]
fn check_reports_syntax_problems_and_fails() {
    let root = workspace("check-bad");
    write(&root, "good.ruml", GOOD);
    write(&root, "bad.ruml", BAD);

    let out = ruml(&root, &["check"]);

    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("bad.ruml"), "stderr was: {stderr}");
    assert!(!stderr.contains("good.ruml"));
}

#[test]
fn check_only_looks_in_sub_directories_when_recursive() {
    let root = workspace("check-recursive");
    write(&root, "good.ruml", GOOD);
    write(&root, "sub/bad.ruml", BAD);

    assert!(ruml(&root, &["check"]).status.success());
    assert_eq!(ruml(&root, &["check", "--recursively"]).status.code(), Some(1));
}

#[test]
fn a_bad_file_does_not_stop_the_other_files() {
    let root = workspace("keep-going");
    write(&root, "a_bad.ruml", BAD);
    write(&root, "b_good.ruml", GOOD);

    let out = ruml(&root, &[]);

    assert_eq!(out.status.code(), Some(1));
    assert!(root.join("b_good.dot").exists());
    assert!(!root.join("a_bad.dot").exists());
}

#[test]
fn unknown_arguments_are_a_usage_error() {
    let root = workspace("usage");

    assert_eq!(ruml(&root, &["--nope"]).status.code(), Some(2));
    assert_eq!(ruml(&root, &["--output"]).status.code(), Some(2));
    assert_eq!(ruml(&root, &["check", "--output", "x"]).status.code(), Some(2));
}
