//! The numbers that an `.odg` gives its shapes anew.

use std::collections::HashSet;

use diacraft_doc::{Owner, Shape, ShapeList, Sheet};

use super::super::super::class::Class;
use super::super::super::meter::Stop;
use super::super::Compare;

/// The numbers of shapes that a drawing names.
#[derive(Default)]
struct Named {
    /// Those that a formula of a page or a master, or an issue of the validation, names there.
    there: HashSet<(Owner, u32)>,
    /// Those of a formula that names a page too, which may be any.
    on_any_page: HashSet<u32>,
}

/// A shape of the drawing that the file gives another number: the page or master that holds it, its number, and the file's.
pub(in super::super) type Renumbered = (Owner, u32, u32);

impl Named {
    /// Whether something names the shape `id` of `owner`.
    fn holds(&self, owner: Owner, id: u32) -> bool {
        self.there.contains(&(owner, id)) || matches!(owner, Owner::Page(_)) && self.on_any_page.contains(&id)
    }
}

impl<'d> Compare<'d, '_> {
    /// Counts the shape in hand where the file gives it another number. (A file that is spliced into numbers its shapes by their place: the number is no content there.) **So does an `.odg` that the
    /// model writer made**, which holds the number of a shape that something names, and that one alone: whether anything does is asked once, when every shape has been paired
    /// ([`Compare::numbers_named`]).
    pub(in super::super) fn count_shape_number(&mut self, before: &Shape, after: &Shape, owner: Owner) {
        if before.id == after.id || self.splice.is_some() {
            return;
        }
        let found = after.id;
        if self.odg_model {
            self.tally.renumbered.push((owner, before.id, found));
        } else {
            self.count(Class::ShapeNumbers, 1, || format!("the shape is the file's shape {found}"));
        }
    }

    /// Counts the shapes that an `.odg` of the model writer gives another number **and that something names**: a formula or an issue that says the old number, or the new one, means another shape in the
    /// file. (The connections, the comments and the links of the data sets are each compared by the shapes that were paired.) A shape that nothing names is the same shape at the same place.
    pub(in super::super) fn numbers_named(&mut self) -> Result<(), Stop> {
        let renumbered = std::mem::take(&mut self.tally.renumbered);
        if renumbered.is_empty() {
            return Ok(());
        }
        self.step(renumbered.len())?;
        let named = self.named_shapes()?;
        for (owner, id, found) in renumbered {
            if named.holds(owner, id) || named.holds(owner, found) {
                self.here(|| format!("{owner:?}, shape {id}: "));
                self.count(Class::ShapeNumbers, 1, || {
                    format!("the shape is the file's shape {found}, and a formula or an issue names one of the two")
                });
            }
        }
        Ok(())
    }

    /// The numbers that the formulas and the issues of the drawing name.
    fn named_shapes(&mut self) -> Result<Named, Stop> {
        let before = self.before;
        let mut named = Named::default();
        self.step(before.validation.issues.len())?;
        for issue in &before.validation.issues {
            if let (Some(page), Some(shape)) = (issue.page, issue.shape) {
                named.there.insert((Owner::Page(page), shape));
            }
        }
        for page in before.pages.iter() {
            self.named_in(Owner::Page(page.id), (&page.sheet, &page.shapes), &mut named)?;
        }
        for master in before.masters.iter() {
            self.named_in(Owner::Master(master.id), (&master.sheet, &master.shapes), &mut named)?;
        }
        Ok(named)
    }

    /// The numbers that the formulas of one page or master name: those of its own sheet and of each shape, down every group.
    fn named_in(&mut self, owner: Owner, (sheet, shapes): (&'d Sheet, &'d ShapeList), named: &mut Named) -> Result<(), Stop> {
        self.named_in_sheet(owner, sheet, named)?;
        let mut lists = vec![shapes];
        while let Some(list) = lists.pop() {
            for shape in list.iter() {
                self.named_in_sheet(owner, &shape.sheet, named)?;
                if !shape.children.is_empty() {
                    lists.push(&shape.children);
                }
            }
        }
        Ok(())
    }

    /// The numbers that the formulas of one sheet name. Charged before the walk: a step for each cell, and one for each sixty-four bytes of a formula.
    fn named_in_sheet(&mut self, owner: Owner, sheet: &Sheet, named: &mut Named) -> Result<(), Stop> {
        self.step(1)?;
        let of_sections =
            sheet.sections.iter().flat_map(|section| section.cells.values().chain(section.rows.iter().flat_map(|row| row.cells.values())));
        for cell in sheet.cells.values().chain(of_sections) {
            let Some(formula) = cell.formula.text() else {
                self.step(1)?;
                continue;
            };
            self.step((formula.len() >> 6).saturating_add(1))?;
            let on_any_page = names_a_page(formula);
            for id in shapes_in(formula) {
                named.there.insert((owner, id));
                if on_any_page {
                    named.on_any_page.insert(id);
                }
            }
        }
        Ok(())
    }
}

/// The numbers that end the name of a shape in a formula, each before a `!`: 5 in `Sheet.5!Width` and 7 in `'Big disc.7'!PinX`. One in a string counts too, which names nothing: it asks for a number that
/// nobody needs, and no more.
fn shapes_in(formula: &str) -> impl Iterator<Item = u32> + '_ {
    formula.match_indices('!').filter_map(|(bang, _)| {
        // (Each look back ends at the `!` before, so the looks together walk the formula once.)
        let name = formula.get(..bang)?.trim_end();
        let name = name.strip_suffix('\'').unwrap_or(name);
        let stem = name.trim_end_matches(|c: char| c.is_ascii_digit());
        if stem.ends_with('.') { name.get(stem.len()..)?.parse().ok() } else { None }
    })
}

/// Whether a formula names a page (`Pages[Site-2]!Sheet.5!Width`), so that the shape it names may stand on another one.
fn names_a_page(formula: &str) -> bool {
    crate::tally::io::formula_scanned_for_page();
    formula.as_bytes().windows(b"pages[".len()).any(|word| word.eq_ignore_ascii_case(b"pages["))
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/check/compare/shape/numbers/tests.rs"]
mod tests;
