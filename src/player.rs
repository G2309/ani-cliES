use anyhow::Result;
use std::process::Command;

// Construye los argumentos literales de mpv (comando externo real: mpv --no-terminal --title=... URL).
// mpv_command("https://cdn/x.m3u8", "Naruto - Ep 1") -> ["mpv", "--no-terminal", "--title=Naruto - Ep 1", "https://cdn/x.m3u8"]
// mpv_command("https://cdn/x.mp4", "") -> ["mpv", "--no-terminal", "--title=", "https://cdn/x.mp4"]
// mpv_command("", "T") -> ["mpv", "--no-terminal", "--title=T", ""]
// Reutiliza el formato "--title={title}" y conserva la URL sin escapar.
pub fn mpv_command(url: &str, title: &str) -> Vec<String> {
    todo!()
}

// Lanza mpv y espera a que termine antes de devolver el control al menú.
// play_video("https://cdn/x.m3u8", "Naruto - Ep 1") -> Ok(()) tras cerrar mpv
// sin mpv en el PATH -> Err
// mpv que termina con código != 0 -> Ok(()) (no se propaga el exit code)
// Reutiliza mpv_command, Command::new("mpv").args(...).status() y anyhow::bail! si falla el spawn.
pub fn play_video(url: &str, title: &str) -> Result<()> {
    todo!()
}
