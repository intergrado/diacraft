//! What the build asks of the stencil index: the order of its files, their pack, and the pack of the first lines that the browser's program holds
//! until the page has fetched the whole. `build.rs` and `cargo xtask site --web` compile this file by its path, beside `format.rs`; the program only
//! unpacks, and asks this file for a pack's mark, so the engine compiles the rest for its tests alone, which hold the pack to what it unpacks.

use std::fmt::Write as _;

use super::format::{BOUNDARY, MAX_STENCILS, records};

/// The stencils whose masters the pack of the first lines holds too: those the program draws from its own tables (`store::BASIC_SET`).
pub(crate) const WHOLE_IN_FIRST: [&str; 2] = ["basic", "flowchart"];

/// The order of the stencils: one id on each line.
pub(crate) fn parse_order(text: &str) -> Result<Vec<String>, String> {
    let ids: Vec<String> = records(text)?
        .into_iter()
        .map(|(at, line)| {
            if line.contains(['\t', ' ', '/', '\\', '<', '>', '=']) {
                Err(format!("line {at}: no stencil id: {line:?}"))
            } else {
                Ok(line.to_owned())
            }
        })
        .collect::<Result<_, _>>()?;
    if ids.len() > MAX_STENCILS {
        return Err(format!("more than {MAX_STENCILS} stencils"));
    }
    Ok(ids)
}

/// The pack of the files: each, in the order given, after a line that names it.
pub fn pack(files: &[(String, String)]) -> String {
    let mut out = String::new();
    for (id, text) in files {
        let _ = writeln!(out, "{BOUNDARY}\t{id}");
        out.push_str(text);
        if !text.ends_with('\n') {
            out.push('\n');
        }
    }
    out
}

/// The files with the first record of each alone (its id, title, folder, what is open and its Quick Shapes), and [`WHOLE_IN_FIRST`] whole.
pub(crate) fn first_lines(files: &[(String, String)]) -> Vec<(String, String)> {
    let first = |text: &str| text.lines().find(|line| !line.is_empty() && !line.starts_with('#')).unwrap_or_default().to_owned();
    files.iter().map(|(id, text)| (id.clone(), if WHOLE_IN_FIRST.contains(&id.as_str()) { text.clone() } else { first(text) })).collect()
}

/// What tells a pack from that of any other build, and from a damaged one: FNV-1a of its text.
pub(crate) fn mark(pack: &[u8]) -> u64 {
    pack.iter().fold(0xcbf2_9ce4_8422_2325, |held, byte| (held ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3))
}
