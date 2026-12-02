use anyhow::Result;

use crate::cache;
use crate::http::fetch;
use crate::jkanime;
use crate::menu::Menu;
use crate::model::{Anime, Episode, C_BLUE, C_GREEN, C_RED, C_RESET, C_YELLOW, PAGE_SIZE};
use crate::player;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PageAction {
    Prev,
    Next,
    Back,
    Play(usize),
}

pub struct AniCli<M: Menu> {
    pub menu: M,
    pub use_icons: bool,
}

pub fn total_pages(total: usize) -> usize {
    total.div_ceil(PAGE_SIZE)
}

pub fn episode_page(total: usize, page: usize) -> (usize, usize) {
    let start = page.saturating_mul(PAGE_SIZE).min(total);
    (start, start.saturating_add(PAGE_SIZE).min(total))
}

pub fn episode_options(episodes: &[Episode], page: usize) -> Vec<String> {
    let pages = total_pages(episodes.len());
    let (start, end) = episode_page(episodes.len(), page);
    let mut options: Vec<String> = episodes[start..end]
        .iter()
        .map(|ep| format!("Episodio {}", ep.num))
        .collect();
    if page > 0 {
        options.push("<< Anterior".into());
    }
    if page + 1 < pages {
        options.push(">> Siguiente".into());
    }
    options.push(">> Volver".into());
    options
}

pub fn resolve_episode_choice(choice: &str, page: usize, total_pages: usize) -> PageAction {
    match choice {
        "<< Anterior" => PageAction::Prev,
        ">> Siguiente" => PageAction::Next,
        ">> Volver" => PageAction::Back,
        _ => choice
            .strip_prefix("Episodio ")
            .and_then(|n| n.parse::<usize>().ok())
            .filter(|_| page < total_pages)
            .and_then(|n| n.checked_sub(page.saturating_mul(PAGE_SIZE).saturating_add(1)))
            .map(PageAction::Play)
            .unwrap_or(PageAction::Back),
    }
}

impl<M: Menu> AniCli<M> {
    pub fn run(&self, initial_query: Option<String>) -> Result<()> {
        let mut pending = initial_query;
        loop {
            let query = match pending.take() {
                Some(q) if !q.is_empty() => q,
                _ => match self.menu.input_text("Buscar anime: ") {
                    Some(q) if !q.is_empty() => q,
                    _ => return Ok(()),
                },
            };

            self.menu
                .notify(&format!("{C_BLUE}Buscando: {query}{C_RESET}"), false);

            let results = match fetch(&jkanime::search_url(&query)) {
                Ok(html) => jkanime::parse_search(&html),
                Err(err) => {
                    self.menu
                        .notify(&format!("{C_RED}Error en busqueda: {err}{C_RESET}"), true);
                    continue;
                }
            };

            if results.is_empty() {
                self.menu.notify(
                    &format!("{C_YELLOW}No se encontraron resultados{C_RESET}"),
                    true,
                );
                continue;
            }

            let icons = self.use_icons.then(|| {
                let mut icons: Vec<Option<String>> = Vec::with_capacity(results.len() + 1);
                for chunk in results.chunks(8) {
                    std::thread::scope(|scope| {
                        let handles: Vec<_> = chunk
                            .iter()
                            .map(|anime| scope.spawn(|| cache::get_cached_image(&anime.img)))
                            .collect();
                        icons.extend(handles.into_iter().map(|handle| {
                            handle
                                .join()
                                .ok()
                                .flatten()
                                .map(|path| path.to_string_lossy().into_owned())
                        }));
                    });
                }
                icons.push(None);
                icons
            });

            let mut options: Vec<String> =
                results.iter().map(|anime| anime.title.clone()).collect();
            options.push("Salir".into());

            let Some(idx) = self
                .menu
                .select(&options, "Selecciona anime:", icons.as_deref(), None)
            else {
                continue;
            };
            if idx >= results.len() {
                continue;
            }

            let selected = &results[idx];
            self.menu.notify(
                &format!("{C_BLUE}Cargando episodios de {}{C_RESET}", selected.title),
                false,
            );

            let episodes = match fetch(&selected.url) {
                Ok(html) => {
                    jkanime::episode_urls(&selected.url, jkanime::parse_episode_count(&html))
                }
                Err(err) => {
                    self.menu.notify(
                        &format!("{C_RED}Error cargando episodios: {err}{C_RESET}"),
                        true,
                    );
                    continue;
                }
            };

            if let Err(err) = self.browse_episodes(selected, &episodes) {
                self.menu
                    .notify(&format!("{C_RED}Error: {err}{C_RESET}"), true);
            }
        }
    }

    pub fn browse_episodes(&self, anime: &Anime, episodes: &[Episode]) -> Result<()> {
        if episodes.is_empty() {
            self.menu.notify(
                &format!("{C_YELLOW}No se encontraron episodios{C_RESET}"),
                true,
            );
            return Ok(());
        }

        let cover = self
            .use_icons
            .then(|| cache::get_cached_image(&anime.img))
            .flatten();
        let pages = total_pages(episodes.len());
        let mut page = 0;

        loop {
            let options = episode_options(episodes, page);
            let prompt = format!("{} [{}/{}]", anime.title, page + 1, pages);
            let Some(idx) = self.menu.select(&options, &prompt, None, cover.as_deref()) else {
                break;
            };
            let Some(choice) = options.get(idx) else {
                break;
            };

            match resolve_episode_choice(choice, page, pages) {
                PageAction::Back => break,
                PageAction::Prev => page = page.saturating_sub(1),
                PageAction::Next => page = (page + 1).min(pages.saturating_sub(1)),
                PageAction::Play(i) => {
                    let (start, end) = episode_page(episodes.len(), page);
                    let page_eps = &episodes[start..end];
                    if let Some(episode) = page_eps.get(i) {
                        if let Err(err) = self.play_episode(anime, episode) {
                            self.menu
                                .notify(&format!("{C_RED}Error: {err}{C_RESET}"), true);
                        }
                    }
                }
            }
        }
        Ok(())
    }

    pub fn play_episode(&self, anime: &Anime, episode: &Episode) -> Result<()> {
        self.menu
            .notify(&format!("{C_BLUE}Cargando servidores...{C_RESET}"), false);

        let servers = match fetch(&episode.url) {
            Ok(html) => jkanime::sort_servers(jkanime::parse_servers(&html)),
            Err(err) => {
                self.menu
                    .notify(&format!("{C_RED}Error: {err}{C_RESET}"), true);
                return Ok(());
            }
        };

        if servers.is_empty() {
            self.menu.notify(
                &format!("{C_YELLOW}No se encontraron servidores reproducibles{C_RESET}"),
                true,
            );
            return Ok(());
        }

        loop {
            let mut options: Vec<String> =
                servers.iter().map(|server| server.name.clone()).collect();
            options.push(">> Volver".into());
            let prompt = format!("Servidor para {} - Ep {}:", anime.title, episode.num);

            let Some(idx) = self.menu.select(&options, &prompt, None, None) else {
                return Ok(());
            };
            if idx >= servers.len() {
                return Ok(());
            }

            let server = &servers[idx];
            self.menu.notify(
                &format!("{C_BLUE}Obteniendo URL de {}{C_RESET}", server.name),
                false,
            );

            match jkanime::video_url_for(server) {
                Ok(Some(url)) => {
                    self.menu
                        .notify(&format!("{C_GREEN}Reproduciendo...{C_RESET}"), false);
                    return player::play_video(
                        &url,
                        &format!("{} - Ep {}", anime.title, episode.num),
                    );
                }
                Ok(None) => self.menu.notify(
                    &format!(
                        "{C_RED}No se pudo obtener la URL de {}, prueba otro servidor{C_RESET}",
                        server.name
                    ),
                    true,
                ),
                Err(err) => self.menu.notify(
                    &format!(
                        "{C_RED}Error con {}: {err}, prueba otro servidor{C_RESET}",
                        server.name
                    ),
                    true,
                ),
            }
        }
    }
}
