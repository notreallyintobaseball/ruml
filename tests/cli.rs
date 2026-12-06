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

// ---------------------------------------------------------------------------
// dot-to-image: a wrapper around `neato`
// ---------------------------------------------------------------------------

/// Runs ruml with `PATH` limited to `path_dir`, so only the neato we provide
/// (or none) can be found.
fn ruml_with_path(root: &Path, path_dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ruml"))
        .args(args)
        .current_dir(root)
        .env("PATH", path_dir)
        .output()
        .unwrap()
}

/// Directory holding a fake `neato` that logs its arguments to `calls.log`
/// and creates the file given with `-o`.
#[cfg(unix)]
fn fake_neato(root: &Path) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let bin = root.join("fakebin");
    fs::create_dir_all(&bin).unwrap();
    let script = bin.join("neato");
    fs::write(
        &script,
        r#"#!/bin/sh
dir="${0%/*}"
if [ "$1" = "-V" ]; then echo "neato fake" >&2; exit 0; fi
echo "$@" >> "$dir/calls.log"
out=""
while [ $# -gt 0 ]; do
  if [ "$1" = "-o" ]; then out="$2"; fi
  shift
done
echo image > "$out"
"#,
    )
    .unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    bin
}

#[test]
fn dot_to_image_explains_how_to_install_graphviz_when_neato_is_missing() {
    let root = workspace("no-neato");
    write(&root, "a.dot", "digraph {}");
    let empty = root.join("empty-bin");
    fs::create_dir_all(&empty).unwrap();

    let out = ruml_with_path(&root, &empty, &["dot-to-image"]);

    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("neato"), "stderr was: {stderr}");
    assert!(stderr.contains("Graphviz"), "stderr was: {stderr}");
    assert!(stderr.contains("install"), "stderr was: {stderr}");
    assert!(!root.join("a.png").exists());
}

#[cfg(unix)]
#[test]
fn dot_to_image_defaults_to_png_in_the_current_directory() {
    let root = workspace("defaults");
    write(&root, "a.dot", "digraph {}");
    write(&root, "sub/b.dot", "digraph {}");
    let bin = fake_neato(&root);

    let out = ruml_with_path(&root, &bin, &["dot-to-image"]);

    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(root.join("a.png").exists());
    assert!(!root.join("sub/b.png").exists(), "only the current directory is read");
    let calls = fs::read_to_string(bin.join("calls.log")).unwrap();
    assert!(calls.starts_with("-Tpng "), "calls were: {calls}");
    assert!(calls.contains("a.dot"));
}

#[cfg(unix)]
#[test]
fn dot_to_image_honors_format_and_output() {
    let root = workspace("format-output");
    write(&root, "a.dot", "digraph {}");
    let bin = fake_neato(&root);

    let out = ruml_with_path(&root, &bin, &["dot-to-image", "--format", "svg", "--output", "images"]);

    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(root.join("images/a.svg").exists());
    assert!(!root.join("a.png").exists());
    assert!(fs::read_to_string(bin.join("calls.log")).unwrap().starts_with("-Tsvg "));
}

#[test]
fn dot_to_image_rejects_unsupported_options() {
    let root = workspace("dot-to-image-usage");

    assert_eq!(ruml(&root, &["--format", "png"]).status.code(), Some(2));
    assert_eq!(ruml(&root, &["check", "--format", "png"]).status.code(), Some(2));
    assert_eq!(ruml(&root, &["dot-to-image", "--format"]).status.code(), Some(2));
    assert_eq!(ruml(&root, &["dot-to-image", "--format", "png; rm -rf /"]).status.code(), Some(2));
}

#[cfg(unix)]
#[test]
fn dot_to_image_recursively_converts_sub_directories_next_to_their_sources() {
    let root = workspace("d2i-recursive");
    write(&root, "a.dot", "digraph {}");
    write(&root, "sub/deep/b.dot", "digraph {}");
    write(&root, ".hidden/c.dot", "digraph {}");
    let bin = fake_neato(&root);

    let out = ruml_with_path(&root, &bin, &["dot-to-image", "--recursively"]);

    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(root.join("a.png").exists());
    assert!(root.join("sub/deep/b.png").exists());
    assert!(!root.join(".hidden/c.png").exists());
}

#[cfg(unix)]
#[test]
fn dot_to_image_recursively_with_output_keeps_the_directory_structure() {
    let root = workspace("d2i-recursive-output");
    write(&root, "a.dot", "digraph {}");
    write(&root, "sub/a.dot", "digraph {}");
    let bin = fake_neato(&root);

    let out = ruml_with_path(
        &root,
        &bin,
        &["dot-to-image", "--recursively", "--format", "svg", "--output", "images"],
    );

    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(root.join("images/a.svg").exists());
    assert!(root.join("images/sub/a.svg").exists());
    assert!(!root.join("sub/a.svg").exists());
}
