//! Trunk's build of the web app's module, which holds no folder of the machine that builds it.
//!
//! A panic says the source file it stands in, and the compiler writes that path as it read the file: a module built plainly names the home folder of whoever built it some seven hundred
//! times. [`build`] tells the compiler to leave out what stands before each crate's own folder (`egui-0.35.0/src/context.rs`), and [`check`] holds every module to it, also one that
//! another machine built (`--dist DIR`).

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use serde_json::Value;

use super::app::{LANGUAGE_DATA_REQUIRED_VARIABLE, LANGUAGE_DATA_VARIABLE};

/// The target of the module, whose flags stand in [`CONFIG`].
const TARGET: &str = "wasm32-unknown-unknown";

/// The file of the repository that holds the flags every build of the module has.
const CONFIG: &str = ".cargo/config.toml";

/// Cargo's variable for the compiler's flags, which takes the place of those of [`CONFIG`], and what stands between two of them in it (a flag may hold a space).
const FLAGS_VARIABLE: &str = "CARGO_ENCODED_RUSTFLAGS";
const BETWEEN_FLAGS: &str = "\u{1f}";

/// Where the sources of the standard library are in a toolchain that has them.
const LIBRARY_SOURCES: &str = "lib/rustlib/src/rust";

/// What a path into a person's home folder holds, on Linux, macOS and Windows.
const HOMES: [&str; 3] = ["/home/", "/Users/", "C:\\"];

/// The most characters of a path that [`check`] shows.
const SHOWN_PATH: usize = 100;

/// A folder that the compiler replaces at the start of a source file's path, and what it writes for it.
type Folder = (String, String);

/// Runs `trunk build --release --locked` in the web app's folder. Trunk makes the wasm, runs `wasm-bindgen` and `wasm-opt`, and writes `dist/web`.
pub(super) fn build(root: &Path) -> Result<(), String> {
    let config = root.join(CONFIG);
    let config = std::fs::read_to_string(&config).map_err(|e| format!("{}: {e}", config.display()))?;
    let flags = flags(&config, &folders(&packages(root)?, &sysroot()?)?)?;
    let dir = root.join("apps").join("diacraft-web");
    eprintln!("$ trunk build --release --locked   (in apps/diacraft-web)");
    // The language data is for the files the site serves: the module carries none of it, so the build of the module does not see the variables that would make it.
    let status = Command::new("trunk")
        .current_dir(&dir)
        .args(["build", "--release", "--locked"])
        .env(FLAGS_VARIABLE, flags)
        .env_remove(LANGUAGE_DATA_VARIABLE)
        .env_remove(LANGUAGE_DATA_REQUIRED_VARIABLE)
        .status()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                "trunk is not installed: `cargo install --locked trunk` (docs/web-app.md, \"Build and check\"), or give a finished build with --dist DIR"
                    .to_owned()
            } else {
                format!("trunk: failed to spawn: {e}")
            }
        })?;
    if status.success() { Ok(()) } else { Err(format!("trunk build exited with {status}")) }
}

/// Refuses a module that holds a path into somebody's home folder: it is public, and such a path names who built it.
pub(super) fn check(module: &[u8]) -> Result<(), String> {
    for home in HOMES {
        let Some(at) = module.windows(home.len()).position(|bytes| bytes == home.as_bytes()) else { continue };
        let path: String =
            module.get(at..).unwrap_or_default().iter().take(SHOWN_PATH).take_while(|b| b.is_ascii_graphic()).map(|&b| char::from(b)).collect();
        return Err(format!("it holds a folder of the machine that built it, `{path}` (docs/web-app.md, \"What the check holds\")"));
    }
    Ok(())
}

/// The crates of the module as `cargo metadata` gives them, with the folder of each: a crate that is not on this machine yet is fetched.
fn packages(root: &Path) -> Result<Value, String> {
    let args = ["metadata", "--format-version", "1", "--locked", "--filter-platform", TARGET];
    let mut cargo = xtask::cargo();
    cargo.current_dir(root).args(args);
    serde_json::from_slice(&output(cargo, "cargo metadata")?).map_err(|e| format!("cargo metadata: bad JSON: {e}"))
}

/// The folder of the toolchain.
fn sysroot() -> Result<String, String> {
    let mut rustc = Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()));
    rustc.current_dir(xtask::root()).args(["--print", "sysroot"]);
    let printed = output(rustc, "rustc --print sysroot")?;
    String::from_utf8(printed).map(|path| path.trim().to_owned()).map_err(|_| "rustc --print sysroot: not UTF-8".to_owned())
}

fn output(mut command: Command, what: &str) -> Result<Vec<u8>, String> {
    let out = command.output().map_err(|e| format!("{what}: failed to spawn: {e}"))?;
    if out.status.success() { Ok(out.stdout) } else { Err(format!("{what} failed:\n{}", String::from_utf8_lossy(&out.stderr).trim())) }
}

/// The folders the compiler leaves out of the paths, each with what it writes for it, the shorter first (of two that begin a path, the compiler takes the later).
///
/// - The repository: a path of a crate of the workspace begins there.
/// - The folder that holds a fetched crate's own, so that the path begins at the crate. A crate that is a whole repository stands in a folder named after a commit, and has its name for it.
/// - The standard library's sources, whose paths begin at `library/`.
/// - The build's folder (`target`), for the sources that a build script writes.
fn folders(metadata: &Value, sysroot: &str) -> Result<Vec<Folder>, String> {
    let text =
        |value: &Value, key: &str| value.get(key).and_then(Value::as_str).map(str::to_owned).ok_or_else(|| format!("cargo metadata: no `{key}`"));
    let mut found: BTreeSet<Folder> = BTreeSet::from([
        (text(metadata, "workspace_root")?, String::new()),
        (text(metadata, "target_directory")?, "target".to_owned()),
        (Path::new(sysroot).join(LIBRARY_SOURCES).to_string_lossy().into_owned(), String::new()),
    ]);
    for package in metadata.get("packages").and_then(Value::as_array).ok_or("cargo metadata: no `packages`")? {
        if package.get("source").is_none_or(Value::is_null) {
            continue;
        }
        let (name, manifest) = (text(package, "name")?, text(package, "manifest_path")?);
        let own = Path::new(&manifest).parent().ok_or_else(|| format!("cargo metadata: {manifest}: no folder"))?;
        let named = own.file_name().and_then(|folder| folder.to_str()).is_some_and(|folder| folder.starts_with(&name));
        found.insert(match own.parent().filter(|_| named) {
            Some(above) => (above.to_string_lossy().into_owned(), String::new()),
            None => (own.to_string_lossy().into_owned(), name),
        });
    }
    let mut found: Vec<Folder> = found.into_iter().collect();
    found.sort_by_key(|(folder, _)| folder.len());
    Ok(found)
}

/// The compiler's flags for the module, as [`FLAGS_VARIABLE`] takes them: those that `config`, the text of [`CONFIG`], gives its target, and one for each of `folders`.
fn flags(config: &str, folders: &[Folder]) -> Result<String, String> {
    let config: toml::Table = config.parse().map_err(|e| format!("{CONFIG}: {e}"))?;
    let of_target = config.get("target").and_then(|targets| targets.get(TARGET)).and_then(|target| target.get("rustflags"));
    let of_target = of_target.and_then(toml::Value::as_array).ok_or_else(|| format!("{CONFIG}: no list of `rustflags` for {TARGET}"))?;
    let mut flags = Vec::with_capacity(of_target.len() + folders.len());
    for flag in of_target {
        flags.push(flag.as_str().ok_or_else(|| format!("{CONFIG}: a flag for {TARGET} is no text"))?.to_owned());
    }
    flags.extend(folders.iter().map(|(folder, written)| format!("--remap-path-prefix={folder}={written}")));
    Ok(flags.join(BETWEEN_FLAGS))
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/site/web_build/tests.rs"]
mod tests;
