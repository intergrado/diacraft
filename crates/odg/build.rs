//! Packs what the crate embeds deflated: the kinds of the technical sentences of a refused save, `src/write/save/refusal_words.tsv`, into `$OUT_DIR/refusal-words.bin`.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

use std::io::Write as _;
use std::path::PathBuf;

const TABLE: &str = "src/write/save/refusal_words.tsv";

fn pack() -> std::io::Result<()> {
    // OUT_DIR is always set by cargo for a build script; without it nothing can be written, which is an error to show.
    let out = std::env::var_os("OUT_DIR").ok_or_else(|| std::io::Error::other("OUT_DIR is not set"))?;
    let mut packed = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::best());
    packed.write_all(&std::fs::read(TABLE)?)?;
    std::fs::write(PathBuf::from(out).join("refusal-words.bin"), packed.finish()?)
}

fn main() {
    println!("cargo::rerun-if-changed={TABLE}");
    println!("cargo::rerun-if-changed=build.rs");
    if let Err(why) = pack() {
        println!("cargo::error={TABLE}: {why}");
    }
}
