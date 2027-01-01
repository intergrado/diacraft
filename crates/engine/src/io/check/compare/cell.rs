//! The phases of a cell's comparison.

use diacraft_doc::{Cell, CellAddr, FormulaSlot, RowKey, SheetRef, ValueKind, root_face, root_text};

use super::super::cells::{
    CLOSE, Same, class_of, default_formula, drawn_default, is_default, is_drawn_default, kind_of, number_of, own_formula, same_formula,
};
use super::super::class::Class;
use super::super::meter::Stop;
use super::glue::GluedEnd;
use super::place::Place;
use super::whole_rows::{Side, number_of_row};
use super::{Compare, RESOLVE_STEPS, cut, effective, is_the_colour_held, near_text, numbers_in};

impl Compare<'_, '_> {
    /// **A glued end's formula is the glue's**: the reader of each format makes `BeginX`, `BeginY`, `EndX` and `EndY` of a glued end from the glue (`PAR(PNT(..))`), so
    /// they are no formulas of the person's, and a file that keeps the glue gives them back in its reader's form. The connection is judged as one ([`Compare::connections`], in its
    /// class), and its cells' formulas are not counted again. **In an `.odg` that is so for the glue's own formulas alone** ([`GluedEnd::makes`](super::glue::GluedEnd::makes)): one of the pin of the shape is the drawing's.
    pub(super) fn compare_formulas(&mut self, place: &Place<'_>, before: &Cell, after: Option<&Cell>, differs: bool) -> Result<(), Stop> {
        let glued = self.glued_end(place);
        let by_glue = |formula: &str| glued.is_some_and(|end| end.makes(formula));
        if before.formula == FormulaSlot::Inherit {
            return self.formula_of_the_master(place);
        }
        if let Some(wanted) = own_formula(before).filter(|wanted| !by_glue(wanted)) {
            let local = after.and_then(own_formula);
            let verdict = match local {
                Some(found) if self.reads_odg() && same_formula(wanted, found) == Same::No && near_text(wanted, found) => Same::InAnotherForm,
                Some(found) => same_formula(wanted, found),
                None => {
                    self.step(RESOLVE_STEPS)?;
                    let given = effective(self.resolver_after(), &place.sheets.1, &CellAddr::at(place.section, place.row, place.name));
                    match given.formula {
                        Some(found) => same_formula(wanted, found),
                        // A cell the file does not hold reads its default formula: the drawing's that is that formula comes back as it.
                        None if after.is_none() && self.reads_default_formula(place, before) => Same::InAnotherForm,
                        // A formula that is a colour of fixed numbers and no more, whose colour the file holds, is no loss in an `.odg`, on a splice and on a save from the model alike.
                        None if self.reads_odg() && is_the_colour_held(place, before, given.value) => Same::Exactly,
                        None => Same::No,
                    }
                }
            };
            match verdict {
                Same::Exactly => {}
                Same::InAnotherForm => self.tally.as_values = true,
                Same::No if self.turns_no_label(place, before) => {}
                // The outline and the connection points of a turned or flipped shape are written as the values their formulas work out to: when the values come back, nothing is lost (an `.odg`).
                Same::No
                    if !differs
                        && ((self.pose_here && matches!(place.section.map(|(name, _)| name), Some("Geometry" | "Connection")))
                            || (self.group_here && place.section.is_none() && matches!(place.name, "LocPinX" | "LocPinY"))) => {}
                Same::No => {
                    self.count(Class::Formulas, 1, || {
                        format!("the formula of {:?}.{} is lost: {}", place.section.map(|(name, _)| cut(name)), cut(place.name), cut(wanted))
                    });
                }
            }
        }
        Ok(())
    }

    /// Whether the drawing's cell `before` holds the formula a cell of its place reads when no sheet holds it ([`default_formula`]: the text block's cells), so that a file that holds no
    /// such cell gives the shape the same formula and the value it works out to.
    pub(super) fn reads_default_formula(&self, place: &Place<'_>, before: &Cell) -> bool {
        let Some(default) = default_formula(place.section.map(|(name, _)| name), place.name) else { return false };
        own_formula(before).is_some_and(|wanted| same_formula(wanted, default) != Same::No)
    }

    /// The glued end that the cell at `place` is of.
    pub(super) fn glued_end(&self, place: &Place<'_>) -> Option<GluedEnd> {
        let [begin, end] = self.glued_here;
        match (place.section, place.name) {
            (None, "BeginX" | "BeginY") => begin,
            (None, "EndX" | "EndY") => end,
            _ => None,
        }
    }

    /// A cell the file holds and the drawing holds none of: the value the drawing gives it where it is (the sheets above it) against the file's, and the formula a master gives it
    /// ([`Compare::formula_of_the_master`]). Only what is not the same counts.
    pub(super) fn cell_added(&mut self, place: &Place<'_>, after: &Cell) -> Result<Option<Class>, Stop> {
        self.step(1)?;
        // A page with no such cell does what the file's cell says.
        if let Some(found) = after.value.as_ref()
            && self.says_what_a_page_without_it_does(place, found.text())?
        {
            return Ok(None);
        }
        // A cell of the reader's or the writer's own making, which no drawing states.
        if after.value.as_ref().is_some_and(|found| self.made_by_the_file(place, found.text())) || self.marks_a_group(place, after)? {
            return Ok(None);
        }
        self.formula_of_the_master(place)?;
        let Some(found) = after.value.as_ref() else { return Ok(None) };
        if place.name == "LangID"
            && matches!(place.section, Some(("Character", _)))
            && self.is_language_of_the_letters(&place.sheets.0, number_of_row(place.row), found.text())
        {
            return Ok(None);
        }
        let section = place.section.map(|(name, _)| name);
        let kind = kind_of(section, place.name, after);
        self.step(RESOLVE_STEPS)?;
        let given = effective(self.resolver_before(), &place.sheets.0, &CellAddr::at(place.section, place.row, place.name));
        let verdict = match given.value {
            Some(wanted) => self.same(kind, wanted, found.text())?,
            // **The drawing held nothing for the cell**, not even from a style sheet or its master: it was drawn with what nothing gives a cell of
            // its kind (the number 0, black, nothing), and a file that writes that is the same; **one that writes anything else draws the shape
            // otherwise, and is a difference** (the comparison goes both ways: a gradient's angle that a reader adds is named).
            // What the shape is drawn with when nothing gives the cell (a line end's size, 2), written on it.
            None if is_drawn_default(section, place.name, found.text()) => Same::InAnotherForm,
            None if drawn_default(section, place.name).is_none() && is_default(kind, found.text()) => Same::Exactly,
            // What a writer states for the root of a drawing of DiaCraft's own where nothing says, which it hands back without.
            None if self.states_the_root(place, found.text()) => Same::Exactly,
            None if self.is_a_written_length(place, after)? => Same::Exactly,
            // What a row past the first of a text says to state every cell.
            None if self.is_of_a_whole_row(place, kind, found.text())? => Same::Exactly,
            None => Same::No,
        };
        let verdict = self.persons_text_added(verdict, place, after)?;
        Ok(match verdict {
            // A value the sheets above gave the shape in the drawing, written on the shape in the file, is a value the file holds.
            Same::Exactly => {
                // The local pin a VSDX save gives a grouped instance is the master's and still inherited: nothing is written as a value in place of what the drawing holds.
                self.tally.as_values |= given.value.is_some() && !self.is_a_written_pin(place, after);
                None
            }
            Same::InAnotherForm => {
                self.tally.as_values = true;
                None
            }
            Same::No => {
                let class = class_of(place.section.map(|(name, _)| name), place.name);
                self.say(class, || {
                    format!(
                        "the file adds {:?}.{} = {:?}, which the drawing gives as {:?}",
                        place.section.map(|(name, _)| cut(name)),
                        cut(place.name),
                        cut(found.text()),
                        given.value.map(cut)
                    )
                });
                Some(class)
            }
        })
    }

    /// Whether the cell at `place`, which the file holds as `text` and the drawing not at all, says what the drawing's page does with none: that it does not grow by itself,
    /// or the paper of its size and the way that paper is held, which a format that names no paper gives the page when it is read.
    fn says_what_a_page_without_it_does(&mut self, place: &Place<'_>, text: &str) -> Result<bool, Stop> {
        if place.section.is_some() || !matches!(place.sheets.0, SheetRef::Page(_)) {
            return Ok(false);
        }
        match place.name {
            "DrawingResizeType" => return Ok(text.trim() == "2"),
            "PaperKind" | "PrintPageOrientation" => {}
            _ => return Ok(false),
        }
        self.step(RESOLVE_STEPS)?;
        let number = |name: &str| {
            effective(self.resolver_before(), &place.sheets.0, &CellAddr::direct(name)).value.and_then(|value| value.trim().parse::<f64>().ok())
        };
        let ratio =
            number("PageScale").zip(number("DrawingScale")).filter(|(_, drawing)| *drawing > 0.0).map_or(1.0, |(paper, drawing)| paper / drawing);
        let Some((width, height)) = number("PageWidth").zip(number("PageHeight")) else { return Ok(false) };
        let (across, down) = (width * ratio, height * ratio);
        let wanted = if place.name == "PaperKind" {
            diacraft_doc::paper::kind_of_size(across, down)
        } else {
            Some(diacraft_doc::paper::way_of_size(across, down))
        };
        Ok(wanted.is_some_and(|wanted| text.trim().parse() == Ok(wanted)))
    }

    /// Whether the cell that the file adds to a row of a text says what the letters are drawn with in the drawing, which gives them nothing there ([`Compare::is_stated_to_be_whole`]).
    fn is_of_a_whole_row(&self, place: &Place<'_>, kind: ValueKind, value: &str) -> Result<bool, Stop> {
        let Some((section, _)) = place.section else { return Ok(false) };
        Ok(!self.reads_odg() && self.is_stated_to_be_whole(Side::Drawing, (section, number_of_row(place.row)), (place.name, kind), value)?)
    }

    /// Whether the cell the file holds and the drawing does not is **what a writer states for the root style of a drawing of DiaCraft's own where nothing says**: the value the renderer assumes
    /// (`diacraft_doc::root_text`), so that the file draws as the drawing does, or a face and a language (`diacraft_doc::root_face`), so that the reference application draws the words in a face. The writer
    /// states it in the file and hands the drawing back as it was, and a later save into that file reads it. A root that came from another program's file is the file's own, and a cell it gains is a difference.
    fn states_the_root(&self, place: &Place<'_>, value: &str) -> bool {
        if !matches!(place.sheets.0, SheetRef::Style(0)) {
            return false;
        }
        let section = place.section.map(|(name, _)| name);
        let text = root_text::CELLS.iter().any(|cell| {
            let in_row_zero = match cell.section {
                Some(_) => matches!(place.row, Some(RowKey::Ix(0))),
                None => place.row.is_none(),
            };
            cell.name == place.name && cell.section == section && in_row_zero && cell.value == value
        });
        if text && *self.own_root.get_or_init(|| root_text::rows_are_ours_to_state(self.before)) {
            return true;
        }
        !self.reads_odg() && on_the_face_row(place) && root_face::states(place.name, value) && root_face::ours(self.before)
    }

    /// Whether the root's cell of the drawing, `before`, and the file's, `found` (`None`: the file reads without it), draw alike: a face that is the default one or none, which a writer states and a
    /// reader takes out, or the language of a drawing that states none.
    pub(super) fn reads_the_root_alike(&self, place: &Place<'_>, before: &str, found: Option<&str>) -> bool {
        !self.reads_odg() && on_the_face_row(place) && root_face::ours(self.before) && root_face::reads_alike(self.before, place.name, before, found)
    }

    /// Whether `after` is a local pin that a VSDX file holds as inherited (`Inh`) for a reader that works no formulas out.
    fn is_a_written_pin(&self, place: &Place<'_>, after: &Cell) -> bool {
        !self.reads_odg() && place.section.is_none() && matches!(place.name, "LocPinX" | "LocPinY") && after.formula == FormulaSlot::Inherit
    }

    /// Whether `after` is a length of a text block that a VSDX file holds where the drawing holds a part of the block (`diacraft_vsdx`'s `pages/text_blocks.rs`): the formula the drawing reads for
    /// the cell (or its master's, inherited), with the value that gives in the file.
    fn is_a_written_length(&mut self, place: &Place<'_>, after: &Cell) -> Result<bool, Stop> {
        if self.reads_odg() || !place.name.starts_with("Txt") {
            return Ok(false);
        }
        let Some(printed) = default_formula(place.section.map(|(name, _)| name), place.name) else { return Ok(false) };
        let same = after.formula == FormulaSlot::Inherit || own_formula(after).is_some_and(|formula| same_formula(formula, printed) != Same::No);
        // Each is a share of one size: `Width*0.5`.
        let Some((size, share)) = printed.split_once('*').filter(|_| same) else { return Ok(false) };
        self.step(RESOLVE_STEPS)?;
        let size = effective(self.resolver_after(), &place.sheets.1, &CellAddr::direct(size)).value.and_then(number_of);
        let found = after.value.as_ref().and_then(|value| number_of(value.text()));
        Ok(matches!((size, share.parse::<f64>(), found), (Some(size), Ok(share), Some(found)) if (size * share - found).abs() <= CLOSE))
    }

    /// A unit that came back another way is the same value in another form. An `.odg` package keeps the unit of a length, so
    /// what is still found there is the unit of an angle or of another cell that is no length, of a page's or a style sheet's length in a flat `.fodg`, and of a
    /// unit a list of `units` left out by its bounds.
    pub(super) fn unit_in_another_form(&mut self, before: &Cell, after: Option<&Cell>) {
        if let (Some(unit), Some(found)) = (before.unit.as_deref(), after.and_then(|c| c.unit.as_deref()))
            && !unit.eq_ignore_ascii_case(found)
        {
            self.tally.as_values = true;
        }
    }

    /// What the cell holds that no field reads (an attribute of its own, a node inside it) is kept data.
    pub(super) fn kept_cell_data(&mut self, place: &Place<'_>, before: &Cell, after: Option<&Cell>) {
        if let Some(found) = after
            && (!self.attrs_kept(&before.raw, &found.raw))
        {
            self.count(Class::KeptData, 1, || {
                format!("the attributes of the cell {:?}.{}", place.section.map(|(name, _)| cut(name)), cut(place.name))
            });
        }
    }
}

/// Whether `place` is a cell of row 0 of the `Character` section of the root style: where the face and language cells are.
fn on_the_face_row(place: &Place<'_>) -> bool {
    matches!(place.sheets.0, SheetRef::Style(0))
        && place.section.is_some_and(|(name, _)| name == "Character")
        && matches!(place.row, Some(RowKey::Ix(0)))
}

/// **The last knot of a cubic with no inner knot is a scale**: a `NURBSTo` of degree 3 whose listed knots are 0 draws the one Bezier curve of its points whatever its last
/// knot is, and an `.odg` gives back 1 where the router wrote the length it measured.
pub(super) fn same_single_cubic(wanted: &str, found: &str) -> bool {
    let (Some((a, xs)), Some((b, ys))) = (numbers_in(wanted), numbers_in(found)) else { return false };
    // The last knot, the degree, the two types, then each of the two points listed with its knot and weight.
    let single = |numbers: &[f64]| matches!(numbers, [last, 3.0, _, _, _, _, 0.0, _, _, _, 0.0, _] if *last > 0.0);
    a == b && a.starts_with("NURBS(") && single(&xs) && single(&ys) && xs.iter().zip(&ys).skip(1).all(|(x, y)| (x - y).abs() <= 4e-4)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/check/compare/cell/tests.rs"]
mod tests;
