//! `cad`: command-line surface of cadai. `cad help` lists the commands.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(cad_cli::run(&args));
}
