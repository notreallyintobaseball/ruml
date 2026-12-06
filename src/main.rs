fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = match std::env::current_dir() {
        Ok(dir) => dir,
        Err(e) => {
            eprintln!("ruml: cannot read the current directory: {e}");
            std::process::exit(1);
        }
    };
    std::process::exit(ruml::cli::run(&args, &root));
}
