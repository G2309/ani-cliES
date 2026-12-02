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
// use_rofi(Cli { rofi: true, term: false, .. }, false, false) -> true
// use_rofi(Cli { rofi: false, term: true, .. }, true, false) -> false
// use_rofi(Cli { rofi: true, term: true, .. }, false, true) -> true (--rofi gana sobre --term)
// use_rofi(sin flags, true, false) -> true (lanzado desde launcher, sin tty)
// use_rofi(sin flags, true, true) -> false (terminal interactiva)
// use_rofi(sin flags, false, false) -> false
// Reutiliza los campos Cli::rofi y Cli::term; recibe is_rofi_available() e is_running_in_terminal() ya evaluados.
pub fn use_rofi(args: &Cli, rofi_available: bool, in_terminal: bool) -> bool {
    todo!()
}
