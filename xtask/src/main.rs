//! `cargo xtask build [--platform macos|windows[,...]]`
//! Builds the userscript, then the desktop app's installers for each platform
//! (default: the current OS), and collects the shippable files in `dist/`.
//! BASE_URL is passed through to the userscript build.

use std::{
    env, fs,
    path::Path,
    process::{exit, Command},
};

const USAGE: &str = "usage: cargo xtask build [--platform macos|windows[,...]]  (default: current OS)";

/// One platform's build: Rust target, Tauri bundle formats, rustup targets it needs,
/// and the installer to ship (bundle subfolder, file extension).
type Build = (&'static str, &'static str, &'static [&'static str], (&'static str, &'static str));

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

    let dist = root.join("dist");
    fs::create_dir_all(&dist).unwrap_or_else(|e| fail(&format!("{}: {e}", dist.display())));

    run(pnpm(root).args(["-C", "packages/userscript", "build"]));
    copy_files(&root.join("packages/userscript/dist"), None, &dist);
    for (target, bundles, rust_targets, (installer_dir, ext)) in builds {
        run(Command::new("rustup").args(["target", "add"]).args(rust_targets));
        run(pnpm(root).args(["-C", "apps/desktop", "tauri", "build", "--target", target, "--bundles", bundles]));
        let bundle = root.join("apps/desktop/src-tauri/target").join(target).join("release/bundle");
        copy_files(&bundle.join(installer_dir), Some(ext), &dist);
    }
}

/// Copies the files in `dir` (only `.ext` ones, if given) into `dest`, overwriting.
fn copy_files(dir: &Path, ext: Option<&str>, dest: &Path) {
    let entries = fs::read_dir(dir).unwrap_or_else(|e| fail(&format!("{}: {e}", dir.display())));
    for path in entries.flatten().map(|entry| entry.path()) {
        if path.is_file() && ext.is_none_or(|ext| path.extension().is_some_and(|x| x == ext)) {
            let name = path.file_name().unwrap();
            fs::copy(&path, dest.join(name)).unwrap_or_else(|e| fail(&format!("{}: {e}", path.display())));
            println!("dist/{}", name.to_string_lossy());
        }
    }
}

fn build_for(platform: &str) -> Build {
    match platform {
        "macos" if cfg!(target_os = "macos") => {
            ("universal-apple-darwin", "app,dmg", &["aarch64-apple-darwin", "x86_64-apple-darwin"], ("dmg", "dmg"))
        }
        "macos" => fail("macOS builds need a Mac (Apple SDK, hdiutil)"),
        "windows" if cfg!(windows) => ("x86_64-pc-windows-msvc", "nsis", &["x86_64-pc-windows-msvc"], ("nsis", "exe")),
        // Cross-compile from macOS/Linux: needs mingw-w64 and NSIS (brew install mingw-w64 nsis).
        "windows" => ("x86_64-pc-windows-gnu", "nsis", &["x86_64-pc-windows-gnu"], ("nsis", "exe")),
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
