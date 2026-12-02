use anicli_es::menu::{Menu, RofiMenu};
use std::fs;
use std::os::unix::fs::PermissionsExt;

#[test]
fn input_text_gives_rofi_a_pipe_instead_of_dev_null() {
    let dir = std::env::temp_dir().join(format!("anicli-es-rofi-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let script = dir.join("rofi");
    fs::write(
        &script,
        "#!/bin/sh\nif [ -p /dev/stdin ]; then printf 'naruto\\n'; exit 0; fi\nexit 1\n",
    )
    .unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();

    let original = std::env::var_os("PATH").unwrap_or_default();
    let mut paths = vec![dir.clone()];
    paths.extend(std::env::split_paths(&original));
    std::env::set_var("PATH", std::env::join_paths(paths).unwrap());

    let menu = RofiMenu { theme: None };
    assert_eq!(menu.input_text("Buscar anime: ").as_deref(), Some("naruto"));

    fs::remove_dir_all(&dir).ok();
}
