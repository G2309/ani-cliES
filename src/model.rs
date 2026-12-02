use serde::Deserialize;

pub const BASE_URL: &str = "https://jkanime.net";
pub const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36";
pub const PAGE_SIZE: usize = 15;
pub const SERVER_PRIORITY: [&str; 3] = ["Desu", "Magi", "Mp4upload"];
pub const EXCLUDED_SERVERS: [&str; 3] = ["Mega", "Mediafire", "1Fichier"];

pub const C_RED: &str = "\x1b[91m";
pub const C_GREEN: &str = "\x1b[92m";
pub const C_YELLOW: &str = "\x1b[93m";
pub const C_BLUE: &str = "\x1b[94m";
pub const C_RESET: &str = "\x1b[0m";

pub const COVER_THEME: &str = r#"
window { width: 900px; }
mainbox { children: [ inputbar, content ]; }
content { orientation: horizontal; children: [ cover, listview ]; spacing: 12px; }
cover { expand: false; width: 370px; background-image: url("%s", height); }
listview { lines: 10; }
"#;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Anime {
    pub title: String,
    pub url: String,
    pub img: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Episode {
    pub num: usize,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Server {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Deserialize)]
pub struct RemoteServer {
    pub server: String,
    pub remote: String,
}
