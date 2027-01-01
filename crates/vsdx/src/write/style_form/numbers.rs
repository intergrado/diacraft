//! The number that each style of a drawing has in its file.

use std::collections::{HashMap, HashSet, VecDeque};

use diacraft_doc::{Document, Style, StyleNumbers};

/// The numbers given so far.
struct Given<'d> {
    /// Each style of the drawing, with its number once it has one.
    styles: Vec<(&'d Style, Option<u32>)>,
    taken: HashSet<u32>,
}

/// What a style is told by in another state of the drawing: its `NameU` and its `Name`.
type Names<'d> = (Option<&'d str>, Option<&'d str>);

impl<'d> Given<'d> {
    /// The root alone has its number.
    fn to(doc: &'d Document) -> Given<'d> {
        Given { styles: doc.styles.iter().map(|style| (&**style, (style.id == 0).then_some(0))).collect(), taken: HashSet::from([0]) }
    }

    /// Gives each style that has none the number that `wanted` says, told the numbers taken, where no other style has it.
    fn give(&mut self, mut wanted: impl FnMut(&'d Style, &HashSet<u32>) -> Option<u32>) {
        for (style, number) in &mut self.styles {
            if number.is_none()
                && let Some(id) = wanted(style, &self.taken)
                && self.taken.insert(id)
            {
                *number = Some(id);
            }
        }
    }
}

/// The numbers of the styles of `doc`, by their places, none under 5 but where the number belongs to the style's name. `None` when no number is left.
///
/// **A style that the file `base` holds already keeps the number it has there**, whatever was added to the drawing or taken from it since: it is found by its names, and one that was given another name
/// takes a number of the file's that no style of the drawing asks for. So a drawing whose own numbers are an older DiaCraft's is written with the same new ones at each save, and a page that no edit
/// touched is written as it was. A style that the file does not hold keeps its own number where it may and no other has it, and is numbered as a new one otherwise.
pub(super) fn in_the_file<'d>(doc: &'d Document, base: Option<&'d Document>) -> Option<Vec<u32>> {
    let filed: Vec<&'d Style> = base.map(|base| base.styles.iter().map(|style| &**style).collect()).unwrap_or_default();
    let filed: Vec<&'d Style> = filed.into_iter().filter(|style| style.id != 0 && !StyleNumbers::is_anothers(style)).collect();
    let mut given = Given::to(doc);
    // Those with the number and the names of a style of the file, then those with the names alone.
    let same: HashSet<(u32, Names<'d>)> = filed.iter().map(|style| (style.id, names(style))).collect();
    given.give(|style, _| same.contains(&(style.id, names(style))).then_some(style.id));
    let mut named: HashMap<Names<'d>, VecDeque<u32>> = HashMap::new();
    for style in &filed {
        named.entry(names(style)).or_default().push_back(style.id);
    }
    given.give(|style, taken| {
        let held = named.get_mut(&names(style))?;
        std::iter::from_fn(|| held.pop_front()).find(|id| !taken.contains(id))
    });
    // Those that were given another name since.
    let mut left = filed.iter().map(|style| style.id).filter(|id| !StyleNumbers::is_of_a_name(*id));
    given.give(|style, taken| {
        let renamed = StyleNumbers::is_anothers(style) && !StyleNumbers::has_its_own(style);
        if renamed { left.find(|id| !taken.contains(id)) } else { None }
    });
    given.give(|style, _| (!StyleNumbers::is_anothers(style)).then_some(style.id));
    let mut next = StyleNumbers::beside(given.taken);
    given.styles.iter().map(|(style, number)| number.or_else(|| next.take(style.name_u.as_deref(), style.name.as_deref()))).collect()
}

fn names(style: &Style) -> Names<'_> {
    (style.name_u.as_deref(), style.name.as_deref())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/vsdx/src/write/style_form/numbers/tests.rs"]
mod tests;
