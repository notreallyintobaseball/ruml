//! Command line behaviour described in the README.
//!
//! ```text
//! ruml [check] [--recursively] [--output <dir>]
//! ```

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const USAGE: &str = "usage: ruml [check] [--recursively] [--output <dir>]";

#[derive(Debug, Default, PartialEq)]
pub struct Options {
    pub check: bool,
    pub recursively: bool,
    pub output: Option<PathBuf>,
}

pub fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut opts = Options::default();
    let mut iter = args.iter().enumerate();
    while let Some((i, arg)) = iter.next() {
        match arg.as_str() {
            "check" if i == 0 => opts.check = true,
            "--recursively" => opts.recursively = true,
            "--output" => match iter.next() {
                Some((_, dir)) => opts.output = Some(PathBuf::from(dir)),
                None => return Err("--output needs a directory".into()),
            },
            other => match other.strip_prefix("--output=") {
                Some(dir) if !dir.is_empty() => opts.output = Some(PathBuf::from(dir)),
                _ => return Err(format!("unexpected argument `{other}`")),
            },
        }
    }
    if opts.check && opts.output.is_some() {
        return Err("--output cannot be used with check".into());
    }
    Ok(opts)
}

/// `.ruml` files under `root`, sorted. Hidden directories are skipped.
pub fn find_files(root: &Path, recursively: bool) -> io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir)? {
            let path = entry?.path();
            let hidden = path.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'));
            if path.is_dir() {
                if recursively && !hidden {
                    pending.push(path);
                }
            } else if path.extension().is_some_and(|e| e == "ruml") {
                found.push(path);
            }
        }
    }
    found.sort();
    Ok(found)
}

fn destination(root: &Path, source: &Path, output: &Option<PathBuf>) -> PathBuf {
    match output {
        Some(dir) => dir.join(source.strip_prefix(root).unwrap_or(source)).with_extension("dot"),
        None => source.with_extension("dot"),
    }
}

/// Runs the command from `root`. Returns the process exit code:
/// 0 success, 1 when a file failed, 2 for bad usage.
pub fn run(args: &[String], root: &Path) -> i32 {
    let opts = match parse_args(args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("ruml: {e}\n{USAGE}");
            return 2;
        }
    };
    let files = match find_files(root, opts.recursively) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("ruml: cannot read {}: {e}", root.display());
            return 1;
        }
    };

    let mut failures = 0;
    for file in &files {
        let shown = file.strip_prefix(root).unwrap_or(file).display();
        let result = fs::read_to_string(file)
            .map_err(|e| e.to_string())
            .and_then(|src| crate::transpile(&src).map_err(|e| e.to_string()));
        match result {
            Err(e) => {
                eprintln!("{shown}: {e}");
                failures += 1;
            }
            Ok(_) if opts.check => println!("{shown}: ok"),
            Ok(dot) => {
                let target = destination(root, file, &opts.output);
                let written = target
                    .parent()
                    .map_or(Ok(()), fs::create_dir_all)
                    .and_then(|_| fs::write(&target, dot));
                match written {
                    Ok(()) => println!("{shown} -> {}", target.display()),
                    Err(e) => {
                        eprintln!("{}: {e}", target.display());
                        failures += 1;
                    }
                }
            }
        }
    }
    if failures > 0 {
        eprintln!("ruml: {failures} of {} file(s) failed", files.len());
        return 1;
    }
    0
}
