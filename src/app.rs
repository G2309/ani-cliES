use anyhow::Result;
use std::path::Path;

use crate::cache;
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

// Número de páginas de episodios; 0 episodios son 0 páginas.
// total_pages(0) -> 0
// total_pages(15) -> 1
// total_pages(16) -> 2
// total_pages(24) -> 2
// Reutiliza PAGE_SIZE y la división (total + PAGE_SIZE - 1) / PAGE_SIZE.
pub fn total_pages(total: usize) -> usize {
    todo!()
}

// Devuelve el rango [start, end) de episodios de una página, ya recortado al total.
// episode_page(24, 0) -> (0, 15)
// episode_page(24, 1) -> (15, 24)
// episode_page(0, 0) -> (0, 0)
// episode_page(30, 5) -> (30, 30) (página fuera de rango)
// Reutiliza PAGE_SIZE y min(start + PAGE_SIZE, total).
pub fn episode_page(total: usize, page: usize) -> (usize, usize) {
    todo!()
}

// Construye las opciones del menú de episodios de una página.
// episode_options(&episode_urls("...", 2), 0) -> ["Episodio 1", "Episodio 2", ">> Volver"]
// episode_options(&episode_urls("...", 20), 1) -> ["Episodio 16", "Episodio 17", "Episodio 18", "Episodio 19", "Episodio 20", "<< Anterior", ">> Volver"]
// episode_options(&episode_urls("...", 20), 0) -> 15 "Episodio N", ">> Siguiente", ">> Volver"
// episode_options(&[], 0) -> [">> Volver"]
// Reutiliza episode_page, total_pages, PAGE_SIZE y los literales "<< Anterior", ">> Siguiente", ">> Volver".
pub fn episode_options(episodes: &[Episode], page: usize) -> Vec<String> {
    todo!()
}

// Interpreta la opción elegida; Play(i) es el índice DENTRO de la página.
// resolve_episode_choice(">> Volver", 0, 2) -> PageAction::Back
// resolve_episode_choice("<< Anterior", 1, 3) -> PageAction::Prev
// resolve_episode_choice(">> Siguiente", 0, 3) -> PageAction::Next
// resolve_episode_choice("Episodio 16", 1, 2) -> PageAction::Play(0)
// resolve_episode_choice("Episodio 3", 0, 2) -> PageAction::Play(2)
// resolve_episode_choice("raro", 0, 2) -> PageAction::Back
// Reutiliza PAGE_SIZE, PageAction y el prefijo "Episodio "; cualquier texto desconocido vuelve atrás.
pub fn resolve_episode_choice(choice: &str, page: usize, total_pages: usize) -> PageAction {
    todo!()
}

impl<M: Menu> AniCli<M> {
    // Bucle principal: pide búsqueda, lista animes y abre el navegador de episodios.
    // run(None) con input_text -> None -> Ok(()) sin llegar a la red
    // run(Some("naruto")) con select -> None -> Ok(()) tras una búsqueda
    // run(Some("x")) con búsqueda fallida -> menu.notify("Error en busqueda: ...", wait=true) y vuelve a pedir query
    // run(None) con select -> último índice ("Salir") -> Ok(())
    // Reutiliza jkanime::{search_url, fetch, parse_search}, cache::get_cached_image, browse_episodes y Menu::{input_text, select, notify}; los iconos se pasan como Vec<Option<String>> con un None extra para "Salir".
    pub fn run(&self, initial_query: Option<String>) -> Result<()> {
        todo!()
    }

    // Navega las páginas de episodios y reproduce el elegido.
    // browse_episodes(anime, &[]) -> notify("No se encontraron episodios", wait=true) -> Ok(())
    // browse_episodes(anime, &eps) con select -> ">> Volver" -> Ok(()) sin llamar a play_episode
    // con select -> ">> Siguiente" y luego ">> Volver" -> cambia de página y sale
    // Reutiliza total_pages, episode_page, episode_options, resolve_episode_choice, cache::get_cached_image y play_episode.
    pub fn browse_episodes(&self, anime: &Anime, episodes: &[Episode]) -> Result<()> {
        todo!()
    }

    // Obtiene los servidores del episodio, deja elegir y reproduce con mpv.
    // play_episode(...) con get_servers que devuelve [] -> notify("No se encontraron servidores reproducibles", wait=true)
    // con select -> ">> Volver" -> Ok(()) sin lanzar mpv
    // con select -> "Desu" y video_url_for -> Some -> player::play_video(url, "Anime - Ep 1")
    // con error de red -> notify("Error: ...", wait=true) -> Ok(())
    // Reutiliza jkanime::{fetch, parse_servers, sort_servers, video_url_for}, player::play_video y Menu::{notify, select}; el título de mpv es "{anime.title} - Ep {episode.num}".
    pub fn play_episode(&self, anime: &Anime, episode: &Episode) -> Result<()> {
        todo!()
    }
}
