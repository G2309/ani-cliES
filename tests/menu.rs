use anicli_es::cache::cache_filename;
use anicli_es::cli::{use_rofi, Cli};
use anicli_es::menu::{
    build_rofi_input, cover_theme, notify_command, notify_requires_fallback, parse_rofi_index,
    rofi_command, strip_ansi,
};
use anicli_es::player::mpv_command;
use std::path::Path;

fn cli(rofi: bool, term: bool) -> Cli {
    Cli {
        query: None,
        rofi,
        term,
        theme: None,
    }
}

#[test]
fn use_rofi_resolves_flags_and_environment() {
    assert!(use_rofi(&cli(true, false), false, false));
    assert!(!use_rofi(&cli(false, true), true, false));
    assert!(use_rofi(&cli(true, true), false, true));
    assert!(use_rofi(&cli(false, false), true, false));
    assert!(!use_rofi(&cli(false, false), true, true));
    assert!(!use_rofi(&cli(false, false), false, false));
}

#[test]
fn strip_ansi_removes_color_codes() {
    assert_eq!(
        strip_ansi("\x1b[94mBuscando: naruto\x1b[0m"),
        "Buscando: naruto"
    );
    assert_eq!(strip_ansi("Sin colores"), "Sin colores");
    assert_eq!(strip_ansi(""), "");
}

#[test]
fn parse_rofi_index_handles_real_output() {
    assert_eq!(parse_rofi_index("3\n"), Some(3));
    assert_eq!(parse_rofi_index("0\n"), Some(0));
    assert_eq!(parse_rofi_index("\n"), None);
    assert_eq!(parse_rofi_index("abc"), None);
}

#[test]
fn notify_fallback_only_when_notify_send_is_missing() {
    assert!(!notify_requires_fallback(&Ok(())));
    assert!(notify_requires_fallback(&Err(std::io::Error::other(
        "notify-send not found"
    ))));
}

#[test]
fn build_rofi_input_uses_real_icon_format() {
    let options = vec!["Naruto".to_string(), "Salir".to_string()];
    let icons = vec![Some("/tmp/a.jpg".to_string()), None];
    assert_eq!(
        build_rofi_input(&options, Some(&icons)),
        "Naruto\0icon\x1f/tmp/a.jpg\nSalir\n"
    );
    assert_eq!(
        build_rofi_input(&options, Some(&[Some("a".into())])),
        "Naruto\nSalir\n"
    );
    assert_eq!(build_rofi_input(&options, None), "Naruto\nSalir\n");
    assert_eq!(build_rofi_input(&[], None), "");
}

#[test]
fn rofi_command_keeps_v1_argument_order() {
    assert_eq!(
        rofi_command("Selecciona:", None, &["-format".into(), "i".into()]),
        vec!["rofi", "-dmenu", "-i", "-p", "Selecciona:", "-format", "i"]
    );
    assert_eq!(
        rofi_command("Buscar anime:", Some("/tema.rasi"), &[]),
        vec![
            "rofi",
            "-dmenu",
            "-i",
            "-p",
            "Buscar anime:",
            "-theme",
            "/tema.rasi"
        ]
    );
    assert_eq!(
        rofi_command("", None, &[]),
        vec!["rofi", "-dmenu", "-i", "-p", ""]
    );
}

#[test]
fn cover_theme_substitutes_path() {
    assert!(cover_theme(Path::new("/tmp/a.jpg"))
        .contains(r#"background-image: url("/tmp/a.jpg", height);"#));
    assert!(cover_theme(Path::new("")).contains(r#"url("", height)"#));
}

#[test]
fn notify_command_strips_colors() {
    assert_eq!(
        notify_command("\x1b[91mError\x1b[0m"),
        vec!["notify-send", "-a", "anicli-es", "anicli-es", "Error"]
    );
    assert_eq!(
        notify_command("Error en busqueda"),
        vec![
            "notify-send",
            "-a",
            "anicli-es",
            "anicli-es",
            "Error en busqueda"
        ]
    );
}

#[test]
fn mpv_command_builds_literal_arguments() {
    assert_eq!(
        mpv_command("https://cdn/x.m3u8", "Naruto - Ep 1"),
        vec![
            "mpv",
            "--no-terminal",
            "--title=Naruto - Ep 1",
            "https://cdn/x.m3u8"
        ]
    );
    assert_eq!(
        mpv_command("https://cdn/x.mp4", ""),
        vec!["mpv", "--no-terminal", "--title=", "https://cdn/x.mp4"]
    );
    assert_eq!(
        mpv_command("", "T"),
        vec!["mpv", "--no-terminal", "--title=T", ""]
    );
}

#[test]
fn cache_filename_is_deterministic_and_keeps_extension() {
    assert_eq!(
        cache_filename("https://x.co/a.jpg"),
        "aHR0cHM6Ly94LmNvL2EuanBn.jpg"
    );
    assert_eq!(
        cache_filename("https://x.co/a.png?v=2"),
        "aHR0cHM6Ly94LmNvL2EucG5nP3Y9Mg.png"
    );
    assert_eq!(
        cache_filename("https://x.co/portada"),
        "aHR0cHM6Ly94LmNvL3BvcnRhZGE.jpg"
    );
    assert_eq!(cache_filename(""), "");
}
