use anicli_es::cli::Cli;
use clap::Parser;

fn main() {
    let cli = Cli::parse();
    if let Err(err) = anicli_es::run(cli) {
        eprintln!("anicli-es: {err}");
        std::process::exit(1);
    }
}
