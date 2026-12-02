use anyhow::Result;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use std::path::{Path, PathBuf};

use crate::http::client;

pub fn cache_dir() -> PathBuf {
    std::env::temp_dir().join("anicli-es")
}

// Nombre de archivo determinista para una portada: URL en base64 url-safe + extensión real.
pub fn cache_filename(url: &str) -> String {
    if url.is_empty() {
        return String::new();
    }
    let encoded = URL_SAFE_NO_PAD.encode(url);
    let ext = Path::new(url.split('?').next().unwrap_or(url))
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("jpg");
    format!("{encoded}.{ext}")
}

// Descarga una imagen a disco; devuelve false ante cualquier fallo, nunca propaga el error.
pub fn download_image(url: &str, path: &Path) -> bool {
    (|| -> Result<()> {
        let bytes = client().get(url).send()?.error_for_status()?.bytes()?;
        std::fs::write(path, bytes)?;
        Ok(())
    })()
    .is_ok()
}

// Devuelve la ruta de la portada en caché, descargándola sólo si no existe.
pub fn get_cached_image(url: &str) -> Option<PathBuf> {
    if url.is_empty() {
        return None;
    }
    let dir = cache_dir();
    let path = dir.join(cache_filename(url));
    if path.exists() {
        return Some(path);
    }
    std::fs::create_dir_all(&dir).ok()?;
    download_image(url, &path).then_some(path)
}
