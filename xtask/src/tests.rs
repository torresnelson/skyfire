use super::*;

fn template(name: &str) -> String {
    fs::read_to_string(root().join("web").join(name)).unwrap()
}

#[test]
fn the_game_is_a_workspace_crate() {
    let manifest = fs::read_to_string(
        root()
            .join("games")
            .join(GAME.crate_name)
            .join("Cargo.toml"),
    )
    .unwrap();
    assert!(manifest.contains(&format!("name = \"{}\"", GAME.crate_name)));
}

#[test]
fn the_size_profile_exists() {
    let manifest = fs::read_to_string(root().join("Cargo.toml")).unwrap();
    assert!(manifest.contains(&format!("[profile.{PROFILE}]")));
}

#[test]
fn game_page_fills_title_module_name_and_wasm_size() {
    let template = template("game.html");
    assert!(template.contains("Number('{{WASM_BYTES}}')"));
    let html = game_page(&template, &GAME, 1_588_411);
    assert!(html.contains("<title>Skyfire</title>"));
    assert!(html.contains("Number('1588411')"));
    assert!(!html.contains("{{"));
}

#[test]
fn game_page_loads_everything_by_relative_paths() {
    // Pages serves the site under `/skyfire/`: no path may start at `/`.
    let html = game_page(&template("game.html"), &GAME, 1);
    assert!(html.contains(&format!("import init from './{OUTPUT_NAME}.js';")));
    assert!(html.contains(&format!("'./{OUTPUT_NAME}_bg.wasm'")));
    for attribute in ["src=\"/", "href=\"/", "from '/", "('/"] {
        assert!(!html.contains(attribute), "{attribute}");
    }
}

#[test]
fn game_page_has_the_canvas_loading_screen_and_phone_settings() {
    let html = template("game.html");
    assert!(html.contains("<canvas id=\"bevy\"")); // sandbox_ui::CANVAS_SELECTOR
    assert!(html.contains("window.hide_loading = ")); // called by sandbox_ui::web::hide_loading
    assert_eq!(html.matches("<meta name=\"viewport\"").count(), 1);
    assert!(html.contains("width=device-width"));
    assert!(html.contains("touch-action: none"));
    // `?debug` shows the log on screen, for phones without developer tools.
    assert!(html.contains(".has('debug')"));
    // The wasm reaches `init` as a stream, so the browser compiles while it
    // downloads; wasm-bindgen streams only `application/wasm` responses.
    assert!(html.contains("new Response(counted"));
    // sandbox_ui::audio plays into the context made on the first gesture.
    assert!(html.contains("window.gameAudio = new Context()"));
    assert!(html.contains("'Content-Type': 'application/wasm'"));
    // sandbox_ui::web's fullscreen bridge and the page state the games rely
    // on: audio suspended while hidden, a wake lock asked for again.
    assert!(html.contains("window.gameFullscreen = {"));
    for method in ["available:", "active:", "toggle()"] {
        assert!(html.contains(method), "{method}");
    }
    assert!(html.contains("audio.suspend()"));
    assert!(html.contains("navigator.wakeLock.request('screen')"));
    assert!(html.contains("height: 100dvh"));
}

#[test]
fn commands_build_bind_and_optimise() {
    let build = build_command(&GAME);
    assert_eq!(&build[..4], ["cargo", "build", "--profile", PROFILE]);
    assert_eq!(&build[6..], ["-p", "skyfire"]);
    let bindgen = bindgen_command(Path::new("/w/target"), &GAME, Path::new("/site"));
    assert_eq!(bindgen[0], "wasm-bindgen");
    assert_eq!(
        bindgen.last().unwrap(),
        "/w/target/wasm32-unknown-unknown/web-release/skyfire.wasm"
    );
    let optimise = optimise_command(Path::new("/site/game_bg.wasm"));
    assert_eq!(&optimise[..2], ["wasm-opt", "-Oz"]);
    assert!(optimise.contains(&"--enable-reference-types".to_owned()));
}

#[test]
fn locked_version_reads_the_lockfile() {
    let lock = "[[package]]\nname = \"wasm-bindgen\"\nversion = \"0.2.130\"\n\
                [[package]]\nname = \"wasm-bindgen-shared\"\nversion = \"0.2.130\"\n";
    assert_eq!(
        locked_version(lock, "wasm-bindgen").as_deref(),
        Some("0.2.130")
    );
    assert_eq!(locked_version(lock, "serde"), None);
    // The real lockfile has it (Pages installs the CLI from the same line).
    let real = fs::read_to_string(root().join("Cargo.lock")).unwrap();
    assert!(locked_version(&real, "wasm-bindgen").is_some());
}

#[test]
fn check_bindgen_names_the_install_command() {
    assert_eq!(
        check_bindgen(Some("wasm-bindgen 0.2.130\n"), "0.2.130"),
        Ok(())
    );
    let old = check_bindgen(Some("wasm-bindgen 0.2.100\n"), "0.2.130").unwrap_err();
    assert!(old.contains("0.2.100") && old.contains("--version 0.2.130 --locked"));
    let missing = check_bindgen(None, "0.2.130").unwrap_err();
    assert!(missing.contains("not installed"));
}

#[test]
fn target_dir_follows_cargo_target_dir() {
    let root = Path::new("/w");
    assert_eq!(target_dir(root, None), Path::new("/w/target"));
    assert_eq!(
        target_dir(root, Some("/cache/target".into())),
        Path::new("/cache/target")
    );
    // Relative to the workspace root, where cargo runs.
    assert_eq!(target_dir(root, Some("out".into())), Path::new("/w/out"));
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|&arg| arg.to_owned()).collect()
}

#[test]
fn parse_args_defaults_to_the_root_site() {
    let site = parse_args(&[], Path::new("/w"), Path::new("/w/xtask")).unwrap();
    assert_eq!(site, Path::new("/w/site"));
}

#[test]
fn parse_args_resolves_the_site_from_the_caller() {
    let site = parse_args(
        &args(&["--site", "out"]),
        Path::new("/w"),
        Path::new("/home/me"),
    )
    .unwrap();
    assert_eq!(site, Path::new("/home/me/out"));
    let site = parse_args(&args(&["--site", "/abs"]), Path::new("/w"), Path::new("/x")).unwrap();
    assert_eq!(site, Path::new("/abs"));
}

#[test]
fn parse_args_rejects_unknown_arguments_and_a_missing_folder() {
    let root = Path::new("/w");
    let unknown = parse_args(&args(&["pinball"]), root, root).unwrap_err();
    assert!(unknown.contains("unknown argument pinball"), "{unknown}");
    assert!(parse_args(&args(&["--site"]), root, root).is_err());
}

/// Emoji and pictographic symbols (arrows, shapes, dingbats, emoji ranges,
/// variation selectors, zero-width joiner); same rule as the pygame repo.
fn is_emoji(char: char) -> bool {
    const RANGES: [(u32, u32); 8] = [
        (0x2190, 0x21FF),
        (0x2300, 0x23FF),
        (0x25A0, 0x25FF),
        (0x2600, 0x27BF),
        (0x2B00, 0x2BFF),
        (0x1F000, 0x1FAFF),
        (0xFE0E, 0xFE0F),
        (0x200D, 0x200D),
    ];
    RANGES
        .iter()
        .any(|&(low, high)| (low..=high).contains(&(char as u32)))
}

fn text_files(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            text_files(&path, found);
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| ["rs", "toml", "md", "html", "yml", "nix"].contains(&e))
        {
            found.push(path);
        }
    }
}

#[test]
fn the_repository_has_no_emoji() {
    let root = root();
    let mut files = vec![
        root.join("Cargo.toml"),
        root.join("README.md"),
        root.join("shell.nix"),
    ];
    for folder in ["crates", "games", "xtask", "web", "plans", ".github"] {
        text_files(&root.join(folder), &mut files);
    }
    let found: Vec<String> = files
        .iter()
        .filter_map(|path| {
            let text = fs::read_to_string(path).ok()?;
            text.lines()
                .position(|line| line.chars().any(is_emoji))
                .map(|line| format!("{}:{}", path.display(), line + 1))
        })
        .collect();
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn the_emoji_rule_catches_emoji_but_not_plain_text() {
    for code in [0x23CF, 0x25B6, 0x1F600, 0xFE0F] {
        assert!(is_emoji(char::from_u32(code).unwrap()), "{code:x}");
    }
    assert!(
        !"plain ascii -> <- [ ] and accents: \u{e9}"
            .chars()
            .any(is_emoji)
    );
}
