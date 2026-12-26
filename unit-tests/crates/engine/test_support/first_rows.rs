//! The first lines of the stencil index for tests: a test's process may be a program that came with them alone, as the browser's does.

use std::io::Read as _;
use std::sync::atomic::{AtomicBool, Ordering};

static ALONE: AtomicBool = AtomicBool::new(false);

/// From now on this process is a program that came with the first lines alone, whatever it read of the stencil index before. Each test has a process of its own.
pub fn come_alone() {
    ALONE.store(true, Ordering::SeqCst);
}

/// The file the page fetches: the whole index as text. It is empty where the pack cannot be read, and the program refuses it then.
pub fn file() -> Vec<u8> {
    let mut text = Vec::new();
    let pack: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/stencil-index.bin"));
    if flate2::read::DeflateDecoder::new(pack).read_to_end(&mut text).is_err() {
        text.clear();
    }
    text
}

/// The pack of the first lines, for a process that came with them alone.
pub(crate) fn pack() -> Option<&'static [u8]> {
    let pack: &'static [u8] = include_bytes!(concat!(env!("OUT_DIR"), "/stencil-index-first.bin"));
    (cfg!(target_arch = "wasm32") || ALONE.load(Ordering::SeqCst)).then_some(pack)
}
