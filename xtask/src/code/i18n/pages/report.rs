//! What `cargo xtask i18n report` says of the help and of the website: the topics and the pages that are new, the pieces that have no row, the rows that have no
//! piece and the pieces whose English changed, with the old translation. It informs and never fails.

use std::path::Path;

use super::Site;
use super::entries::{self, Area, COMMON};
use super::held::Held;
use super::order::Order;
use crate::code::i18n::extract::escape;
use crate::pages::help::translated::language::Language;
use crate::pages::help::translated::pieces::{self, Piece, Row};

/// The report of the languages that take part: those that have the help translated, the website published or a catalog of either.
pub fn text(root: &Path, site: &Site<'_>) -> Result<String, String> {
    let languages: Vec<(Language, bool, bool)> = Language::all(root)?
        .into_iter()
        .map(|language| {
            let folder = |area| root.join(entries::folder(area)).join(&language.code).is_dir();
            let help = language.help || folder(Area::Help);
            let published = language.published || folder(Area::Site);
            (language, help, published)
        })
        .filter(|(_, help, published)| *help || *published)
        .collect();
    if languages.is_empty() {
        return Ok(String::new());
    }
    let pages = site()?;
    let entries = entries::all(root, site)?;
    let order = Order::new(root, &entries, &pages)?;
    let mut out = String::new();
    for (language, help, published) in &languages {
        let mut lines = Vec::new();
        if *help {
            area(root, &language.code, Area::Help, &order, &mut lines)?;
        }
        if *published {
            area(root, &language.code, Area::Site, &order, &mut lines)?;
        }
        out.push_str(&format!("{}: the help and the website, {} lines\n", language.code, lines.len()));
        for line in lines {
            out.push_str(&format!("  {line}\n"));
        }
    }
    Ok(out)
}

/// The lines of one area of a language.
fn area(root: &Path, code: &str, area: Area, order: &Order<'_>, out: &mut Vec<String>) -> Result<(), String> {
    let mut held = Held::new(root, code);
    let shared: Vec<Row> = if area == Area::Site { held.rows(area, COMMON)?.to_vec() } else { Vec::new() };
    let what = if area == Area::Help { "topic" } else { "page" };
    for name in order.names(area) {
        let written = entries::text(root, code, area, name)?.is_some();
        let rows = held.rows(area, name)?;
        let pieces: Vec<Piece> = order
            .pieces(area, name)
            .into_iter()
            .filter(|piece| has(rows, piece) || (asked(order, area, name, piece) && !has(&shared, piece)))
            .collect();
        if !written {
            if !pieces.is_empty() {
                out.push(format!("new {what} {name}: {} pieces lack", pieces.len()));
            }
            continue;
        }
        let differences = pieces::differences(&pieces, rows);
        for (piece, row) in &differences.changed {
            let (old, new, translation) = (escape(&row.english), escape(&piece.english), escape(&row.translation));
            out.push(format!("{name}: changed: \"{old}\", now \"{new}\"; old translation: \"{translation}\""));
        }
        for piece in &differences.new {
            out.push(format!("{name}: lacks \"{}\"", escape(&piece.english)));
        }
        for row in &differences.stale {
            out.push(format!("{name}: no piece for \"{}\"", escape(&row.english)));
        }
    }
    Ok(())
}

/// Whether a catalog is where the piece's row is asked for: a piece of a topic that is not only names, or a piece of the website that a release wants there.
fn asked(order: &Order<'_>, area: Area, name: &str, piece: &Piece) -> bool {
    order.wanted(area, name, piece) && !order.is_names(area, name, piece)
}

fn has(rows: &[Row], piece: &Piece) -> bool {
    rows.iter().any(|row| row.context == piece.context && row.english == piece.english)
}
