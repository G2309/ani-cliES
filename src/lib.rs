#![allow(dead_code, unused_imports, unused_variables)]

pub mod app;
pub mod cache;
pub mod cli;
pub mod http;
pub mod jkanime;
pub mod menu;
pub mod model;
pub mod player;

use anyhow::Result;

use crate::app::AniCli;
use crate::cli::{use_rofi, Cli};
use crate::menu::{is_rofi_available, is_running_in_terminal, RofiMenu, TerminalMenu};

// Punto de entrada: elige el menú, construye AniCli y ejecuta el bucle principal.
// run(Cli { query: None, rofi: false, term: false, theme: None }) en terminal -> usa TerminalMenu
// run(Cli { rofi: true, .. }) sin rofi instalado -> Err("rofi no esta instalado")
// run(Cli { rofi: true, theme: Some("/tema.rasi"), .. }) -> RofiMenu con ese tema
// run(Cli { query: Some("naruto"), .. }) -> AniCli::run(Some("naruto"))
// Reutiliza cli::use_rofi, menu::{is_rofi_available, is_running_in_terminal, RofiMenu, TerminalMenu} y app::AniCli; use_icons = use_rofi.
pub fn run(cli: Cli) -> Result<()> {
    todo!()
}
