use anicli_es::app::{
    episode_options, episode_page, resolve_episode_choice, total_pages, AniCli, PageAction,
};
use anicli_es::jkanime::episode_urls;
use anicli_es::menu::Menu;
use anicli_es::model::Anime;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::Path;

#[derive(Default)]
struct ScriptedMenu {
    selects: RefCell<VecDeque<Option<usize>>>,
    inputs: RefCell<VecDeque<Option<String>>>,
    notices: RefCell<Vec<String>>,
}

impl ScriptedMenu {
    fn with_select(self, idx: Option<usize>) -> Self {
        self.selects.borrow_mut().push_back(idx);
        self
    }
}

impl Menu for ScriptedMenu {
    fn select(
        &self,
        _options: &[String],
        _prompt: &str,
        _icons: Option<&[Option<String>]>,
        _cover: Option<&Path>,
    ) -> Option<usize> {
        self.selects.borrow_mut().pop_front().unwrap_or(None)
    }

    fn input_text(&self, _prompt: &str) -> Option<String> {
        self.inputs.borrow_mut().pop_front().unwrap_or(None)
    }

    fn notify(&self, message: &str, _wait: bool) {
        self.notices.borrow_mut().push(message.to_string());
    }
}

fn anime() -> Anime {
    Anime {
        title: "Naruto".into(),
        url: "https://jkanime.net/naruto/".into(),
        img: "".into(),
    }
}

#[test]
fn pagination_computes_pages_and_ranges() {
    assert_eq!(total_pages(0), 0);
    assert_eq!(total_pages(15), 1);
    assert_eq!(total_pages(16), 2);
    assert_eq!(total_pages(24), 2);

    assert_eq!(episode_page(24, 0), (0, 15));
    assert_eq!(episode_page(24, 1), (15, 24));
    assert_eq!(episode_page(0, 0), (0, 0));
    assert_eq!(episode_page(30, 5), (30, 30));
}

#[test]
fn episode_options_builds_navigation_labels() {
    let two = episode_urls("https://jkanime.net/naruto/", 2);
    assert_eq!(
        episode_options(&two, 0),
        vec!["Episodio 1", "Episodio 2", ">> Volver"]
    );

    let twenty = episode_urls("https://jkanime.net/naruto/", 20);
    assert_eq!(
        episode_options(&twenty, 1),
        vec![
            "Episodio 16",
            "Episodio 17",
            "Episodio 18",
            "Episodio 19",
            "Episodio 20",
            "<< Anterior",
            ">> Volver"
        ]
    );
    let first_page = episode_options(&twenty, 0);
    assert_eq!(first_page.len(), 17);
    assert_eq!(first_page[15], ">> Siguiente");
    assert_eq!(first_page[16], ">> Volver");
    assert_eq!(episode_options(&[], 0), vec![">> Volver"]);
}

#[test]
fn resolve_episode_choice_maps_navigation() {
    assert_eq!(resolve_episode_choice(">> Volver", 0, 2), PageAction::Back);
    assert_eq!(
        resolve_episode_choice("<< Anterior", 1, 3),
        PageAction::Prev
    );
    assert_eq!(
        resolve_episode_choice(">> Siguiente", 0, 3),
        PageAction::Next
    );
    assert_eq!(
        resolve_episode_choice("Episodio 16", 1, 2),
        PageAction::Play(0)
    );
    assert_eq!(
        resolve_episode_choice("Episodio 3", 0, 2),
        PageAction::Play(2)
    );
    assert_eq!(resolve_episode_choice("raro", 0, 2), PageAction::Back);
}

#[test]
fn run_without_query_exits_without_network() {
    let app = AniCli {
        menu: ScriptedMenu::default(),
        use_icons: false,
    };
    assert!(app.run(None).is_ok());
}

#[test]
fn browse_episodes_volver_exits_without_playing() {
    let app = AniCli {
        menu: ScriptedMenu::default().with_select(Some(2)),
        use_icons: false,
    };
    let episodes = episode_urls("https://jkanime.net/naruto/", 2);
    assert!(app.browse_episodes(&anime(), &episodes).is_ok());
}

#[test]
fn browse_episodes_without_episodes_notifies() {
    let app = AniCli {
        menu: ScriptedMenu::default(),
        use_icons: false,
    };
    assert!(app.browse_episodes(&anime(), &[]).is_ok());
    assert!(app
        .menu
        .notices
        .borrow()
        .iter()
        .any(|n| n.contains("No se encontraron episodios")));
}
