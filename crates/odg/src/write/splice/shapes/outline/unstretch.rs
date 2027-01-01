//! **An outline that a person changed is written without the stretch of the path it takes the place of** (item 6). The new path stands in the view box as the
//! frame stretches it, so the two attributes would move its far side out, and a type that stretches, or is the frame's box by its name, would draw another outline: such a type becomes
//! `non-primitive`. Where the box of the old path was wider or higher than the view box, the text area and the glue points of the element are values of that box, and are written as the model has
//! them.

use diacraft_doc::{Row, RowKey, Section, SectionKey, Sheet, Value};

use super::super::super::super::WriteError;
use super::super::super::super::elements::frame::Editor;
use super::super::super::super::elements::geometry::num;
use super::super::super::super::elements::own::cell_number;
use super::super::super::attrs::TagEdit;
use crate::read::elements::geometry::ViewBox;
use crate::read::elements::stretch::{Stretch, is_box_type, ways_of_type};
use crate::read::values::names::Ns;

/// The type of a shape that names none (ODF 1.4 part 3 section 19.144).
const NO_TYPE: &str = "non-primitive";

/// The frame of a shape and the view box its values are written in.
#[derive(Clone, Copy)]
struct InView {
    w: f64,
    h: f64,
    vb: ViewBox,
}

impl InView {
    /// The view box's x of the place `x` across the frame, and its y of the place `y` up it.
    fn across(self, x: f64) -> String {
        num(self.vb.left + x / self.w * self.vb.width)
    }

    fn down(self, y: f64) -> String {
        num(self.vb.top + (1.0 - y / self.h) * self.vb.height)
    }

    /// `draw:text-areas` as the text block of `sheet` has it, or `None` for a block that has no numbers.
    fn text_area(self, sheet: &Sheet) -> Option<String> {
        // A cell of the block that the sheet does not hold is the frame's, and `cell_number` would count it as 0.
        let cell = |name: &str, absent: f64| sheet.cell(name).map_or(Some(absent), |_| cell_number(sheet, name));
        let (width, height) = (cell("TxtWidth", self.w)?, cell("TxtHeight", self.h)?);
        let left = cell("TxtPinX", self.w / 2.0)? - cell("TxtLocPinX", width / 2.0)?;
        let bottom = cell("TxtPinY", self.h / 2.0)? - cell("TxtLocPinY", height / 2.0)?;
        Some(format!("{} {} {} {}", self.across(left), self.down(bottom + height), self.across(left + width), self.down(bottom)))
    }

    /// `draw:glue-points` with each pair of `listed` where its `Connection` row (`IX` 4 on) is now; a pair with no row stays as the file has it.
    fn glue_points(self, points: Option<&Section>, listed: &str) -> String {
        let number = |row: &Row, name: &str| row.cells.get(name).and_then(|c| c.value.as_ref()).and_then(Value::number);
        let tokens: Vec<&str> = listed.split_ascii_whitespace().collect();
        let mut out = Vec::with_capacity(tokens.len());
        for (ix, pair) in (4_u32..).zip(tokens.chunks(2)) {
            // Not a walk over the rows: a file may list many points.
            let row = points.and_then(|section| section.row(&RowKey::Ix(ix)));
            match row.and_then(|row| number(row, "X").zip(number(row, "Y"))) {
                Some((x, y)) if pair.len() == 2 => out.extend([self.across(x), self.down(y)]),
                _ => out.extend(pair.iter().map(|t| (*t).to_owned())),
            }
        }
        out.join(" ")
    }
}

impl Editor<'_, '_> {
    /// Takes the stretch off the geometry element whose tag is `tag`, in the view box `vb`, of a shape that is now `sheet`. The attributes written are noted in `wrote`.
    pub(super) fn unstretch(
        &mut self,
        tag: &mut TagEdit<'_>,
        sheet: &Sheet,
        vb: ViewBox,
        wrote: &mut Vec<(Ns, &'static str)>,
    ) -> Result<(), WriteError> {
        let x = self.take_off(tag, "path-stretchpoint-x")?;
        let y = self.take_off(tag, "path-stretchpoint-y")?;
        let ty = tag.find(&mut self.scopes, Ns::Draw, "type", self.work).map(|at| tag.text(at));
        let of_its_name = ty.as_deref().is_some_and(|ty| ways_of_type(ty) != (false, false) || is_box_type(ty));
        if of_its_name {
            self.write(tag, Ns::Draw, "type", NO_TYPE)?;
            wrote.push((Ns::Draw, "type"));
        }
        let (Some(w), Some(h)) = (cell_number(sheet, "Width"), cell_number(sheet, "Height")) else { return Ok(()) };
        let stretch = Stretch::of(x.as_deref(), y.as_deref(), ty.as_deref(), (w, h));
        let moved = [stretch.factor.0, stretch.factor.1].iter().any(|factor| factor.is_some_and(|k| k > 1.0));
        if !moved || w <= 0.0 || h <= 0.0 {
            return Ok(());
        }
        let frame = InView { w, h, vb };
        if tag.find(&mut self.scopes, Ns::Draw, "text-areas", self.work).is_some()
            && let Some(text) = frame.text_area(sheet)
        {
            self.write(tag, Ns::Draw, "text-areas", &text)?;
            wrote.push((Ns::Draw, "text-areas"));
        }
        if let Some(listed) = tag.find(&mut self.scopes, Ns::Draw, "glue-points", self.work).map(|at| tag.text(at)) {
            self.work.charge_steps(listed.len())?;
            let points = sheet.section(&SectionKey::new("Connection", None)).map(|section| &**section);
            self.write(tag, Ns::Draw, "glue-points", &frame.glue_points(points, &listed))?;
            wrote.push((Ns::Draw, "glue-points"));
        }
        Ok(())
    }

    /// Removes the attribute `local` of `draw` from the tag, and gives what it said.
    fn take_off(&mut self, tag: &mut TagEdit<'_>, local: &str) -> Result<Option<String>, WriteError> {
        let Some(at) = tag.find(&mut self.scopes, Ns::Draw, local, self.work) else { return Ok(None) };
        let text = tag.text(at);
        self.work.charge_attribute(self.limits)?;
        tag.remove(&mut self.splicer, at)?;
        Ok(Some(text))
    }
}
