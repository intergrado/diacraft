//! Whether a line whose row has changed says the same of its list still: its mark, the face and the size of it, and the place that a level gives them. The alignment, the spacing and,
//! under a level of widths, the indents of its lines are the paragraph's own, and a change of them moves the line out of no list.

use diacraft_doc::RawElement;

use super::super::super::local_of;
use super::{elements, level_number};
use crate::ext::names::BULLET_NUMBER_ATTR;
use crate::read::values::label_widths::{NO_SIZE, SYMBOL_FACE, drawn_share, mark_before, says_a_size_of_its_own};
use crate::read::values::units;
use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::paragraphs::runs::ListSpec;

/// How far two sizes may be apart and be the same.
const SAME: f64 = 1e-9;

impl Editor<'_, '_> {
    /// Whether `spec`, what the row of a line says of its list (`None` for a row with no bullet), is what the level `depth` of the list style `name` of the file says: a level of numbers, and one that shows
    /// a picture, are said by no row, so a line under it stays while its row has no bullet.
    pub(super) fn says_the_same_list(&mut self, (name, depth): (&str, usize), spec: Option<&ListSpec>) -> Result<bool, WriteError> {
        let style = match self.kept_list_style(name)? {
            Some(style) => style,
            None => match self.common_list_style(name)? {
                Some(style) => style,
                None => return Ok(false),
            },
        };
        self.work.charge_steps(style.children.len())?;
        let level = elements(style).find(|level| level_number(level) == depth);
        let bullet = level.filter(|level| local_of(&level.name) == "list-level-style-bullet");
        match (bullet, spec) {
            (None, None) => Ok(level.is_some()),
            (Some(bullet), Some(spec)) => {
                let serves = self.level_serves(style, depth, spec)?;
                let face_of = |name: &str| self.declared_face_family(name);
                Ok(match serves {
                    Some(by_widths) => has_the_mark(bullet, spec, by_widths, &face_of) && (by_widths || has_the_indents(bullet, spec)),
                    None => false,
                })
            }
            _ => Ok(false),
        }
    }
}

/// Whether `level`, of bullets, shows the mark that `spec` says in its face and its size. `by_widths`: the level places its label by widths, and one that states no size is then drawn at a share.
fn has_the_mark(level: &RawElement, spec: &ListSpec, by_widths: bool, face_of: &dyn Fn(&str) -> Option<String>) -> bool {
    let look = elements(level).find(|el| local_of(&el.name) == "text-properties");
    let said = |name: &str| look.and_then(|look| attribute(look, name));
    let size = match said("font-size").map(str::trim) {
        Some(size) => match size.strip_suffix('%').map(|share| share.trim().parse::<f64>()) {
            Some(Ok(percent)) if by_widths => drawn_share(percent).map(|share| -share),
            Some(_) => None,
            None => units::length(size).map(|length| length.inches),
        },
        None => by_widths.then_some(-NO_SIZE),
    };
    let face = match said("font-name").map(str::trim) {
        Some(name) => Some(face_of(name).map_or_else(|| name.to_owned(), |family| family.trim().trim_matches(['\'', '"']).to_owned())),
        None => said("font-family").map(|face| face.trim().trim_matches(['\'', '"']).to_owned()),
    };
    let same_size = match (size, spec.size) {
        (Some(size), Some(of_the_row)) => (size - of_the_row).abs() < SAME,
        (size, of_the_row) => size.is_none() && of_the_row.is_none(),
    };
    let mark = attribute(level, "bullet-char");
    let shows = match (spec.symbol, face.as_deref()) {
        // (A level that a reader takes for a number: at our own size, or with DiaCraft's word.)
        (true, Some(face)) => {
            face == SYMBOL_FACE
                && mark == Some(spec.bullet.as_str())
                && (!says_a_size_of_its_own(spec.size) || said(BULLET_NUMBER_ATTR) == Some("true"))
        }
        // (An older file says a mark of the table in no face.)
        (true, None) => mark.and_then(|mark| mark.chars().next()) == mark_before(&spec.bullet),
        (false, face) => mark == Some(spec.bullet.as_str()) && face == spec.font.as_deref(),
    };
    shows && same_size
}

/// Whether the label alignment of `level` states the indents of `spec`, where it states one.
fn has_the_indents(level: &RawElement, spec: &ListSpec) -> bool {
    let alignment = elements(level).filter(|el| local_of(&el.name) == "list-level-properties").flat_map(elements);
    let stated = alignment.filter(|el| local_of(&el.name) == "list-level-label-alignment").last();
    [("margin-left", spec.ind_left), ("text-indent", spec.ind_first)].into_iter().all(|(name, of_the_row)| {
        let length = stated.and_then(|el| attribute(el, name)).and_then(units::length);
        length.is_none_or(|length| (length.inches - of_the_row.unwrap_or(0.0)).abs() < SAME)
    })
}

fn attribute<'e>(el: &'e RawElement, local: &str) -> Option<&'e str> {
    el.attrs.iter().find(|(name, _)| !name.starts_with("xmlns") && local_of(name) == local).map(|(_, value)| value)
}

#[cfg(test)]
#[path = "../../../../../../../../unit-tests/crates/odg/src/write/model/text_model/new_look/copied_lists/same_list/tests.rs"]
mod tests;
