//! Packs what the engine embeds deflated: the stencil index, and the tables of the stencils that [`TABLES`] names.
//!
//! The index is the files `stencil-index/*.tsv` that `cargo xtask stencils` writes, each checked with the reader the engine uses
//! (`src/stencil/catalogue/index/format.rs`, compiled here by its path), joined in the order `_catalogue.tsv` gives (`packing.rs`) and deflated into `$OUT_DIR/stencil-index.bin`.
//! `stencil-index-first.bin` is the pack of their first lines, which the browser's program holds in its place, `stencil-index-mark.rs` the mark of the whole one,
//! by which that program knows the file the page fetches, and `open-by-default.rs` the ids of the stencils that are shipped and open by default, in that order.
//!
//! A file that is missing, one the order does not name and one that cannot be read (a merge conflict) stop the build, with the command that writes the index again. A build with the
//! `stencil-tables` feature, which the generator is built with, warns instead and packs nothing, so that the generator can be built to write the index.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

#[path = "src/stencil/catalogue/index/format.rs"]
#[expect(dead_code, reason = "the build only checks the files: the writer and the records' facts are for the program and its generator")]
pub mod format;

#[path = "src/stencil/catalogue/index/packing.rs"]
mod packing;

use std::collections::HashSet;
use std::io::Write as _;
use std::path::{Path, PathBuf};

const FOLDER: &str = "stencil-index";
const COMMAND: &str = "run `cargo xtask stencils` and commit what it writes";

/// The tables that `src/stencil/packed.rs` reads, each with its name in `$OUT_DIR`.
const TABLES: [(&str, &str); 5] = [
    ("src/stencil/families/tables/family_general/tips.tsv", "handle-tips.bin"),
    ("src/stencil/families/tables/family_cloud/import_keys.tsv", "cloud-import-keys.bin"),
    ("src/stencil/former_identities.tsv", "former-identities.bin"),
    ("src/stencil/subject_words.tsv", "subject-words.bin"),
    ("src/stencil/bundled_identities.tsv", "bundled-identities.bin"),
];

/// The files of the folder, in order, and the ids of the stencils that are shipped and open by default.
type Files = (Vec<(String, String)>, Vec<String>);

fn read(folder: &Path, name: &str) -> Result<String, String> {
    std::fs::read_to_string(folder.join(name)).map_err(|e| format!("{FOLDER}/{name}: {e}"))
}

/// Whether a record says its stencil is shipped (`StencilSpec::shipped`) and open by default: not bundled, with masters or members, and open by default.
fn open_by_default(record: &format::Stencil) -> bool {
    !record.bundled && record.default_open && (!record.masters.is_empty() || !record.members.is_empty())
}

/// The files of the folder, checked and in order, with the ids of the stencils that are shipped and open by default, in that order.
fn files(folder: &Path) -> Result<Files, String> {
    let order = packing::parse_order(&read(folder, format::ORDER_FILE)?).map_err(|why| format!("{FOLDER}/{}: {why}", format::ORDER_FILE))?;
    let mut names: HashSet<String> = HashSet::from([format::ORDER_FILE.to_owned()]);
    let mut found = Vec::with_capacity(order.len());
    let mut defaults = Vec::new();
    for id in order {
        let name = format!("{id}{}", format::EXTENSION);
        let text = read(folder, &name)?;
        let stencil = format::parse(&text).map_err(|why| format!("{FOLDER}/{name}: {why}"))?;
        if stencil.id != id {
            return Err(format!("{FOLDER}/{name}: it holds the stencil `{}`", stencil.id));
        }
        if open_by_default(&stencil) {
            defaults.push(id.clone());
        }
        names.insert(name);
        found.push((id, text));
    }
    let entries = std::fs::read_dir(folder).map_err(|e| format!("{FOLDER}: {e}"))?;
    for entry in entries {
        let name = entry.map_err(|e| format!("{FOLDER}: {e}"))?.file_name().to_string_lossy().into_owned();
        if name.ends_with(format::EXTENSION) && !names.contains(&name) {
            return Err(format!("{FOLDER}/{name}: {} does not name it", format::ORDER_FILE));
        }
    }
    Ok((found, defaults))
}

fn deflated(text: &str) -> Result<Vec<u8>, String> {
    let mut out = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::best());
    out.write_all(text.as_bytes()).and_then(|()| out.finish()).map_err(|e| format!("the pack could not be written: {e}"))
}

/// Writes `bytes` to the file `name` of the build folder.
fn put(out: &Path, name: &str, bytes: &[u8]) {
    let path = out.join(name);
    if let Err(e) = std::fs::write(&path, bytes) {
        println!("cargo::error=writing {}: {e}", path.display());
    }
}

fn main() {
    println!("cargo::rerun-if-changed={FOLDER}");
    for (table, _) in TABLES {
        println!("cargo::rerun-if-changed={table}");
    }
    println!("cargo::rerun-if-changed=src/stencil/catalogue/index/format.rs");
    println!("cargo::rerun-if-changed=src/stencil/catalogue/index/packing.rs");
    println!("cargo::rerun-if-changed=build.rs");
    // OUT_DIR is always set by cargo for a build script; without it nothing can be written, which is an error to show.
    let Some(out) = std::env::var_os("OUT_DIR") else {
        println!("cargo::error=OUT_DIR is not set");
        return;
    };
    let out = PathBuf::from(out);
    for (table, name) in TABLES {
        match std::fs::read_to_string(table).map_err(|e| e.to_string()).and_then(|text| deflated(&text)) {
            Ok(bytes) => put(&out, name, &bytes),
            Err(why) => println!("cargo::error={table}: {why}"),
        }
    }
    let generating = std::env::var_os("CARGO_FEATURE_STENCIL_TABLES").is_some();
    let (found, open) = files(Path::new(FOLDER)).unwrap_or_else(|why| {
        // A newline would end the line early and let the rest be read as another directive.
        let why = why.replace(['\n', '\r'], " ");
        if generating {
            println!("cargo::warning=the stencil index cannot be read, so this build reads the tables instead; {COMMAND}: {why}");
        } else {
            println!("cargo::error=the stencil index cannot be read; {COMMAND}: {why}");
        }
        (Vec::new(), Vec::new())
    });
    let whole = packing::pack(&found);
    for (name, pack) in [("stencil-index.bin", &whole), ("stencil-index-first.bin", &packing::pack(&packing::first_lines(&found)))] {
        match deflated(pack) {
            Ok(bytes) => put(&out, name, &bytes),
            Err(why) => println!("cargo::error={name}: {why}"),
        }
    }
    put(&out, "stencil-index-mark.rs", format!("{}_u64", packing::mark(whole.as_bytes())).as_bytes());
    let ids: Vec<String> = open.iter().map(|id| format!("{id:?}")).collect();
    put(&out, "open-by-default.rs", format!("&[{}]", ids.join(", ")).as_bytes());
}
