//! The characters of the site's pages against the subsets of its fonts.
//!
//! A subset holds the characters that the catalogs and pages use and its typeface draws. A reader's own face draws any other character, so each one that a page may
//! hold is in [`OUTSIDE`] with the reason. The table is of the files by the hash in their names: a subset made again takes a new name, and a new row here.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use roxmltree::{Document, Node, ParsingOptions};

use super::HASHED_DIR;

/// The characters that both Besley files draw.
const BESLEY: &[(u32, u32)] = &[
    (0x0020, 0x007E),
    (0x00A0, 0x00FF),
    (0x0152, 0x0153),
    (0x2013, 0x2014),
    (0x2018, 0x201A),
    (0x201C, 0x201E),
    (0x2022, 0x2022),
    (0x2026, 0x2026),
    (0x2039, 0x203A),
    (0x20AC, 0x20AC),
    (0x2212, 0x2212),
];

/// Those of Martian Mono: Besley's, and the numero sign, the trademark sign and four arrows.
const MARTIAN_MONO: &[(u32, u32)] = &[
    (0x0020, 0x007E),
    (0x00A0, 0x00FF),
    (0x0152, 0x0153),
    (0x2013, 0x2014),
    (0x2018, 0x201A),
    (0x201C, 0x201E),
    (0x2022, 0x2022),
    (0x2026, 0x2026),
    (0x2039, 0x203A),
    (0x20AC, 0x20AC),
    (0x2116, 0x2116),
    (0x2122, 0x2122),
    (0x2190, 0x2193),
    (0x2212, 0x2212),
];

/// The three subsets of `site/assets/hashed/`.
pub(super) const FACES: [Face; 3] = [
    Face { name: "besley-roman", hash: "2c0b2ec8fc3f", ranges: BESLEY },
    Face { name: "besley-italic", hash: "2bfd7678b5fe", ranges: BESLEY },
    Face { name: "martian-mono", hash: "f68a72c58831", ranges: MARTIAN_MONO },
];

/// What a page may hold that a subset does not draw, `docs/website.md` ("Fonts") with them.
pub(super) const OUTSIDE: [(u32, u32); 9] = [
    // The narrow no-break space: no typeface of the site has it.
    (0x202F, 0x202F),
    // The trademark sign: Besley has none, Martian Mono has it.
    (0x2122, 0x2122),
    // The plain arrows: Besley has none, Martian Mono has them.
    (0x2190, 0x2193),
    // The slanted arrows of a key: no typeface of the site has them.
    (0x2196, 0x2199),
    // The arrows of the keys of a keyboard: no typeface of the site has them.
    (0x21A9, 0x21E7),
    // The keys of a Mac and the forward delete: no typeface of the site has them.
    (0x2318, 0x2326),
    // The escape key of a Mac: no typeface of the site has it.
    (0x238B, 0x238B),
    // The check mark of the change log: no typeface of the site has it.
    (0x2714, 0x2714),
    // The names of Japanese and Chinese in the list of the window's languages: a visitor's own typeface draws them.
    (0x4E00, 0x9FFF),
];

/// One subset: the file name before the hash, the start of the hash of the bytes that hold these characters, and the ranges of the characters it draws.
pub(super) struct Face {
    pub(super) name: &'static str,
    pub(super) hash: &'static str,
    pub(super) ranges: &'static [(u32, u32)],
}

/// Checks the characters of the text of every page of `names`, files of the folder `dir`, when it holds the subsets.
pub(super) fn check<'a>(dir: &Path, names: impl Iterator<Item = &'a String>) -> Result<(), String> {
    check_with(&FACES, &OUTSIDE, dir, names)
}

pub(super) fn check_with<'a>(faces: &[Face], outside: &[(u32, u32)], dir: &Path, names: impl Iterator<Item = &'a String>) -> Result<(), String> {
    let names: Vec<&String> = names.collect();
    let held = held(faces, &names)?;
    if held.is_empty() {
        return Ok(());
    }
    let mut seen = BTreeSet::new();
    for page in names.iter().filter(|name| name.ends_with(".html")) {
        let path = dir.join(page);
        let source = fs::read_to_string(&path).map_err(|e| format!("{page}: {e}"))?;
        for found in words(page, &source)?.chars().filter(|c| (!c.is_control() && !c.is_whitespace()) || *c == '\u{202f}') {
            if !seen.insert(found) {
                continue;
            }
            let code = u32::from(found);
            let Some(face) = held.iter().find(|face| !within(face.ranges, code)) else { continue };
            if !within(outside, code) {
                return Err(format!(
                    "{page}: `{found}` (U+{code:04X}) is not in the subset {}, and not on the list of characters that no subset draws: \
                     add it to the subsets or to the list (docs/website.md, \"Fonts\")",
                    face.name
                ));
            }
        }
    }
    Ok(())
}

/// The faces of `faces` that the site holds. A file of a face with another hash than the table's is a subset that the table does not know.
fn held<'f>(faces: &'f [Face], names: &[&String]) -> Result<Vec<&'f Face>, String> {
    let mut held = Vec::new();
    for face in faces {
        let start = format!("{HASHED_DIR}{}.", face.name);
        let files: Vec<&&String> = names.iter().filter(|name| name.starts_with(&start) && name.ends_with(".woff2")).collect();
        let listed = format!("{start}{}.woff2", face.hash);
        if files.is_empty() {
            continue;
        }
        if !files.iter().any(|file| file.as_str() == listed) {
            return Err(format!(
                "{}: not the subset that the site's check lists (`{}`, hash {}): write its characters into xtask/src/site/glyphs.rs",
                files.first().map_or("", |file| file.as_str()),
                face.name,
                face.hash
            ));
        }
        held.push(face);
    }
    Ok(held)
}

/// The text of the body of the page: what a browser draws with the site's faces. Scripts and styles are not drawn.
fn words(page: &str, source: &str) -> Result<String, String> {
    let options = ParsingOptions { allow_dtd: true, ..ParsingOptions::default() };
    let doc = Document::parse_with_options(source, options).map_err(|e| format!("{page}: {e}"))?;
    let body = doc.descendants().find(|node| node.has_tag_name("body"));
    let text = |node: &Node<'_, '_>| node.is_text() && !node.ancestors().any(|above| above.has_tag_name("script") || above.has_tag_name("style"));
    Ok(body.into_iter().flat_map(|body| body.descendants().filter(text)).filter_map(|node| node.text()).collect())
}

fn within(ranges: &[(u32, u32)], code: u32) -> bool {
    ranges.iter().any(|&(from, to)| (from..=to).contains(&code))
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/site/glyphs/tests.rs"]
mod tests;
