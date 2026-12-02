use anyhow::Result;
use std::process::Command;

// Construye los argumentos literales de mpv (comando externo real: mpv --no-terminal --title=... URL).
pub fn mpv_command(url: &str, title: &str) -> Vec<String> {
    vec![
        "mpv".into(),
        "--no-terminal".into(),
        format!("--title={title}"),
        url.into(),
    ]
}

// Lanza mpv y espera a que termine antes de devolver el control al menú.
pub fn play_video(url: &str, title: &str) -> Result<()> {
    let args = mpv_command(url, title);
    Command::new(&args[0]).args(&args[1..]).status()?;
    Ok(())
}
