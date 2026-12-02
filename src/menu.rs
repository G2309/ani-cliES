use dialoguer::theme::ColorfulTheme;
use dialoguer::{Input, Select};
use regex::Regex;
use std::io::{IsTerminal, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use crate::model::COVER_THEME;

pub trait Menu {
    fn select(
        &self,
        options: &[String],
        prompt: &str,
        icons: Option<&[Option<String>]>,
        cover: Option<&Path>,
    ) -> Option<usize>;
    fn input_text(&self, prompt: &str) -> Option<String>;
    fn notify(&self, message: &str, wait: bool);
}

pub struct TerminalMenu;

pub struct RofiMenu {
    pub theme: Option<String>,
}

pub fn is_running_in_terminal() -> bool {
    std::io::stdin().is_terminal() && std::io::stdout().is_terminal()
}

pub fn is_rofi_available() -> bool {
    std::env::var_os("PATH")
        .map(|paths| std::env::split_paths(&paths).any(|dir| dir.join("rofi").is_file()))
        .unwrap_or(false)
}

// Quita los códigos de color ANSI antes de mostrar un mensaje en una notificación.
// strip_ansi("\x1b[94mBuscando: naruto\x1b[0m") -> "Buscando: naruto"
// strip_ansi("Sin colores") -> "Sin colores"
// strip_ansi("") -> ""
// Reutiliza Regex::new(r"\x1b\[\d+m") y replace_all().
pub fn strip_ansi(message: &str) -> String {
    todo!()
}

// Convierte la salida real de `rofi -dmenu -format i` en un índice.
// parse_rofi_index("3\n") -> Some(3)
// parse_rofi_index("0\n") -> Some(0)
// parse_rofi_index("\n") -> None
// parse_rofi_index("abc") -> None (cancelado o salida inesperada)
// Reutiliza str::trim() y str::parse::<usize>().ok(); nunca usa unwrap sobre la salida de rofi.
pub fn parse_rofi_index(stdout: &str) -> Option<usize> {
    todo!()
}

// Construye la entrada que se pasa por stdin a rofi, con el formato real de iconos.
// build_rofi_input(&["Naruto", "Salir"], Some(&[Some("/tmp/a.jpg"), None])) -> "Naruto\0icon\x1f/tmp/a.jpg\nSalir\n"
// con icons de longitud distinta a options -> "Naruto\nSalir\n" (sin iconos)
// con Some(&[None, None]) -> "Naruto\nSalir\n"
// build_rofi_input(&[], None) -> ""
// Reutiliza los literales "\0icon\x1f" y "\n", y la comprobación icons.len() == options.len().
pub fn build_rofi_input(options: &[String], icons: Option<&[Option<String>]>) -> String {
    todo!()
}

// Arma el comando rofi; extra son argumentos ya construidos por el llamador.
// rofi_command("Selecciona:", None, &["-format", "i"]) -> ["rofi", "-dmenu", "-i", "-p", "Selecciona:", "-format", "i"]
// rofi_command("Buscar anime:", Some("/tema.rasi"), &[]) -> ["rofi", "-dmenu", "-i", "-p", "Buscar anime:", "-theme", "/tema.rasi"]
// rofi_command("", None, &[]) -> ["rofi", "-dmenu", "-i", "-p", ""]
// Reutiliza el orden de la v1: -dmenu, -i, -p <prompt>, luego -theme y luego extra.
pub fn rofi_command(prompt: &str, theme: Option<&str>, extra: &[String]) -> Vec<String> {
    todo!()
}

// Sustituye %s en COVER_THEME por la ruta de la portada.
// cover_theme(Path::new("/tmp/a.jpg")) -> COVER_THEME con 'background-image: url("/tmp/a.jpg", height);'
// cover_theme(Path::new("")) -> url("", height)
// Reutiliza COVER_THEME y str::replace("%s", ...); la ruta se pasa tal cual, sin comillas extra.
pub fn cover_theme(cover: &Path) -> String {
    todo!()
}

// Construye el comando notify-send para un aviso sin colores.
// notify_command("Error en busqueda") -> ["notify-send", "-a", "anicli-es", "anicli-es", "Error en busqueda"]
// notify_command("\x1b[91mError\x1b[0m") -> [..., "Error"]
// notify_command("") -> [..., ""]
// Reutiliza strip_ansi; el fallback a `rofi -e` lo hace RofiMenu::notify, no esta función.
pub fn notify_command(message: &str) -> Vec<String> {
    todo!()
}

impl Menu for RofiMenu {
    // Muestra el menú en rofi y devuelve el índice elegido; la salida real de `rofi -dmenu -format i` es "3\n".
    // select(&["Naruto", "Salir"], ...) con stdout "0\n" -> Some(0)
    // con stdout "1\n" -> Some(1)
    // con stdout "\n" o returncode 1 (Esc) -> None
    // con options vacío -> None, sin llegar a ejecutar rofi
    // Reutiliza rofi_command, build_rofi_input, cover_theme, parse_rofi_index y Command con Stdio::piped() y write_all() al stdin.
    fn select(
        &self,
        options: &[String],
        prompt: &str,
        icons: Option<&[Option<String>]>,
        cover: Option<&Path>,
    ) -> Option<usize> {
        todo!()
    }

    // Pide texto con rofi -dmenu; el stdin se pasa vacío para que no lea la terminal.
    // input_text("Buscar anime: ") con stdout "naruto\n" -> Some("naruto")
    // con stdout "\n" -> Some("") (el llamador lo trata como salida)
    // con returncode 1 (Esc) -> None
    // Reutiliza rofi_command, Command con input="" como stdin y String::trim().
    fn input_text(&self, prompt: &str) -> Option<String> {
        todo!()
    }

    // Notifica sólo los avisos (wait=true); el progreso no notifica.
    // notify("Reproduciendo...", wait=false) -> no ejecuta ningún comando
    // notify("\x1b[91mError\x1b[0m", wait=true) -> ejecuta notify_command("Error")
    // si notify-send falla -> ejecuta ["rofi", "-e", "Error"]
    // Reutiliza notify_command, strip_ansi y Command::status().
    fn notify(&self, message: &str, wait: bool) {
        todo!()
    }
}

impl Menu for TerminalMenu {
    // Muestra un menú de flechas con dialoguer.
    // select(["Naruto", "Salir"], ...) con Enter en la primera -> Some(0)
    // Esc o Ctrl-C (interact_opt Err o None) -> None
    // options vacío -> None
    // Reutiliza Select::with_theme(&ColorfulTheme::default()), .with_prompt(prompt), .items(options), .default(0) y .interact_opt().ok().flatten().
    fn select(
        &self,
        options: &[String],
        prompt: &str,
        _icons: Option<&[Option<String>]>,
        _cover: Option<&Path>,
    ) -> Option<usize> {
        todo!()
    }

    // Pide texto por la terminal.
    // input_text("Buscar anime: ") con "naruto\n" -> Some("naruto")
    // con "" -> Some("") (el llamador lo trata como salida)
    // EOF o Ctrl-C (interact_text Err) -> None
    // Reutiliza Input::<String>::with_theme(&ColorfulTheme::default()), .with_prompt(prompt) y .interact_text().ok().
    fn input_text(&self, prompt: &str) -> Option<String> {
        todo!()
    }

    // Imprime un mensaje y, si wait=true, espera Enter.
    // notify("Buscando: naruto", false) -> imprime "Buscando: naruto" por stdout
    // notify("Error", true) -> imprime y espera una línea de stdin
    // notify("", false) -> imprime una línea vacía
    // Reutiliza println!, std::io::stdin().read_line() cuando wait=true.
    fn notify(&self, message: &str, wait: bool) {
        todo!()
    }
}
