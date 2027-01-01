//! `cargo xtask blocks`: the table of Unicode's blocks in `diacraft-fonts`, generated from the `Blocks.txt` of the Unicode Character Database.
//!
//! The file is one the caller fetched from unicode.org: the command reads it and never fetches. Its version and SHA-256 are pinned in
//! [`PINS`], and the data is under the Unicode License V3 (SPDX `Unicode-3.0`). The same source always gives the same bytes, so
//! `--check` can say that the committed table is what the source gives. docs/development.md, "Files a command writes".

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// What `cargo xtask blocks` prints for a mistake in its command line.
pub const USAGE: &str = "usage: cargo xtask blocks --source <FILE> [--check]

  --source <FILE>  Blocks.txt of the Unicode version this tool is pinned to, as unicode.org gives it
  --check          write nothing: fail when the committed table is not what the source gives
";

/// Unicode 18.0.0's `Blocks.txt`.
pub const PINS: Pins<'static> = Pins { version: "18.0.0", sha256: "a58f8d322f3c5e254f9f97b1cbf76a454a7e02de6ac35619a5e4f27aaabfd553" };

/// Where the table goes, from the root of the repository.
pub const OUTPUT: &str = "crates/fonts/src/blocks/table.rs";

/// The most the source may hold: the real file is 12 KB.
const MAX_FILE_BYTES: u64 = 1024 * 1024;
/// The most blocks a source may hold (Unicode 18.0.0 has 353).
const MAX_BLOCKS: usize = 10_000;
/// The last code point there is.
const LAST_CODE_POINT: u32 = 0x10_FFFF;

/// The source the table is made from. Changing a pin means reading the new file again: the licence and the rows.
#[derive(Clone, Copy, Debug)]
pub struct Pins<'a> {
    /// The Unicode version the file's first line names.
    pub version: &'a str,
    /// The SHA-256 of the file.
    pub sha256: &'a str,
}

/// One block of the source.
struct Block {
    first: u32,
    last: u32,
    name: String,
}

/// `cargo xtask blocks`: writes the table of blocks under `root`, or with `--check` says whether it is what the source gives.
pub fn run(root: &Path, args: &[&str]) -> Result<(), String> {
    run_with(root, args, &PINS)
}

/// [`run`] with the pins named, for the tests' miniature source.
pub fn run_with(root: &Path, args: &[&str], pins: &Pins) -> Result<(), String> {
    let (source, check) = parse_args(args)?;
    let blocks = parse(&read_source(&source, pins)?)?;
    let text = render(&blocks, pins);
    let path = root.join(OUTPUT);
    if check {
        if std::fs::read_to_string(&path).ok().as_deref() != Some(text.as_str()) {
            return Err(format!("{OUTPUT} is not what the source gives: run `cargo xtask blocks --source <FILE>` and commit it"));
        }
        println!("blocks: {OUTPUT} is what the source gives ({} blocks)", blocks.len());
        return Ok(());
    }
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    }
    std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    println!("blocks: wrote {OUTPUT}: {} rows", blocks.len());
    Ok(())
}

fn parse_args(args: &[&str]) -> Result<(PathBuf, bool), String> {
    let (mut source, mut check) = (None, false);
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match *arg {
            "--check" => check = true,
            "--source" => source = Some(PathBuf::from(rest.next().ok_or_else(|| format!("--source needs a path\n\n{USAGE}"))?)),
            other => return Err(format!("unknown option `{other}`\n\n{USAGE}")),
        }
    }
    let source = source.ok_or_else(|| format!("--source <FILE> is needed: Blocks.txt\n\n{USAGE}"))?;
    Ok((source, check))
}

/// The source's text, once its size, its version and its digest are what is pinned.
fn read_source(path: &Path, pins: &Pins) -> Result<String, String> {
    let meta = std::fs::metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if meta.len() > MAX_FILE_BYTES {
        return Err(format!("{}: {} bytes is more than the {MAX_FILE_BYTES} this tool reads", path.display(), meta.len()));
    }
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let head = format!("# Blocks-{}.txt", pins.version);
    if text.lines().next() != Some(head.as_str()) {
        return Err(format!("{}: the first line is not `{head}`", path.display()));
    }
    let digest = crate::sha256(text.as_bytes());
    if digest != pins.sha256 {
        return Err(format!("{}: SHA-256 {digest} is not the pinned {}", path.display(), pins.sha256));
    }
    Ok(text)
}

/// The rows of the file, `first..last; name`, checked to be in order, none over another, each a whole column.
fn parse(text: &str) -> Result<Vec<Block>, String> {
    let mut blocks: Vec<Block> = Vec::new();
    for line in text.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('#')) {
        let block = parse_row(line).ok_or_else(|| format!("not a row `first..last; name`: `{line}`"))?;
        if block.first % 16 != 0 || block.last % 16 != 15 {
            return Err(format!("a block is a whole column, from ...0 to ...F: `{line}`"));
        }
        if blocks.last().is_some_and(|before| before.last >= block.first) {
            return Err(format!("the blocks are not in order, or overlap, at `{line}`"));
        }
        if !block.name.chars().all(|c| c.is_ascii_alphanumeric() || c == ' ' || c == '-') {
            return Err(format!("a block name holds letters, digits, spaces and hyphens only: `{line}`"));
        }
        if blocks.len() >= MAX_BLOCKS {
            return Err(format!("more than {MAX_BLOCKS} blocks"));
        }
        blocks.push(block);
    }
    Ok(blocks)
}

fn parse_row(line: &str) -> Option<Block> {
    let (range, name) = line.split_once(';')?;
    let (first, last) = range.split_once("..")?;
    let first = u32::from_str_radix(first.trim(), 16).ok()?;
    let last = u32::from_str_radix(last.trim(), 16).ok()?;
    let name = name.trim();
    (first <= last && last <= LAST_CODE_POINT && !name.is_empty()).then(|| Block { first, last, name: name.to_owned() })
}

/// The table file: its head, then the lines the digest in the head is of.
fn render(blocks: &[Block], pins: &Pins) -> String {
    let mut body = format!(
        "//! The blocks of Unicode {}, in the order of their code points.\n\
         //!\n\
         //! Data of the Unicode Character Database's `Blocks.txt` under the Unicode License V3 (SPDX `Unicode-3.0`): the notices are in NOTICE\n\
         //! and ATTRIBUTION.md.\n\
         \n\
         use super::Block;\n\
         \n\
         /// Every block, sorted by its first code point, none over another.\n\
         #[rustfmt::skip]\n\
         pub static BLOCKS: &[Block] = &[\n",
        pins.version
    );
    for b in blocks {
        // Writing to a String does not fail.
        let _ = writeln!(body, "    Block {{ first: 0x{:04X}, last: 0x{:04X}, name: \"{}\" }},", b.first, b.last, b.name);
    }
    body.push_str("];\n");
    format!(
        "// @generated by cargo xtask blocks; do not edit.\n\
         // Source: xtask/src/generators/blocks.rs and Unicode's Blocks.txt {}. Change the generator or its source, run it again and commit the result.\n\
         // SHA-256 of the lines below: {}\n{body}",
        pins.version,
        crate::sha256(body.as_bytes())
    )
}
