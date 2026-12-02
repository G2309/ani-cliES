use anyhow::Result;
use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use percent_encoding::{utf8_percent_encode, AsciiSet, CONTROLS};
use regex::Regex;
use scraper::{Html, Selector};
use std::collections::HashMap;

use crate::http::fetch;
use crate::model::{
    Anime, Episode, RemoteServer, Server, BASE_URL, EXCLUDED_SERVERS, SERVER_PRIORITY,
};

const QUERY_ENCODE_SET: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'&')
    .add(b'?')
    .add(b'=')
    .add(b'+')
    .add(b'%');

// Construye la URL de búsqueda con el query percent-encoded (los espacios van como %20).
pub fn search_url(query: &str) -> String {
    format!(
        "{BASE_URL}/buscar/{}/",
        utf8_percent_encode(query, QUERY_ENCODE_SET)
    )
}

// Extrae los animes de la página de búsqueda, en el orden del documento.
pub fn parse_search(html: &str) -> Vec<Anime> {
    let document = Html::parse_document(html);
    let items = Selector::parse(".anime__item").unwrap();
    let titles = Selector::parse(".anime__item__text h5 a").unwrap();
    let covers = Selector::parse("[data-setbg]").unwrap();

    document
        .select(&items)
        .filter_map(|item| {
            let link = item.select(&titles).next()?;
            let title = link.text().collect::<String>().trim().to_string();
            let url = link.value().attr("href")?.to_string();
            let img = item
                .select(&covers)
                .next()
                .and_then(|cover| cover.value().attr("data-setbg"))
                .unwrap_or("")
                .to_string();
            Some(Anime { title, url, img })
        })
        .collect()
}

// Saca el número total de episodios: enlace "Ultimo episodio" (#uep) o "Episodios: N".
pub fn parse_episode_count(html: &str) -> usize {
    let last = Regex::new(r#"href="[^"]*/(\d+)/"\s+id="uep""#).unwrap();
    let total = Regex::new(r"<span>Episodios:</span>\s*(\d+)").unwrap();
    last.captures(html)
        .or_else(|| total.captures(html))
        .and_then(|caps| caps.get(1)?.as_str().parse().ok())
        .unwrap_or(0)
}

// Genera los episodios 1..=N con la URL ya formada, quitando la barra final del anime.
pub fn episode_urls(anime_url: &str, total: usize) -> Vec<Episode> {
    let base = anime_url.trim_end_matches('/');
    (1..=total)
        .map(|num| Episode {
            num,
            url: format!("{base}/{num}/"),
        })
        .collect()
}

// Extrae el mapa data-id -> src de los reproductores propios de jkanime.
pub fn parse_iframe_sources(html: &str) -> HashMap<String, String> {
    let re = Regex::new(r#"video\[(\d+)\] = '<iframe[^>]*?src="([^"]+)""#).unwrap();
    re.captures_iter(html)
        .filter_map(|caps| {
            Some((
                caps.get(1)?.as_str().to_string(),
                caps.get(2)?.as_str().to_string(),
            ))
        })
        .collect()
}

// Convierte los enlaces a.servers.btn-show en servidores, numerando los nombres repetidos.
pub fn parse_embedded_servers(html: &str) -> Vec<Server> {
    let sources = parse_iframe_sources(html);
    let document = Html::parse_document(html);
    let links = Selector::parse("a.servers.btn-show").unwrap();
    let mut servers = Vec::new();

    for link in document.select(&links) {
        let Some(id) = link.value().attr("data-id") else {
            continue;
        };
        let Some(url) = sources.get(id) else { continue };
        let name = link.text().collect::<String>().trim().to_string();
        let duplicates = servers
            .iter()
            .filter(|server: &&Server| server.name.split(' ').next() == Some(name.as_str()))
            .count();
        servers.push(Server {
            name: if duplicates == 0 {
                name
            } else {
                format!("{name} {}", duplicates + 1)
            },
            url: url.clone(),
        });
    }
    servers
}

// Decodifica "var servers = [...]" con el campo remote en base64.
pub fn parse_remote_servers(html: &str) -> Vec<Server> {
    let re = Regex::new(r"var servers = (\[.*?\]);").unwrap();
    let Some(caps) = re.captures(html) else {
        return Vec::new();
    };
    let Some(json) = caps.get(1) else {
        return Vec::new();
    };
    let Ok(entries) = serde_json::from_str::<Vec<RemoteServer>>(json.as_str()) else {
        return Vec::new();
    };

    entries
        .iter()
        .filter_map(|entry| {
            let bytes = STANDARD.decode(entry.remote.trim()).ok()?;
            let url = String::from_utf8(bytes).ok()?.trim().to_string();
            Some(Server {
                name: entry.server.clone(),
                url,
            })
        })
        .collect()
}

pub fn parse_servers(html: &str) -> Vec<Server> {
    let mut servers = parse_embedded_servers(html);
    servers.extend(parse_remote_servers(html));
    servers
}

// Extrae la URL directa (m3u8/mp4) del HTML del reproductor jkplayer.
pub fn parse_video_url(html: &str) -> Option<String> {
    let re = Regex::new(r"(?:url:|source src=)\s*'(https?://[^']+)'").unwrap();
    re.captures(html)?
        .get(1)
        .map(|matched| matched.as_str().to_string())
}

// Devuelve la URL reproducible: los embeds externos van directo a mpv/yt-dlp, los jkplayer se resuelven con un GET.
pub fn video_url_for(server: &Server) -> Result<Option<String>> {
    if !server.url.contains("/jkplayer/") {
        return Ok(Some(server.url.clone()));
    }
    Ok(parse_video_url(&fetch(&server.url)?))
}

// Ordena por preferencia, excluye los servidores de descarga y conserva el orden relativo de los desconocidos.
pub fn sort_servers(mut servers: Vec<Server>) -> Vec<Server> {
    servers.retain(|server| !EXCLUDED_SERVERS.contains(&server.name.as_str()));
    servers.sort_by_key(|server| {
        SERVER_PRIORITY
            .iter()
            .position(|name| *name == server.name.as_str())
            .unwrap_or(SERVER_PRIORITY.len())
    });
    servers
}
