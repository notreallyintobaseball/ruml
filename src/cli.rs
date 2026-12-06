//! Command line behaviour described in the README.
//!
//! ```text
//! ruml [--recursively] [--output <dir>]
//! ruml check [--recursively]
//! ruml dot-to-image [--recursively] [--format <format>] [--output <dir>]
//! ```

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command as Process;

pub const USAGE: &str = "usage: ruml [--recursively] [--output <dir>]
       ruml check [--recursively]
       ruml dot-to-image [--recursively] [--format <format>] [--output <dir>]";

pub const DEFAULT_FORMAT: &str = "png";

/// Graphviz layout program used to draw `.dot` files. ruml pins node
/// positions, which only `neato` honors.
const RENDERER: &str = "neato";

#[derive(Debug, Default, PartialEq, Clone, Copy)]
pub enum Command {
    /// Convert `.ruml` files to `.dot` files.
    #[default]
    Transpile,
    /// Check `.ruml` syntax only.
    Check,
    /// Convert `.dot` files to images with `neato`.
    DotToImage,
}

#[derive(Debug, Default, PartialEq)]
pub struct Options {
    pub command: Command,
    pub recursively: bool,
    pub output: Option<PathBuf>,
    pub format: Option<String>,
}

pub fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut opts = Options::default();
    let mut iter = args.iter().enumerate();
    while let Some((i, arg)) = iter.next() {
        match arg.as_str() {
            "check" if i == 0 => opts.command = Command::Check,
            "dot-to-image" if i == 0 => opts.command = Command::DotToImage,
            "--recursively" => opts.recursively = true,
            "--output" => match iter.next() {
                Some((_, dir)) => opts.output = Some(PathBuf::from(dir)),
                None => return Err("--output needs a directory".into()),
            },
            "--format" => match iter.next() {
                Some((_, format)) => opts.format = Some(format.clone()),
                None => return Err("--format needs a value such as png or svg".into()),
            },
            other => {
                if let Some(dir) = other.strip_prefix("--output=").filter(|d| !d.is_empty()) {
                    opts.output = Some(PathBuf::from(dir));
                } else if let Some(f) = other.strip_prefix("--format=").filter(|f| !f.is_empty()) {
                    opts.format = Some(f.to_string());
                } else {
                    return Err(format!("unexpected argument `{other}`"));
                }
            }
        }
    }
    match opts.command {
        Command::Check if opts.output.is_some() => {
            return Err("--output cannot be used with check".into());
        }
        Command::Check | Command::Transpile if opts.format.is_some() => {
            return Err("--format can only be used with dot-to-image".into());
        }
        _ => {}
    }
    if let Some(format) = &opts.format {
        let valid = !format.is_empty()
            && format.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, ':' | '_' | '-'));
        if !valid {
            return Err(format!("invalid format `{format}`"));
        }
    }
    Ok(opts)
}

/// Files with `extension` under `root`, sorted. Hidden directories are skipped.
pub fn find_files(root: &Path, extension: &str, recursively: bool) -> io::Result<Vec<PathBuf>> {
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
            } else if path.extension().is_some_and(|e| e == extension) {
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

fn missing_renderer_message() -> String {
    format!(
        "`{RENDERER}` was not found. dot-to-image is a wrapper around the Graphviz `{RENDERER}` \
command, so Graphviz must be installed and `{RENDERER}` must be on your PATH.
Install Graphviz:
  macOS:           brew install graphviz
  Debian/Ubuntu:   sudo apt install graphviz
  Fedora:          sudo dnf install graphviz
  Windows:         winget install graphviz
  other:           https://graphviz.org/download/"
    )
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
    if opts.command == Command::DotToImage {
        return dot_to_image(&opts, root);
    }
    let files = match find_files(root, "ruml", opts.recursively) {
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
            Ok(_) if opts.command == Command::Check => println!("{shown}: ok"),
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

/// Wraps `neato -T<format> <file>.dot -o <output>/<file>.<format>`. Files found
/// in sub-directories keep their relative path under the output directory.
fn dot_to_image(opts: &Options, root: &Path) -> i32 {
    match Process::new(RENDERER).arg("-V").output() {
        Ok(_) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            eprintln!("ruml: {}", missing_renderer_message());
            return 1;
        }
        Err(e) => {
            eprintln!("ruml: cannot run `{RENDERER}`: {e}");
            return 1;
        }
    }

    let format = opts.format.as_deref().unwrap_or(DEFAULT_FORMAT);
    // `svg:cairo` style formats still produce a plain `.svg` file name.
    let extension = format.split(':').next().unwrap_or(format);
    let out_dir = root.join(opts.output.as_deref().unwrap_or(Path::new(".")));
    let files = match find_files(root, "dot", opts.recursively) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("ruml: cannot read {}: {e}", root.display());
            return 1;
        }
    };
    if let Err(e) = fs::create_dir_all(&out_dir) {
        eprintln!("ruml: cannot create {}: {e}", out_dir.display());
        return 1;
    }

    let mut failures = 0;
    for file in &files {
        let shown = file.strip_prefix(root).unwrap_or(file).display();
        let target = out_dir.join(file.strip_prefix(root).unwrap_or(file)).with_extension(extension);
        if let Some(parent) = target.parent() {
            if let Err(e) = fs::create_dir_all(parent) {
                eprintln!("{}: {e}", parent.display());
                failures += 1;
                continue;
            }
        }
        let status = Process::new(RENDERER)
            .arg(format!("-T{format}"))
            .arg(file)
            .arg("-o")
            .arg(&target)
            .status();
        match status {
            Ok(s) if s.success() => println!("{shown} -> {}", target.display()),
            Ok(s) => {
                eprintln!("{shown}: {RENDERER} failed ({s})");
                failures += 1;
            }
            Err(e) => {
                eprintln!("{shown}: cannot run `{RENDERER}`: {e}");
                failures += 1;
            }
        }
    }
    if failures > 0 {
        eprintln!("ruml: {failures} of {} file(s) failed", files.len());
        return 1;
    }
    0
}
