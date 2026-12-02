use anicli_es::jkanime::{
    episode_urls, parse_embedded_servers, parse_episode_count, parse_iframe_sources,
    parse_remote_servers, parse_search, parse_servers, parse_video_url, search_url, sort_servers,
    video_url_for,
};
use anicli_es::model::{Anime, Episode, Server};

fn server(name: &str) -> Server {
    Server {
        name: name.into(),
        url: String::new(),
    }
}

#[test]
fn search_url_percent_encodes_query() {
    assert_eq!(search_url("naruto"), "https://jkanime.net/buscar/naruto/");
    assert_eq!(
        search_url("One Piece"),
        "https://jkanime.net/buscar/One%20Piece/"
    );
    assert_eq!(search_url("a&b"), "https://jkanime.net/buscar/a%26b/");
    assert_eq!(search_url(""), "https://jkanime.net/buscar//");
}

#[test]
fn parse_search_extracts_title_url_and_cover() {
    let html = r#"<div class="anime__item">
  <div class="anime__item__text"><h5><a href="https://jkanime.net/naruto/">Naruto</a></h5></div>
  <div data-setbg="https://jkanime.net/n.jpg"></div>
</div>
<div class="anime__item">
  <div class="anime__item__text"><h5><a href="https://jkanime.net/bleach/">Bleach</a></h5></div>
</div>"#;

    assert_eq!(
        parse_search(html),
        vec![
            Anime {
                title: "Naruto".into(),
                url: "https://jkanime.net/naruto/".into(),
                img: "https://jkanime.net/n.jpg".into(),
            },
            Anime {
                title: "Bleach".into(),
                url: "https://jkanime.net/bleach/".into(),
                img: "".into(),
            },
        ]
    );
    assert!(parse_search("").is_empty());
}

#[test]
fn parse_episode_count_prefers_last_episode_link() {
    assert_eq!(
        parse_episode_count(
            r#"<a href="https://jkanime.net/naruto/220/" id="uep">Ultimo episodio</a>"#
        ),
        220
    );
    assert_eq!(parse_episode_count("<span>Episodios:</span> 24"), 24);
    assert_eq!(parse_episode_count("<span>Episodios:</span>\n 12"), 12);
    assert_eq!(parse_episode_count("<html></html>"), 0);
}

#[test]
fn episode_urls_builds_numbered_urls() {
    assert_eq!(
        episode_urls("https://jkanime.net/naruto/", 2),
        vec![
            Episode {
                num: 1,
                url: "https://jkanime.net/naruto/1/".into(),
            },
            Episode {
                num: 2,
                url: "https://jkanime.net/naruto/2/".into(),
            },
        ]
    );
    assert_eq!(
        episode_urls("https://jkanime.net/naruto", 1),
        vec![Episode {
            num: 1,
            url: "https://jkanime.net/naruto/1/".into(),
        }]
    );
    assert!(episode_urls("https://jkanime.net/naruto/", 0).is_empty());
}

#[test]
fn parse_iframe_sources_maps_ids() {
    let html = r#"video[0] = '<iframe src="https://jkanime.net/jkplayer/abc" width="100%"';
video[1] = '<iframe src="https://jkanime.net/jkplayer/def"';"#;
    let map = parse_iframe_sources(html);
    assert_eq!(
        map.get("0").map(String::as_str),
        Some("https://jkanime.net/jkplayer/abc")
    );
    assert_eq!(
        map.get("1").map(String::as_str),
        Some("https://jkanime.net/jkplayer/def")
    );
    assert!(parse_iframe_sources("sin reproductores").is_empty());
}

#[test]
fn parse_embedded_servers_numbers_duplicates() {
    let html = r#"video[0] = '<iframe src="https://jkanime.net/jkplayer/abc"></iframe>';
<a class="servers btn-show" data-id="0">Desu</a>
<a class="servers btn-show" data-id="0">Desu</a>
<a class="servers btn-show" data-id="9">Magi</a>"#;

    assert_eq!(
        parse_embedded_servers(html),
        vec![
            Server {
                name: "Desu".into(),
                url: "https://jkanime.net/jkplayer/abc".into(),
            },
            Server {
                name: "Desu 2".into(),
                url: "https://jkanime.net/jkplayer/abc".into(),
            },
        ]
    );
    assert!(parse_embedded_servers("").is_empty());
}

#[test]
fn parse_remote_servers_decodes_base64_and_skips_bad_entries() {
    let html = r#"var servers = [{"server":"Mp4upload","remote":"aHR0cHM6Ly9leGFtcGxlLmNvbS92Lm1wNA=="},{"server":"Malo","remote":"!!!"},{"server":"Okru","remote":"aHR0cHM6Ly9vay5ydS92aWRlby8x"}];"#;
    assert_eq!(
        parse_remote_servers(html),
        vec![
            Server {
                name: "Mp4upload".into(),
                url: "https://example.com/v.mp4".into(),
            },
            Server {
                name: "Okru".into(),
                url: "https://ok.ru/video/1".into(),
            },
        ]
    );
    assert!(parse_remote_servers("sin var servers").is_empty());
}

#[test]
fn parse_servers_combines_both_sources() {
    let html = r#"video[0] = '<iframe src="https://jkanime.net/jkplayer/abc"></iframe>';
<a class="servers btn-show" data-id="0">Desu</a>
var servers = [{"server":"Mp4upload","remote":"aHR0cHM6Ly9leGFtcGxlLmNvbS92Lm1wNA=="}];"#;
    assert_eq!(parse_servers(html).len(), 2);
    assert_eq!(parse_servers(html)[0].name, "Desu");
    assert_eq!(parse_servers(html)[1].name, "Mp4upload");
}

#[test]
fn parse_video_url_finds_direct_stream() {
    assert_eq!(
        parse_video_url(r#"url: 'https://cdn.example.com/master.m3u8',"#),
        Some("https://cdn.example.com/master.m3u8".into())
    );
    assert_eq!(
        parse_video_url(r#"<source src='https://cdn.example.com/v.mp4'>"#),
        Some("https://cdn.example.com/v.mp4".into())
    );
    assert_eq!(parse_video_url("<html></html>"), None);
}

#[test]
fn video_url_for_passes_external_embeds_through() {
    let server = Server {
        name: "Okru".into(),
        url: "https://ok.ru/video/1".into(),
    };
    assert_eq!(
        video_url_for(&server).unwrap(),
        Some("https://ok.ru/video/1".into())
    );
}

#[test]
fn sort_servers_prioritizes_and_excludes_downloads() {
    let sorted = sort_servers(vec![
        server("Mega"),
        server("Mp4upload"),
        server("Desu"),
        server("Okru"),
    ]);
    assert_eq!(
        sorted.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(),
        vec!["Desu", "Mp4upload", "Okru"]
    );
    assert_eq!(
        sort_servers(vec![server("Magi"), server("Desu")])
            .iter()
            .map(|s| s.name.as_str())
            .collect::<Vec<_>>(),
        vec!["Desu", "Magi"]
    );
    assert!(sort_servers(vec![server("Mediafire"), server("1Fichier")]).is_empty());
    assert!(sort_servers(vec![]).is_empty());
}
