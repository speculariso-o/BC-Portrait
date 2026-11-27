//! `cargo xtask build [--platform macos|windows[,...]]`
//! Builds the userscript, then the desktop app's installers for each platform
//! (default: the current OS). BASE_URL is passed through to the userscript build.

use std::{
    env,
    path::Path,
    process::{exit, Command},
};

const USAGE: &str = "usage: cargo xtask build [--platform macos|windows[,...]]  (default: current OS)";

/// One platform's build: Rust target, Tauri bundle formats, rustup targets it needs.
type Build = (&'static str, &'static str, &'static [&'static str]);

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let platforms = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["build"] => host(),
        ["build", "--platform", platforms] => platforms,
        _ => fail(USAGE),
    };
    // Validate every platform before spending minutes on the first build.
    let builds: Vec<Build> = platforms.split(',').map(|p| build_for(p.trim())).collect();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();

    run(pnpm(root).args(["-C", "packages/userscript", "build"]));
    for (target, bundles, rust_targets) in builds {
        run(Command::new("rustup").args(["target", "add"]).args(rust_targets));
        run(pnpm(root).args(["-C", "apps/desktop", "tauri", "build", "--target", target, "--bundles", bundles]));
        println!("built: apps/desktop/src-tauri/target/{target}/release/bundle/");
    }
}

fn build_for(platform: &str) -> Build {
    match platform {
        "macos" if cfg!(target_os = "macos") => {
            ("universal-apple-darwin", "app,dmg", &["aarch64-apple-darwin", "x86_64-apple-darwin"])
        }
        "macos" => fail("macOS builds need a Mac (Apple SDK, hdiutil)"),
        "windows" if cfg!(windows) => ("x86_64-pc-windows-msvc", "nsis", &["x86_64-pc-windows-msvc"]),
        // Cross-compile from macOS/Linux: needs mingw-w64 and NSIS (brew install mingw-w64 nsis).
        "windows" => ("x86_64-pc-windows-gnu", "nsis", &["x86_64-pc-windows-gnu"]),
        _ => fail(USAGE),
    }
}

fn host() -> &'static str {
    if cfg!(windows) { "windows" } else { "macos" }
}

fn pnpm(root: &Path) -> Command {
    // On Windows pnpm is often a .cmd shim, which Command can't launch directly.
    let mut cmd = if cfg!(windows) {
        let mut cmd = Command::new("cmd");
        cmd.args(["/C", "pnpm"]);
        cmd
    } else {
        Command::new("pnpm")
    };
    cmd.current_dir(root);
    cmd
}

fn run(cmd: &mut Command) {
    if !cmd.status().is_ok_and(|s| s.success()) {
        fail(&format!("failed: {cmd:?}"));
    }
}

fn fail(msg: &str) -> ! {
    eprintln!("{msg}");
    exit(1)
}
