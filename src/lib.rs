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
pub fn run(cli: Cli) -> Result<()> {
    let rofi_available = is_rofi_available();
    let in_terminal = is_running_in_terminal();

    if use_rofi(&cli, rofi_available, in_terminal) {
        if !rofi_available {
            anyhow::bail!("rofi no esta instalado");
        }
        let menu = RofiMenu {
            theme: cli.theme.clone(),
        };
        AniCli {
            menu,
            use_icons: true,
        }
        .run(cli.query)
    } else {
        AniCli {
            menu: TerminalMenu,
            use_icons: false,
        }
        .run(cli.query)
    }
}
