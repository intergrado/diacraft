//! The style of a shape written as a new element: the attributes that draw what the shape shows, and what a reader makes of them beside its cells.

use diacraft_doc::{CellAddr, Owner, Sheet, SheetRef};

use super::native_style::native_style_filled;
use super::{Editor, NewShape, native_style_as};
use crate::WriteError;
use crate::ext::native::Display;
use crate::ext::said_cap;
use crate::read::values::cells;
use crate::read::values::names::Ns;
use crate::write::StyleLook;
use crate::write::styling::fx::{self, Fill};
use crate::write::styling::left_out::LeftOut;
use crate::write::styling::stylemap::{CellVal, GRAPHIC, Op, StyleEdit, ops_for};
use crate::write::styling::{gradient, held, line_ends, shadow};

/// The cells of the number and the size of each line end.
const ENDS: [(&str, &str); 2] = [("BeginArrow", "BeginArrowSize"), ("EndArrow", "EndArrowSize")];

impl Editor<'_, '_> {
    /// The attributes of the style, the cells they say, and the display forms among them, for the new shape `n` whose cells are `sheet`. The shadow and the gradient are the ones the shape shows, and
    /// the cells that say another stay the shape's own in DiaCraft's data. `read`: the shape is one an `.odg` reader made.
    pub(in crate::write) fn shown_style(
        &mut self,
        n: &NewShape,
        sheet: &Sheet,
        read: bool,
    ) -> Result<(Vec<Op>, Vec<&'static str>, Display), WriteError> {
        let look = shadow::shown(&self.resolver, &n.at, sheet);
        let followed = self.followed_gradient(n, sheet, read);
        let (_, mut ops, mut names) = match followed {
            Some(fill) => native_style_filled(&look, read, fill),
            None => native_style_as(&look, &[], read, true),
        };
        held::graphic_ops_said(&n.shape, false, &mut ops, &mut names);
        line_ends::follow_the_line(&self.resolver, &SheetRef::Shape(n.at.clone()), sheet, &mut ops);
        crate::ext::native::gradient::say_solid(&mut ops, &self.resolver, &SheetRef::Shape(n.at.clone()), sheet);
        let mut ops = if read || self.work.model_path { self.in_cell_units(ops, sheet) } else { ops };
        let mut display = fx::display_of(sheet, &ops, read);
        shadow::unsay(sheet, &look, &ops, &mut names, &mut display);
        if followed.is_some() {
            gradient::unsay(sheet, &ops, &mut names, &mut display);
        }
        self.say_cap(n, (read, false, &names), &mut ops, &mut display);
        self.say_what_is_read(n, &ops, &mut names, &mut display)?;
        Ok((ops, names, display))
    }

    /// Has DiaCraft's data carry what a reader makes another thing of in `ops`, the attributes of the style of a new element as they are written: the dash and the line ends of another program are read by
    /// the weight of the line and by what the styles above say, and a value that a style of the file above the shape says as well is left out
    /// ([`LeftOut`](crate::write::styling::left_out::LeftOut)). `names` are the cells that the style says.
    pub(in crate::write) fn say_what_is_read(
        &mut self,
        n: &NewShape,
        ops: &[Op],
        names: &mut Vec<&'static str>,
        display: &mut Display,
    ) -> Result<(), WriteError> {
        self.say_dash(n, ops, names, display)?;
        self.say_ends(n, ops, names, display)?;
        let mut steps = 0;
        let place = (&self.resolver, &SheetRef::Shape(n.at.clone()));
        let left_out = self.work.left_out.cells(place, (&n.shape.sheet, self.markup_alone(n)), &mut steps);
        self.work.charge_steps(usize::try_from(steps).unwrap_or(usize::MAX))?;
        // (A cell that the attributes say another value for is carried beside them as it is.)
        let is_said_otherwise = |name: &str| display.native.iter().any(|(said, _)| *said == name);
        display.left_out = left_out.into_iter().filter(|name| names.contains(name) && !is_said_otherwise(name)).collect();
        display.other_ends = display.left_out.iter().copied().filter(|name| held::has_another_marker(&n.shape, name)).collect();
        Ok(())
    }

    /// What the new shape `n` holds for the markup alone.
    pub(super) fn markup_alone(&self, n: &NewShape) -> Option<&StyleLook> {
        let Owner::Page(page) = n.at.owner else { return None };
        self.work.style_looks.get(&(page, n.shape.id))
    }

    /// The size of each line end, carried where a reader finds another class for the width that the styles say, at the weight the line has now. It does for another program's
    /// marker, and for a marker that a style above the line's own names.
    fn say_ends(&mut self, n: &NewShape, ops: &[Op], names: &mut Vec<&'static str>, display: &mut Display) -> Result<(), WriteError> {
        let (sheet, at) = (&n.shape.sheet, SheetRef::Shape(n.at.clone()));
        let shown =
            |name: &str| sheet.cell(name).or_else(|| self.resolver.resolve(&at, &CellAddr::direct(name))?.value.cell)?.value.as_ref()?.number();
        for (end, (arrow, size)) in ENDS.into_iter().enumerate() {
            let drawn = || shown(arrow).and_then(|drawn| (1..=45_u32).find(|n| (f64::from(*n) - drawn).abs() < 0.5));
            let mut steps = 0;
            let read = self.work.dash_back.size_of_the_end(self.doc, ops, sheet.links.line.unwrap_or(0), (end, drawn), &mut steps);
            self.work.charge_steps(usize::try_from(steps).unwrap_or(usize::MAX))?;
            let Some(read) = read.map(f64::from) else { continue };
            if shown(size).is_some_and(|class| (read - class).abs() >= 0.5) {
                names.retain(|name| *name != size);
                display.native.push((size, Some(cells::plain(read))));
                // (A line that has no size of its own shows the one of its style sheet, and the data takes out the one that a reader makes.)
                if sheet.cell(size).is_none() {
                    display.adds.push(size);
                }
            }
        }
        Ok(())
    }

    /// Has DiaCraft's data carry the pattern of the dashed line of a new element where a reader makes another one of `ops`, the attributes of its style as they are written: the dash is the file's, and
    /// the line may have another weight or cap now than the one that the pattern was read with. A shape that has no pattern of its own shows the one of its style sheet, and the
    /// data takes out the one that a reader makes. `names` are the cells that the style says.
    fn say_dash(&mut self, n: &NewShape, ops: &[Op], names: &mut Vec<&'static str>, display: &mut Display) -> Result<(), WriteError> {
        let sheet = &n.shape.sheet;
        // (A reader gives a shape a pattern of its own where its own style says the stroke or the dash; the other of the two may stand in a style above.)
        if !ops.iter().any(|op| op.prop == GRAPHIC && op.ns == Ns::Draw && matches!(op.local, "stroke" | "stroke-dash")) {
            return Ok(());
        }
        let mut steps = 0;
        let read = self.work.dash_back.pattern(self.doc, ops, sheet.links.line.unwrap_or(0), &mut steps);
        self.work.charge_steps(usize::try_from(steps).unwrap_or(usize::MAX))?;
        let Some(read) = read.map(f64::from) else { return Ok(()) };
        let above = SheetRef::Style(sheet.links.line.unwrap_or(0));
        let own = sheet.cell("LinePattern");
        let held = own.or_else(|| self.resolver.resolve(&above, &CellAddr::direct("LinePattern"))?.value.cell);
        // (A pattern that comes to no number is none that a dash says.)
        let pattern = held.and_then(|cell| cell.value.as_ref()?.number());
        if pattern.is_none_or(|pattern| (read - pattern).abs() >= 0.5) {
            names.retain(|name| *name != "LinePattern");
            display.native.push(("LinePattern", Some(cells::plain(read))));
            if own.is_none() {
                display.adds.push("LinePattern");
            }
        }
        Ok(())
    }

    /// Adds the cap of a new element to `ops`, by the rule of [`said_cap`]: whether it is said, and in which place. It is said also where a style sheet gives it, since a style sheet of
    /// DiaCraft's is an empty common style in the file.
    ///
    /// The model writer says the round cap with its corner form, as it says a cap the sheet holds, so that the file read and written again is the same. A save into a file says it without: a round
    /// corner is what a file with no `draw:stroke-linejoin` draws. The cap is noted (`Display::cap_said`) for a shape that holds no `LineCap` of its own. `read`: the shape is one a reader made. `is_line`: it
    /// is written as a line. `said`: the cells that `ops` and what the file said of the shape say already.
    pub(in crate::write) fn say_cap(
        &self,
        n: &NewShape,
        (read, is_line, said): (bool, bool, &[&'static str]),
        ops: &mut Vec<Op>,
        display: &mut Display,
    ) {
        let sheet = &n.shape.sheet;
        // A shape that holds nothing draws nothing: it has no ends.
        let empty = n.shape.master.is_none() && sheet.cells.is_empty() && sheet.sections.is_empty();
        if empty || ops.iter().any(|o| o.ns == Ns::Svg && o.local == "stroke-linecap") {
            return;
        }
        let place = SheetRef::Shape(n.at.clone());
        // (The cap is said, and by no attribute, for a copy of a line or a dash whose file named none: `held::graphic_ops_said`. Under a style that names one, the flat cap is said.)
        let is_said = if said.contains(&"LineCap") {
            LeftOut::has_a_cap_above((&self.resolver, &place), sheet, &mut 0)
        } else {
            !read || said_cap::is_said_again(&n.shape, is_line, held::is_dashed(ops))
        };
        if !is_said {
            return;
        }
        let found = self.resolver.resolve(&place, &CellAddr::direct("LineCap"));
        let number = found.and_then(|f| f.value.cell?.value.as_ref()?.number()).unwrap_or(0.0);
        let cap = CellVal { text: String::new(), number: Some(number), unit: None, automatic: false };
        let Ok(mut said) = ops_for("LineCap", Some(&cap), &StyleEdit::default()) else { return };
        if !self.work.model_path {
            said.retain(|o| number != 0.0 || o.local != "stroke-linejoin");
        }
        // A corner the file's own style named is kept as it was. The cap stands before it, as in a style made anew, so that a file read and written again is the same.
        said.retain(|o| !ops.iter().any(|have| have.ns == o.ns && have.local == o.local));
        let place = ops.iter().position(|o| o.ns == Ns::Draw && o.local == "stroke-linejoin").unwrap_or(ops.len());
        ops.splice(place..place, said);
        if !sheet.cells.contains_key("LineCap") {
            display.cap_said = Some(number);
        }
    }

    /// The gradient the shape shows that its own cells do not say. A shape an `.odg` reader made has a gradient of its own only from a master, from its own switch or from a pattern of cells: any
    /// other one is the gradient of its common style, which the new element names again.
    fn followed_gradient(&self, n: &NewShape, sheet: &Sheet, read: bool) -> Option<Fill> {
        let Owner::Page(page) = n.at.owner else { return None };
        if read && n.shape.master.is_none() && !gradient::is_switched_on(sheet) && !self.has_gradient_pattern(n) {
            return None;
        }
        gradient::followed(sheet, self.work.shown.gradients.get(&(page, n.shape.id)))
    }

    /// Whether the pattern the shape has, its own or an inherited one, is one of the patterns that are gradients.
    fn has_gradient_pattern(&self, n: &NewShape) -> bool {
        let found = self.resolver.resolve(&SheetRef::Shape(n.at.clone()), &CellAddr::direct("FillPattern"));
        found.and_then(|found| found.value.cell?.value.as_ref()?.number()).is_some_and(|pattern| (25.0..=40.0).contains(&pattern))
    }
}
