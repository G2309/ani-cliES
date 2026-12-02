use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use std::path::{Path, PathBuf};

use crate::http::client;

pub fn cache_dir() -> PathBuf {
    std::env::temp_dir().join("anicli-es")
}

// Nombre de archivo determinista para una portada: URL en base64 url-safe + extensión real.
// cache_filename("https://x.co/a.jpg") -> "aHR0cHM6Ly94LmNvL2EuanBn.jpg"
// cache_filename("https://x.co/a.png?v=2") -> "aHR0cHM6Ly94LmNvL2EucG5nP3Y9Mg.png"
// cache_filename("https://x.co/portada") -> "aHR0cHM6Ly94LmNvL3BvcnRhZGE.jpg" (sin extensión, usa .jpg)
// cache_filename("") -> "" (get_cached_image devuelve None antes de llamarla)
// Reutiliza URL_SAFE_NO_PAD.encode(url), la parte del path anterior a '?' y Path::extension().
pub fn cache_filename(url: &str) -> String {
    todo!()
}

// Descarga una imagen a disco; devuelve false ante cualquier fallo, nunca propaga el error.
// download_image("https://x.co/a.jpg", Path::new("/tmp/a.jpg")) -> true y escribe los bytes
// URL con 404, timeout o TLS inválido -> false
// ruta cuyo directorio padre no existe -> false (no lo crea; lo crea get_cached_image)
// Reutiliza client(), Response::error_for_status(), Response::bytes() y std::fs::write.
pub fn download_image(url: &str, path: &Path) -> bool {
    todo!()
}

// Devuelve la ruta de la portada en caché, descargándola sólo si no existe.
// get_cached_image("") -> None
// con /tmp/anicli-es/<nombre> ya existente -> Some(ruta), sin petición de red
// sin fichero y descarga correcta -> Some(ruta)
// sin fichero y descarga fallida -> None
// Reutiliza cache_dir(), cache_filename(), download_image(), std::fs::create_dir_all y Path::exists().
pub fn get_cached_image(url: &str) -> Option<PathBuf> {
    todo!()
}
