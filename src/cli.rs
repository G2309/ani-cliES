use clap::Parser;

#[derive(Parser, Debug, Clone)]
#[command(
    name = "anicli-es",
    version = "2.0.0",
    about = "Ver anime desde terminal o rofi"
)]
pub struct Cli {
    /// Búsqueda inicial
    pub query: Option<String>,
    /// Forzar modo rofi
    #[arg(long)]
    pub rofi: bool,
    /// Forzar modo terminal
    #[arg(long)]
    pub term: bool,
    /// Tema de rofi a usar
    #[arg(long)]
    pub theme: Option<String>,
}

// Decide si se usa rofi según los flags y el entorno ya resuelto.
pub fn use_rofi(args: &Cli, rofi_available: bool, in_terminal: bool) -> bool {
    args.rofi || (!args.term && !in_terminal && rofi_available)
}
