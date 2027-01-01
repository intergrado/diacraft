//! What a save does on purpose, which the check does not call a difference, each as narrow as the rule that makes it: what the file draws no part of, what a write makes of its own,
//! what it names and what it takes out, and what says nothing.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Kept, KeptStyle, Owner, Page, RawNode, Resolver, Shape, ShapeRef, ShapeType, SheetRef, Value};
use diacraft_odg::is_default_style_as_stated;

use super::super::cells::{self, Same, own_formula, same_formula};
use super::super::class::Class;
use super::super::kept;
use super::super::meter::Stop;
use super::shape::shows_words;
use super::{Compare, ELEMENT_STEPS, Place, RESOLVE_STEPS, effective, is_on, page_of_owner};
use crate::draw::{MEMBERS, PLACEABLE, UPRIGHT, flags_of, glued_on};
use crate::odgfile::gives_its_group_8;

/// The switch of the gradient of a fill and of a line, each with the pattern that draws it.
const GRADIENTS: [(&str, &str); 2] = [("FillGradientEnabled", "FillPattern"), ("LineGradientEnabled", "LinePattern")];

impl Compare<'_, '_> {
    /// The classes of a shape that a save into the file does not draw: a gradient that nothing turns on, and the look of a guide, which is a line of the editor's and is drawn
    /// in no file (the file gives it no fill and no line). A guide that holds a cell of its look is compared: what the file loses of it is told.
    pub(super) fn drawn_in_no_file(shape: &Shape) -> u32 {
        let mut classes = 0;
        if !is_on(&shape.sheet, "FillGradientEnabled") && !is_on(&shape.sheet, "LineGradientEnabled") {
            classes |= Class::Gradients.bit();
        }
        if shape.kind == ShapeType::Guide && !shape.sheet.cells.iter().any(|(name, _)| cells::class_of(None, name.as_str()) == Class::StyleContent) {
            classes |= Class::StyleContent.bit();
        }
        classes
    }

    /// The class of the gradients for a shape **whose fill or line is taken off** (its own pattern is 0, which draws nothing and leaves the gradient in the drawing), where neither the drawing nor the file
    /// shows a gradient on it: no `.odg` holds one that is not drawn.
    pub(super) fn unseen_gradient(&mut self, shape: &Shape, at: &(ShapeRef, ShapeRef)) -> Result<u32, Stop> {
        let taken_off = |pattern: &str| shape.sheet.cell(pattern).and_then(|cell| cell.value.as_ref()?.number()) == Some(0.0);
        if !self.reads_odg() || !GRADIENTS.iter().any(|(_, pattern)| taken_off(pattern)) {
            return Ok(0);
        }
        self.step(RESOLVE_STEPS.saturating_mul(8))?;
        let shown = shows_a_gradient(self.resolver_before(), &at.0) || shows_a_gradient(self.resolver_after(), &at.1);
        Ok(if shown { 0 } else { Class::Gradients.bit() })
    }

    /// Whether the cell the file holds and the drawing does not is one that the read or the write of the file makes of its own: no fill and no line on a guide of an `.odg` that holds none of
    /// its own, which the writer states.
    pub(super) fn made_by_the_file(&self, place: &Place<'_>, value: &str) -> bool {
        if place.section.is_some() {
            return false;
        }
        if self.members.says_place(place) {
            return true;
        }
        matches!(place.name, "FillPattern" | "LinePattern") && self.reads_odg() && value == "0" && self.is_guide(&place.sheets.0)
    }

    /// Whether the cell is **a mark that the reader of an `.odg` gives a group** (`odgfile::GroupMarks`): 1 for one that a connector of the file is glued to, 8 for one with a member that
    /// holds 1 or 8 (item 1), 9 for both. The drawing may hold none, where the glue or the members came from a drawing of another format: the mark says no more than they do.
    pub(super) fn marks_a_group(&mut self, place: &Place<'_>, after: &Cell) -> Result<bool, Stop> {
        let SheetRef::Shape(at) = &place.sheets.1 else { return Ok(false) };
        if place.section.is_some() || place.name != "ObjType" || !self.reads_odg() {
            return Ok(false);
        }
        let Some(mark) = after.value.as_ref().and_then(Value::number).filter(|n| [1.0, 8.0, 9.0].contains(n)).map(flags_of) else { return Ok(false) };
        let Owner::Page(page) = at.owner else { return Ok(false) };
        let Some(page) = self.after.page(page) else { return Ok(false) };
        self.step(page.connects.len())?;
        let glued = glued_on(page);
        let Some(group) = self.resolver_after().shape(at).filter(|shape| shape.kind == ShapeType::Group) else { return Ok(false) };
        let by_members = mark & MEMBERS == 0 || group.children.iter().any(|member| gives_its_group_8(member, &glued));
        Ok(by_members && (mark & PLACEABLE == 0 || glued.contains(&group.id)))
    }

    /// Whether the cell is **the turn that keeps the label of a connector upright, where no label is**, in the drawing or in the file: an `.odg` reader gives it to a connector with words, and to none whose
    /// words were deleted. A turn that says anything else is a person's or another program's, and is asked for with words and without.
    pub(super) fn turns_no_label(&self, place: &Place<'_>, before: &Cell) -> bool {
        let no_words = |shape: Option<&Arc<Shape>>| !shape.and_then(|shape| shape.text.as_deref()).is_some_and(shows_words);
        let (SheetRef::Shape(at), SheetRef::Shape(found)) = place.sheets else { return false };
        place.section.is_none()
            && place.name == "TxtAngle"
            && self.reads_odg()
            && own_formula(before).is_some_and(|formula| same_formula(formula, UPRIGHT) != Same::No)
            && no_words(self.resolver_before().shape(at))
            && no_words(self.resolver_after().shape(found))
    }

    /// Whether the cell is of a thing that nobody draws: the turn of a label that is not there ([`Compare::turns_no_label`]), or **the switch of a gradient that nothing turns on**.
    pub(super) fn draws_nothing(&self, place: &Place<'_>, before: &Cell) -> bool {
        self.turns_no_label(place, before) || self.turns_no_gradient(place)
    }

    /// The switch of a gradient on a shape that says its gradient off, as one whose gradient fill was made solid: neither the drawing nor the file shows a gradient, and no `.odg` holds the switch of one that
    /// is not drawn. A shape that says nothing of a gradient is compared as it is.
    fn turns_no_gradient(&self, place: &Place<'_>) -> bool {
        let (SheetRef::Shape(at), SheetRef::Shape(found)) = place.sheets else { return false };
        place.section.is_none()
            && place.name == "RotateGradientWithShape"
            && self.reads_odg()
            && self.resolver_before().shape(at).is_some_and(|shape| shape.sheet.cell("FillGradientEnabled").is_some())
            && !shows_a_gradient(self.resolver_before(), at)
            && !shows_a_gradient(self.resolver_after(), found)
    }

    fn is_guide(&self, sheet: &SheetRef) -> bool {
        matches!(sheet, SheetRef::Shape(at) if self.resolver_before().shape(at).is_some_and(|shape| shape.kind == ShapeType::Guide))
    }

    /// Whether a name that the drawing's shape holds is not the file's. **A group that the save named** (its data is found by a name that no other group
    /// of the page has) holds that name in the file, which is no difference; any other name is one.
    pub(super) fn name_lost(&self, before: &Shape, after: &Shape, owner: Owner) -> bool {
        let differs = |was: &Option<Arc<str>>, now: &Option<Arc<str>>| was.is_some() && was != now;
        if !differs(&before.name_u, &after.name_u) && !differs(&before.name, &after.name) {
            return false;
        }
        let given = page_of_owner(owner).and_then(|page| self.beside.2.get(&(page, before.id)));
        let names = [&after.name_u, &after.name];
        !given.is_some_and(|given| names.iter().any(|name| name.is_some()) && names.into_iter().flatten().all(|name| name == given))
    }

    /// Whether the master page that a page names is the writer's to choose: in a file the model writer made, that of a background page and of a page that has one, which need not be the one an
    /// earlier file gave the page.
    pub(super) fn master_chosen_by_background(&self, page: &Page) -> bool {
        self.odg_model && (page.background || page.back_page.is_some())
    }

    /// Whether what a page kept of its element came back: where its master page is the writer's to choose, without the element's word of that name.
    pub(super) fn page_markup_kept(&self, before: &Kept, after: &Kept, chosen: bool) -> bool {
        if chosen {
            return kept::kept_kept_except(before, after, &self.meter, |name| name == "draw:master-page-name");
        }
        self.kept_kept(before, after)
    }

    /// Whether a save into the file left `style` out of the styles the file holds beside the drawing on purpose: **a paragraph or text style that nothing named**, which the save either
    /// names for a text it writes with the same attributes or takes out, and which draws nothing either way, **a master page** that a page of the drawing named and no page of the
    /// file names, which is taken out, and one that the file holds as the master page of a background page ([`Compare::taken_over`]).
    pub(super) fn style_left_on_purpose(&mut self, style: &KeptStyle) -> Result<bool, Stop> {
        if self.splice.is_some() && matches!(style.family.split_once(':'), Some(("unused" | "unused-styles", "paragraph" | "text"))) {
            return Ok(true);
        }
        if !self.reads_odg() || &*style.family != "master:master-page" {
            return Ok(false);
        }
        let (before, after) = (self.before, self.after);
        self.step(before.pages.len().saturating_add(after.pages.len()))?;
        let named = |page: &Page| page.ext.get().is_some_and(|ext| ext.odf.master_page.as_ref() == Some(&style.name));
        // In a file the model writer made, only a page whose master page a background chose left the one it named on purpose.
        let left = before.pages.iter().any(|page| named(page) && (self.splice.is_some() || self.master_chosen_by_background(page)));
        Ok((left && !after.pages.iter().any(|page| named(page))) || self.taken_over(style)?)
    }

    /// Whether `style` is the default graphic style of an `.odg`, and one of `found`, those of the file of its name, is it **with no more than what a save into a file of an older program states in
    /// it**: the generator said so before, and the save writes its own over that. Anything else that is not as it was is a difference.
    pub(super) fn states_an_older_look(&mut self, style: &KeptStyle, found: &[&KeptStyle]) -> Result<bool, Stop> {
        if !self.reads_odg() || &*style.family != "common:graphic" {
            return Ok(false);
        }
        self.step(found.len().saturating_mul(ELEMENT_STEPS))?;
        Ok(found.iter().any(|found| is_default_style_as_stated(&style.element, &found.element)))
    }

    /// Whether `style`, a master page that the drawing keeps whole since it holds no shape, is in the file as the master page of a background page: a save gave that page its name, and the page holds
    /// all that it held (every attribute but its names and its page layout, which a page says for itself, and every child element).
    fn taken_over(&mut self, style: &KeptStyle) -> Result<bool, Stop> {
        let after = self.after;
        self.step(after.pages.len())?;
        let held = &style.element;
        let said_by_the_page =
            |name: &str| matches!(name, "style:name" | "style:display-name" | "style:page-layout-name") || name.starts_with("xmlns");
        for page in after.pages.iter().filter(|page| page.background) {
            let Some(odf) = page.ext.get().map(|ext| &ext.odf).filter(|odf| odf.master_page.as_ref() == Some(&style.name)) else { continue };
            self.step(held.children.len().saturating_add(1).saturating_mul(odf.kept.kept.len().saturating_add(1)).saturating_mul(ELEMENT_STEPS))?;
            let attrs_held = kept::attrs_kept_except(&held.attrs, &odf.master_page_attrs, &self.meter, said_by_the_page);
            let mut children = held.children.iter().filter(|node| matches!(node, RawNode::Element(_)));
            if attrs_held && children.all(|wanted| odf.kept.kept.iter().any(|placed| placed.node == *wanted)) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether the elements of the document that no field reads came back. Where they are not the file's as they are, the Snap & Glue words are compared as words and the rest as
    /// elements: **a list of snap angles that holds none says nothing**, and no writer gives it again.
    pub(super) fn document_elements_kept(&self) -> bool {
        let (before, after) = (self.before, self.after);
        if self.nodes_kept(&before.passthrough, &after.passthrough) {
            return true;
        }
        let (wanted, found) = (before.snap_words(), after.snap_words());
        let lost = |was: &Option<Arc<str>>, now: &Option<Arc<str>>| was.is_some() && was != now;
        let words_lost = lost(&wanted.glue, &found.glue)
            || lost(&wanted.snap, &found.snap)
            || lost(&wanted.extensions, &found.extensions)
            || lost(&wanted.dynamic_grid, &found.dynamic_grid)
            || !wanted.angles.is_empty() && wanted.angles != found.angles;
        !words_lost && self.nodes_kept(&before.passthrough_but_snap_words(), &after.passthrough_but_snap_words())
    }
}

/// Whether the shape at `at` shows a gradient, of its fill or of its line, by its own cells and those of the sheets above it.
fn shows_a_gradient(resolver: &Resolver<'_>, at: &ShapeRef) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    let zero = |value: &str| value.trim().eq_ignore_ascii_case("false") || value.trim().parse::<f64>().is_ok_and(|number| number == 0.0);
    let set = |name: &str| effective(resolver, &sheet, &CellAddr::at(None, None, name)).value.is_some_and(|value| !zero(value));
    GRADIENTS.iter().any(|(switch, pattern)| set(switch) && set(pattern))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/check/compare/on_purpose/tests.rs"]
mod tests;
