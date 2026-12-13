//! Build tasks, run with `cargo xtask <task>`.
//!
//! `cargo xtask build-web [--site DIR]` builds the browser version of
//! Skyfire (size-optimised `web-release` profile for
//! `wasm32-unknown-unknown`, then `wasm-bindgen` and `wasm-opt` when it is
//! installed) and stages a static site with the game at its root, as
//! GitHub Pages serves it under `/skyfire/`:
//!
//! ```text
//! site/index.html          the game page (from web/game.html)
//! site/game.js             wasm-bindgen's loader
//! site/game_bg.wasm        the game
//! ```
//!
//! Every path the page loads is relative, so the site works from any
//! folder.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const TARGET: &str = "wasm32-unknown-unknown";
const PROFILE: &str = "web-release";
/// Name of the wasm-bindgen output in the site (`game.js`, `game_bg.wasm`).
const OUTPUT_NAME: &str = "game";
/// The WebAssembly features Rust enables by default for `wasm32-unknown-unknown`.
const WASM_FEATURES: [&str; 6] = [
    "bulk-memory",
    "nontrapping-float-to-int",
    "sign-ext",
    "mutable-globals",
    "reference-types",
    "multivalue",
];

/// The game the site is built from.
#[derive(Debug, PartialEq, Eq)]
struct Game {
    /// Workspace crate under `games/`.
    crate_name: &'static str,
    /// The page title and the loading screen's heading.
    title: &'static str,
}

/// Skyfire, the one game of this repository.
const GAME: Game = Game {
    crate_name: "skyfire",
    title: "Skyfire",
};

/// The workspace root (this crate lives in `xtask/`).
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask is in the workspace")
        .to_path_buf()
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The game's page: its title, the wasm-bindgen output name and the built
/// wasm's size in bytes. The loading bar counts the download against that
/// size, because the server's `content-length` is the compressed size.
fn game_page(template: &str, game: &Game, wasm_bytes: u64) -> String {
    template
        .replace("{{TITLE}}", &escape(game.title))
        .replace("{{NAME}}", OUTPUT_NAME)
        .replace("{{WASM_BYTES}}", &wasm_bytes.to_string())
}

/// The cargo build of the game's wasm.
fn build_command(game: &Game) -> Vec<String> {
    let mut command: Vec<String> = ["cargo", "build", "--profile", PROFILE, "--target", TARGET]
        .map(String::from)
        .to_vec();
    command.extend(["-p".to_owned(), game.crate_name.to_owned()]);
    command
}

/// Where cargo puts its output: `CARGO_TARGET_DIR` when set (relative to the
/// workspace root, where the build runs), else `target/` in the root.
fn target_dir(root: &Path, cargo_target_dir: Option<OsString>) -> PathBuf {
    cargo_target_dir.map_or_else(|| root.join("target"), |dir| root.join(dir))
}

fn wasm_path(target: &Path, game: &Game) -> PathBuf {
    target
        .join(TARGET)
        .join(PROFILE)
        .join(format!("{}.wasm", game.crate_name))
}

fn bindgen_command(target: &Path, game: &Game, out_dir: &Path) -> Vec<String> {
    let mut command: Vec<String> = [
        "wasm-bindgen",
        "--target",
        "web",
        "--no-typescript",
        "--out-dir",
    ]
    .map(String::from)
    .to_vec();
    command.push(out_dir.display().to_string());
    command.extend(["--out-name".to_owned(), OUTPUT_NAME.to_owned()]);
    command.push(wasm_path(target, game).display().to_string());
    command
}

fn optimise_command(wasm: &Path) -> Vec<String> {
    let mut command = vec!["wasm-opt".to_owned(), "-Oz".to_owned()];
    command.extend(
        WASM_FEATURES
            .iter()
            .map(|feature| format!("--enable-{feature}")),
    );
    command.extend(["--strip-debug", "--strip-producers", "-o"].map(String::from));
    command.extend([wasm.display().to_string(), wasm.display().to_string()]);
    command
}

fn run(command: &[String], cwd: &Path) -> Result<(), String> {
    println!("$ {}", command.join(" "));
    let status = Command::new(&command[0])
        .args(&command[1..])
        .current_dir(cwd)
        .status()
        .map_err(|error| format!("{}: {error}", command[0]))?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| format!("{} failed: {status}", command[0]))
}

/// Bind, shrink and stage the game already built by [`build_command`].
fn package_game(
    root: &Path,
    target: &Path,
    game: &Game,
    site: &Path,
    template: &str,
) -> Result<(), String> {
    run(&bindgen_command(target, game, site), root)?;
    // Optional size pass: an old or missing wasm-opt only costs download size.
    let wasm = site.join(format!("{OUTPUT_NAME}_bg.wasm"));
    if let Err(error) = run(&optimise_command(&wasm), root) {
        println!("skipping the wasm-opt size pass ({error})");
    }
    let size = fs::metadata(&wasm)
        .map_err(|error| error.to_string())?
        .len();
    fs::write(site.join("index.html"), game_page(template, game, size))
        .map_err(|e| e.to_string())?;
    println!("{}: {:.1} MB wasm", game.crate_name, size as f64 / 1e6);
    Ok(())
}

/// The site folder from `build-web`'s arguments.
///
/// A relative `--site` is taken from `cwd`, where the command was run, and
/// made absolute: the build tools run from the workspace root.
fn parse_args(args: &[String], root: &Path, cwd: &Path) -> Result<PathBuf, String> {
    let mut site = root.join("site");
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        if arg == "--site" {
            site = cwd.join(args.next().ok_or("--site needs a folder")?);
        } else {
            return Err(format!("unknown argument {arg}; {USAGE}"));
        }
    }
    Ok(site)
}

/// The version of package `name` in a `Cargo.lock`.
fn locked_version(lock: &str, name: &str) -> Option<String> {
    let header = format!("name = \"{name}\"");
    let mut lines = lock.lines();
    lines.find(|line| *line == header)?;
    let version = lines.next()?.strip_prefix("version = \"")?;
    Some(version.strip_suffix('"')?.to_owned())
}

/// `Ok` when `installed` (`wasm-bindgen --version` output, if it ran) is
/// the locked version; otherwise how to install the right one.
fn check_bindgen(installed: Option<&str>, locked: &str) -> Result<(), String> {
    let install = format!("cargo install wasm-bindgen-cli --version {locked} --locked");
    match installed.and_then(|output| output.split_whitespace().nth(1)) {
        Some(version) if version == locked => Ok(()),
        Some(version) => Err(format!(
            "wasm-bindgen {version} is installed but Cargo.lock has {locked}; run: {install}"
        )),
        None => Err(format!("wasm-bindgen is not installed; run: {install}")),
    }
}

/// Fail before the long build if wasm-bindgen would reject its output.
fn ensure_bindgen(root: &Path) -> Result<(), String> {
    let lock = fs::read_to_string(root.join("Cargo.lock")).map_err(|error| error.to_string())?;
    let locked = locked_version(&lock, "wasm-bindgen").ok_or("no wasm-bindgen in Cargo.lock")?;
    let output = Command::new("wasm-bindgen").arg("--version").output().ok();
    let installed = output.map(|output| String::from_utf8_lossy(&output.stdout).into_owned());
    check_bindgen(installed.as_deref(), &locked)
}

fn build_web(args: &[String]) -> Result<(), String> {
    let root = root();
    let cwd = std::env::current_dir().map_err(|error| error.to_string())?;
    let site = parse_args(args, &root, &cwd)?;
    ensure_bindgen(&root)?;
    let template = fs::read_to_string(root.join("web").join("game.html"))
        .map_err(|error| error.to_string())?;
    fs::create_dir_all(&site).map_err(|error| error.to_string())?;
    run(&build_command(&GAME), &root)?;
    let target = target_dir(&root, std::env::var_os("CARGO_TARGET_DIR"));
    package_game(&root, &target, &GAME, &site, &template)?;
    println!("site ready in {}", site.display());
    Ok(())
}

const USAGE: &str = "usage: cargo xtask build-web [--site DIR]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("build-web") => build_web(&args[1..]),
        _ => Err(USAGE.to_owned()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests;
