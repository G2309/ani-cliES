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
pub fn strip_ansi(message: &str) -> String {
    Regex::new(r"\x1b\[\d+m")
        .unwrap()
        .replace_all(message, "")
        .into_owned()
}

// Convierte la salida real de `rofi -dmenu -format i` en un índice.
pub fn parse_rofi_index(stdout: &str) -> Option<usize> {
    stdout.trim().parse().ok()
}

// Construye la entrada que se pasa por stdin a rofi, con el formato real de iconos.
pub fn build_rofi_input(options: &[String], icons: Option<&[Option<String>]>) -> String {
    match icons.filter(|icons| icons.len() == options.len()) {
        Some(icons) => options
            .iter()
            .zip(icons)
            .map(|(option, icon)| match icon {
                Some(path) => format!("{option}\0icon\x1f{path}\n"),
                None => format!("{option}\n"),
            })
            .collect(),
        None => options.iter().map(|option| format!("{option}\n")).collect(),
    }
}

// Arma el comando rofi; extra son argumentos ya construidos por el llamador.
pub fn rofi_command(prompt: &str, theme: Option<&str>, extra: &[String]) -> Vec<String> {
    let mut cmd = vec![
        "rofi".into(),
        "-dmenu".into(),
        "-i".into(),
        "-p".into(),
        prompt.into(),
    ];
    if let Some(theme) = theme {
        cmd.push("-theme".into());
        cmd.push(theme.into());
    }
    cmd.extend(extra.iter().cloned());
    cmd
}

// Sustituye %s en COVER_THEME por la ruta de la portada.
pub fn cover_theme(cover: &Path) -> String {
    let path = cover.to_string_lossy();
    COVER_THEME.replace("%s", &path)
}

// Indica si notify-send no se pudo lanzar y hay que usar rofi -e.
pub fn notify_requires_fallback(result: &std::io::Result<()>) -> bool {
    result.is_err()
}

// Construye el comando notify-send para un aviso sin colores.
pub fn notify_command(message: &str) -> Vec<String> {
    vec![
        "notify-send".into(),
        "-a".into(),
        "anicli-es".into(),
        "anicli-es".into(),
        strip_ansi(message),
    ]
}

impl Menu for RofiMenu {
    // Muestra el menú en rofi y devuelve el índice elegido; la salida real de `rofi -dmenu -format i` es "3\n".
    fn select(
        &self,
        options: &[String],
        prompt: &str,
        icons: Option<&[Option<String>]>,
        cover: Option<&Path>,
    ) -> Option<usize> {
        if options.is_empty() {
            return None;
        }

        let mut extra = vec!["-format".to_string(), "i".to_string()];
        if let Some(cover) = cover {
            extra.push("-theme-str".to_string());
            extra.push(cover_theme(cover));
        }
        if icons.is_some() {
            extra.push("-show-icons".to_string());
        }

        let cmd = rofi_command(prompt, self.theme.as_deref(), &extra);
        let mut child = Command::new(&cmd[0])
            .args(&cmd[1..])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .ok()?;
        {
            let mut stdin = child.stdin.take()?;
            stdin
                .write_all(build_rofi_input(options, icons).as_bytes())
                .ok()?;
        }
        let output = child.wait_with_output().ok()?;
        if !output.status.success() {
            return None;
        }
        parse_rofi_index(&String::from_utf8_lossy(&output.stdout))
    }

    // Pide texto con rofi -dmenu; el stdin se pasa vacío para que no lea la terminal.
    fn input_text(&self, prompt: &str) -> Option<String> {
        let cmd = rofi_command(prompt, self.theme.as_deref(), &[]);
        let mut child = Command::new(&cmd[0])
            .args(&cmd[1..])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .ok()?;
        drop(child.stdin.take());
        let output = child.wait_with_output().ok()?;
        if !output.status.success() {
            return None;
        }
        Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }

    // Notifica sólo los avisos (wait=true); el progreso no notifica.
    fn notify(&self, message: &str, wait: bool) {
        if !wait {
            return;
        }
        let clean = strip_ansi(message);
        let cmd = notify_command(&clean);
        let outcome = Command::new(&cmd[0]).args(&cmd[1..]).output().map(|_| ());
        if notify_requires_fallback(&outcome) {
            let _ = Command::new("rofi")
                .arg("-e")
                .arg(&clean)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    }
}

impl Menu for TerminalMenu {
    // Muestra un menú de flechas con dialoguer.
    fn select(
        &self,
        options: &[String],
        prompt: &str,
        _icons: Option<&[Option<String>]>,
        _cover: Option<&Path>,
    ) -> Option<usize> {
        if options.is_empty() {
            return None;
        }
        Select::with_theme(&ColorfulTheme::default())
            .with_prompt(prompt)
            .items(options)
            .default(0)
            .interact_opt()
            .ok()
            .flatten()
    }

    // Pide texto por la terminal.
    fn input_text(&self, prompt: &str) -> Option<String> {
        Input::<String>::with_theme(&ColorfulTheme::default())
            .with_prompt(prompt)
            .interact_text()
            .ok()
    }

    // Imprime un mensaje y, si wait=true, espera Enter.
    fn notify(&self, message: &str, wait: bool) {
        println!("{message}");
        if wait {
            let mut line = String::new();
            let _ = std::io::stdin().read_line(&mut line);
        }
    }
}
