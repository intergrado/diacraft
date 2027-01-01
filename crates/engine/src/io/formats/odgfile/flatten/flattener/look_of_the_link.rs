//! **The look that a shape takes from the `Theme` style** ([`Flattener::look_of_the_link`]). The copy keeps its link to that style, so that the shape follows the theme when the file is opened again. No
//! attribute says what the cells of the style come to (`THEMEVAL()`), so the style is empty in the markup. The copy therefore holds the value of each, as an inherited cell (`F="Inh"`), and the writer is
//! told which they are ([`StyleLook`]): the markup says them for other programs, and DiaCraft's data says that the shape holds none of them.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellName, FormulaSlot, Links, MAX_SHAPE_DEPTH, Shape, ShapeList, ShapeRef, Sheet, SheetRef, Source, Text, Value, root_face,
};
use diacraft_odg::{StyleLook, StyleLooks};

use super::super::empty_groups::{is_kept_in_an_entry, shows_its_masters_shapes};
use super::super::work::Look;
use super::empty_cells::holds_no_value;
use super::text_of_styles::{RowsAs, takes_the_themes};
use super::{ARROW_CELLS, Flattener, Work, is_style_cell};

/// The sections whose rows format a text.
const TEXT_SECTIONS: [&str; 4] = ["Character", "Paragraph", "Tabs", "Field"];

/// What the copies of a save hold for the markup alone, and what the next save is given in their place.
#[derive(Clone, Debug, Default)]
pub(crate) struct Looks {
    /// The look that each copy holds, by the `ID` of the page and of the shape.
    said: StyleLooks,
    /// The copies of the shapes of the top level that hold one, by the same, each with the shape without it.
    plain: HashMap<(u32, u32), (Arc<Shape>, Arc<Shape>)>,
    /// The links of the shapes whose copies are on the `Theme` style and that have not the three links to it themselves ([`Flattener::on_the_theme`]), by the same.
    linked: HashMap<(u32, u32), Links>,
}

impl Looks {
    /// What the writer is told ([`diacraft_odg::WriteOptions::style_looks`]).
    pub(crate) fn said(&self) -> StyleLooks {
        Arc::clone(&self.said)
    }

    /// Notes that `copy`, a shape of the page `page`, is `plain` with a look.
    pub(in super::super) fn note_plain(&mut self, page: u32, copy: &Arc<Shape>, plain: &Arc<Shape>) {
        if !Arc::ptr_eq(copy, plain) {
            self.plain.insert((page, copy.id), (Arc::clone(copy), Arc::clone(plain)));
        }
    }

    /// Notes for the shape `to` of the page `page` the look that `theirs` holds for the shape `of` of that page.
    pub(super) fn note_as(&mut self, page: u32, (theirs, of): (&Looks, u32), to: u32) {
        if let Some(look) = theirs.said.get(&(page, of)) {
            Arc::make_mut(&mut self.said).insert((page, to), look.clone());
        }
    }

    /// The shape that the next save is given in the place of `shape`, one of the page `page` as the writer holds it: without the look, for a copy that holds one.
    pub(crate) fn plain_of(&self, page: u32, shape: &Arc<Shape>) -> Option<Arc<Shape>> {
        let (copy, plain) = self.plain.get(&(page, shape.id))?;
        // (The writer holds a group under the name of the file, and a copy without its markers: another shape than the one it was given.)
        Some(if Arc::ptr_eq(copy, shape) { Arc::clone(plain) } else { self.without_the_look(shape, page) })
    }

    /// The copy `flat` of a group that nothing changed since the last save, without the looks of its members, which the writer is not told of either.
    pub(in super::super) fn left_out_of(&mut self, page: u32, flat: &Arc<Shape>) -> Arc<Shape> {
        let plain = self.without_the_look(flat, page);
        if !Arc::ptr_eq(&plain, flat) {
            let said = Arc::make_mut(&mut self.said);
            let mut shapes = vec![flat];
            while let Some(shape) = shapes.pop() {
                said.remove(&(page, shape.id));
                shapes.extend(shape.children.iter());
            }
        }
        plain
    }

    /// The copy `flat` of a shape of the page `page` without the look it holds for the markup alone.
    pub(in super::super) fn without_the_look(&self, flat: &Arc<Shape>, page: u32) -> Arc<Shape> {
        let look = self.said.get(&(page, flat.id));
        let links = self.linked.get(&(page, flat.id)).filter(|links| **links != flat.sheet.links);
        let members: Option<Vec<Arc<Shape>>> =
            flat.has_members().then(|| flat.children.iter().map(|member| self.without_the_look(member, page)).collect());
        let members = members.filter(|members| members.iter().zip(flat.children.iter()).any(|(new, old)| !Arc::ptr_eq(new, old)));
        if look.is_none() && members.is_none() && links.is_none() {
            return Arc::clone(flat);
        }
        let mut plain = Shape::clone(flat);
        if let Some(links) = links {
            Arc::make_mut(&mut plain.sheet).links = *links;
        }
        if let Some(look) = look {
            let sheet = Arc::make_mut(&mut plain.sheet);
            for name in &look.cells {
                sheet.cells.remove(name);
            }
            for (name, own) in &look.themed {
                sheet.cells.insert(name.clone(), own.clone());
            }
            if let Some(own) = &look.text {
                // (Each section of the shape's own stands where it stood.)
                sheet.sections.retain_mut(|section| {
                    let held = own.iter().find(|held| held.name == section.name && held.ix == section.ix);
                    if let Some(held) = held {
                        *section = Arc::clone(held);
                    }
                    held.is_some() || !TEXT_SECTIONS.contains(&section.name.as_str())
                });
            }
        }
        if let Some(members) = members {
            plain.children = ShapeList::from_vec(members);
        }
        Arc::new(plain)
    }
}

impl Flattener<'_, '_, '_> {
    /// **A shape read from an `.odg` that follows the theme through its master is written on the `Theme` style** ([`Flattener::carried_link`]), as one of a stencil is that no file holds: it has no link of its
    /// own for a family that its master's shape has one for, and a save from the model alone takes the shape as it is. The members of a group the same way. `None` where there is no such shape.
    pub(in super::super) fn on_the_theme(&self, shape: &Arc<Shape>, at: &ShapeRef, work: &mut Work) -> Result<Option<Arc<Shape>>, String> {
        work.tick(1)?;
        let mut copy: Option<Shape> = None;
        let members = shape.children.iter().enumerate().filter(|_| at.path.len() < MAX_SHAPE_DEPTH);
        for (place, member) in members {
            let member_at = at.child(u32::try_from(place).map_err(|_| "a group has too many members".to_owned())?);
            let Some(new) = self.on_the_theme(member, &member_at, work)? else { continue };
            if copy.is_none() {
                work.charge(0, (shape.children.len() as u64).saturating_mul(8).saturating_add(size_of::<Shape>() as u64))?;
            }
            if let Some(slot) = copy.get_or_insert_with(|| Shape::clone(shape)).children.get_mut(place) {
                *slot = new;
            }
        }
        let own = shape.sheet.links;
        let is_an_instance = shape.master.is_some() || shape.master_shape.is_some();
        let link = self.carried_link(shape, at).filter(|_| is_an_instance);
        let links = Links { line: link, fill: link, text: link };
        if link.is_some() && links != own {
            let price = work.price(shape);
            work.charge(price, price)?;
            copy.get_or_insert_with(|| Shape::clone(shape)).counted_sheet().sheet.links = links;
            work.looks.linked.insert((self.page, shape.id), own);
        }
        Ok(copy.map(Arc::new))
    }

    /// Gives `sheet`, the copy's of `shape`, what other programs are to show of the theme: all that the shape has from the `Theme` style where the copy keeps its link to it (`carried`), and else what the
    /// themed cells of its own text show.
    pub(super) fn look_in_the_markup(
        &self,
        shape: &Shape,
        at: &SheetRef,
        carried: Option<u32>,
        (one_d, text): (bool, Option<&Text>),
        sheet: &mut Sheet,
        work: &mut Work,
    ) -> Result<(), String> {
        if carried.is_some() {
            return self.look_of_the_link(shape, at, (one_d, text), sheet, work);
        }
        if self.themed_page {
            self.themed_words(shape.id, at, text, sheet, work)?;
        }
        Ok(())
    }

    /// **The word for the theme's value in a cell of the text `text` is written as what it shows**, in a shape that follows the theme through a style sheet of its own as well (`Normal`, based on `Theme`): `sheet` holds
    /// the value, as an inherited cell, and the writer is told the rows as they were. Whether there was such a cell.
    fn themed_words(&self, id: u32, at: &SheetRef, text: Option<&Text>, sheet: &mut Sheet, work: &mut Work) -> Result<bool, String> {
        let Some(text) = text.filter(|_| work.look == Look::Said) else { return Ok(false) };
        work.tick((text.parts.len() as u64).saturating_add(sheet.sections.len() as u64))?;
        let own: Vec<_> = sheet.sections.iter().filter(|section| TEXT_SECTIONS.contains(&section.name.as_str())).cloned().collect();
        let given = self.show_themed_cells(at, text, sheet, work)?;
        if given {
            let look = StyleLook { words_alone: true, text: Some(own), ..StyleLook::default() };
            Arc::make_mut(&mut work.looks.said).insert((self.page, id), look);
        }
        Ok(given)
    }

    /// **On a page with no theme too**: the style is empty in the markup, so another program would draw the shape by its own defaults, not as DiaCraft draws it there.
    ///
    /// Gives `sheet`, the copy's of `shape`, each cell of the fill, the line, the place of the text and the rows of `text` that the style gives and the copy does not hold, with the value the shape shows.
    pub(super) fn look_of_the_link(
        &self,
        shape: &Shape,
        at: &SheetRef,
        (one_d, text): (bool, Option<&Text>),
        sheet: &mut Sheet,
        work: &mut Work,
    ) -> Result<(), String> {
        if work.look == Look::LeftOut {
            return Ok(());
        }
        let mut look = Sheet::default();
        self.style_cells(at, None, one_d, [false; 2], &mut look, work)?;
        self.second_color(at, &mut look, work)?;
        let mut shown = StyleLook::default();
        for (name, cell) in look.cells {
            // Whether the fill is a gradient is said with the gradient itself (`super::super::effects`).
            if name.as_str() == "FillGradientEnabled" {
                continue;
            }
            // (A quick style gives a line the word for the theme's value: the copy holds what it shows, and the shape goes on holding the word.)
            match sheet.cells.get(&name) {
                None => shown.cells.push(name.clone()),
                Some(own) if holds_no_value(own) => shown.themed.push((name.clone(), own.clone())),
                Some(_) => continue,
            }
            sheet.cells.insert(name, Cell { formula: FormulaSlot::Inherit, ..cell });
        }
        self.sizes_of_the_ends(at, one_d, sheet, &mut shown, work)?;
        self.given_by_the_style(shape, at, sheet, &mut shown, work)?;
        let own: Vec<_> = sheet.sections.iter().filter(|section| TEXT_SECTIONS.contains(&section.name.as_str())).cloned().collect();
        let rows = if text.is_some() && self.page_held.holds(shape) { RowsAs::WrittenAgain } else { RowsAs::Inherited };
        self.text_rows_of_styles(at, text, rows, sheet, work)?;
        if !self.themed_page
            && let Some(text) = text
            && root_face::ours(self.look.res.document())
        {
            self.say_the_face(at, text, sheet, work)?;
        }
        let now = sheet.sections.iter().filter(|section| TEXT_SECTIONS.contains(&section.name.as_str()));
        if !now.eq(own.iter()) {
            shown.text = Some(own);
        }
        if shown != StyleLook::default() {
            Arc::make_mut(&mut work.looks.said).insert((self.page, shape.id), shown);
        }
        Ok(())
    }

    /// Gives `sheet`, the copy's of `shape`, each cell of its own look that holds no value of its own (the word for the theme's value, or a cell emptied in the ShapeSheet),
    /// with the value the shape shows, and notes the shape's own cell in `shown`. Whether there was one.
    fn look_of_lost_cells(
        &self,
        shape: &Shape,
        at: &SheetRef,
        one_d: bool,
        sheet: &mut Sheet,
        shown: &mut StyleLook,
        work: &mut Work,
    ) -> Result<bool, String> {
        let mut look = Sheet::default();
        self.style_cells(at, None, one_d, [false; 2], &mut look, work)?;
        let mut given = false;
        let mut handled: Vec<CellName> = Vec::new();
        for (name, cell) in look.cells {
            if name.as_str() == "FillGradientEnabled" {
                continue;
            }
            let Some(own) = shape.sheet.cells.get(&name) else { continue };
            if !holds_no_value(own) {
                continue;
            }
            shown.themed.push((name.clone(), own.clone()));
            handled.push(name.clone());
            sheet.cells.insert(name, Cell { formula: FormulaSlot::Inherit, ..cell });
            given = true;
        }
        if one_d {
            for (arrow, size) in ARROW_CELLS {
                for name in [arrow, size] {
                    if handled.iter().any(|seen| seen.as_str() == name) {
                        continue;
                    }
                    let Some(own) = shape.sheet.cells.get(name) else { continue };
                    if !holds_no_value(own) {
                        continue;
                    }
                    let Some(cell) = self.number(at, name, work)? else { continue };
                    shown.themed.push((CellName::new(name), own.clone()));
                    handled.push(CellName::new(name));
                    sheet.cells.insert(CellName::new(name), Cell { formula: FormulaSlot::Inherit, ..cell });
                    given = true;
                }
            }
        }
        Ok(given)
    }

    /// The size of each line end that `sheet` draws and gives no size: what the style says, or 2 (medium), which the marker is written in.
    fn sizes_of_the_ends(&self, at: &SheetRef, one_d: bool, sheet: &mut Sheet, shown: &mut StyleLook, work: &mut Work) -> Result<(), String> {
        for (arrow, size) in ARROW_CELLS.into_iter().filter(|_| one_d) {
            let drawn = sheet.cells.get(arrow).and_then(|cell| cell.value.as_ref()).and_then(Value::number).is_some_and(|n| n != 0.0);
            if !drawn || sheet.cells.contains_key(size) {
                continue;
            }
            let value = self.number(at, size, work)?.and_then(|cell| cell.value).or_else(|| Value::from_number(2.0));
            if let Some(value) = value {
                shown.cells.push(CellName::new(size));
                sheet.cells.insert(CellName::new(size), Cell { formula: FormulaSlot::Inherit, ..Cell::constant(value) });
            }
        }
        Ok(())
    }

    /// Notes in `shown` each cell of `sheet` that the copy was given as a constant and that the shape has from the style: the corners and the shadow.
    fn given_by_the_style(&self, shape: &Shape, at: &SheetRef, sheet: &Sheet, shown: &mut StyleLook, work: &mut Work) -> Result<(), String> {
        for (name, cell) in &sheet.cells {
            if cell.formula != FormulaSlot::Absent || shape.sheet.cells.contains_key(name) {
                continue;
            }
            work.tick(1)?;
            let found = self.look.res.resolve(at, &CellAddr::direct(name.as_str()));
            if found.is_some_and(|found| matches!(found.formula.source, Source::Style { .. }) && matches!(found.value.source, Source::Style { .. })) {
                shown.cells.push(name.clone());
            }
        }
        Ok(())
    }

    /// **A shape of the file, or its members, with the look its theme gives it now**: the theme of the drawing or of the page is another than when the file was read or saved, or the whole file is written
    /// from the model. `None` when nothing of it follows the `Theme` style.
    pub(in super::super) fn with_the_look(&self, shape: &Arc<Shape>, at: &ShapeRef, work: &mut Work) -> Result<Option<Arc<Shape>>, String> {
        work.tick(1)?;
        if shape.has_members() {
            if at.path.len() >= MAX_SHAPE_DEPTH {
                return Ok(None);
            }
            let mut copy: Option<Shape> = None;
            for (place, member) in shape.children.iter().enumerate() {
                let member_at = at.child(u32::try_from(place).map_err(|_| "a group has too many members".to_owned())?);
                let Some(new) = self.with_the_look(member, &member_at, work)? else { continue };
                if copy.is_none() {
                    work.charge(0, (shape.children.len() as u64).saturating_mul(8).saturating_add(size_of::<Shape>() as u64))?;
                }
                if let Some(slot) = copy.get_or_insert_with(|| Shape::clone(shape)).children.get_mut(place) {
                    *slot = new;
                }
            }
            return Ok(copy.map(Arc::new));
        }
        if work.look == Look::LeftOut || shape.del {
            return Ok(None);
        }
        // The element of a group says no look, with members of its own or with none.
        if is_kept_in_an_entry(shape, self.page_held) || (!work.flat_file && shows_its_masters_shapes(shape, at, self.look)) {
            return Ok(None);
        }
        let on = SheetRef::Shape(at.clone());
        let one_d = self.look.res.resolve(&on, &CellAddr::direct("BeginX")).is_some_and(|found| found.value.cell.is_some());
        if self.carried_link(shape, at).is_none() {
            let rows =
                shape.sheet.sections.iter().filter(|section| TEXT_SECTIONS.contains(&section.name.as_str())).flat_map(|section| section.rows.iter());
            let themed_rows = rows.flat_map(|row| row.cells.values()).any(takes_the_themes);
            let lost = shape.sheet.cells.iter().any(|(name, cell)| is_style_cell(name.as_str()) && holds_no_value(cell));
            if !themed_rows && !lost {
                return Ok(None);
            }
            let price = work.price(shape);
            work.charge(price, price)?;
            let mut sheet = Sheet::clone(&shape.sheet);
            let mut shown = StyleLook::default();
            let cells = self.look_of_lost_cells(shape, &on, one_d, &mut sheet, &mut shown, work)?;
            let mut words = false;
            if themed_rows
                && work.look == Look::Said
                && let Some(text) = shape.text.as_deref()
            {
                work.tick((text.parts.len() as u64).saturating_add(sheet.sections.len() as u64))?;
                let own: Vec<_> = sheet.sections.iter().filter(|section| TEXT_SECTIONS.contains(&section.name.as_str())).cloned().collect();
                if self.show_themed_cells(&on, text, &mut sheet, work)? {
                    shown.text = Some(own);
                    words = true;
                }
            }
            if !cells && !words {
                return Ok(None);
            }
            shown.words_alone = shown.cells.is_empty() && shown.themed.is_empty();
            Arc::make_mut(&mut work.looks.said).insert((self.page, shape.id), shown);
            return Ok(Some(Arc::new(Shape { sheet: Arc::new(sheet), ..Shape::clone(shape) })));
        }
        let price = work.price(shape);
        work.charge(price, price)?;
        let mut sheet = Sheet::clone(&shape.sheet);
        self.style_look(&on, shape, self.theme, &mut sheet, work)?;
        // A shadow and a line end that the markup has from the theme before go with it.
        let ends = ARROW_CELLS.into_iter().filter(|_| one_d).map(|(arrow, _)| arrow);
        for name in std::iter::once("ShdwPattern").chain(ends) {
            if !sheet.cells.contains_key(name)
                && self.num(&on, name, work)? == 0.0
                && let Some(none) = Value::from_number(0.0)
            {
                sheet.cells.insert(CellName::new(name), Cell::constant(none));
            }
        }
        self.look_of_the_link(shape, &on, (one_d, shape.text.as_deref()), &mut sheet, work)?;
        let Some(look) = work.looks.said.get(&(self.page, shape.id)) else { return Ok(None) };
        // (Corners that a master rounds are the master's, and the data of the file says so.)
        sheet.cells.retain(|name, _| shape.sheet.cells.contains_key(name) || look.cells.contains(name));
        Ok(Some(Arc::new(Shape { sheet: Arc::new(sheet), ..Shape::clone(shape) })))
    }
}
