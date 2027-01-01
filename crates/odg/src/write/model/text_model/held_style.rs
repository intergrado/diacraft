//! The phases of writing a held paragraph or run style under the name the file gave it.

use std::borrow::Cow;

use diacraft_doc::{CellAddr, HeldStyleValue, Row, RowKey, Sheet, SheetRef, TextGroup, stamp_text_group};
use diacraft_fonts::script::FontSlot;

use super::{Ctx, Facts, Remainder};
use crate::read::values::names::Ns;
use crate::scripts;
use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::markup::scan::Fam;
use crate::write::paragraphs::runs::{Props, names_no_face};
use crate::write::paragraphs::tab_stops::Stop;
use crate::write::styling::stylemap::{Op, Val};

/// What a paragraph of a shape's text shows where neither its style nor the shape's says an alignment or a line spacing: whether it is the left and the single line, which the reader gives it.
#[derive(Clone, Copy)]
pub(super) struct TextDefaults {
    left: bool,
    single: bool,
}

impl Editor<'_, '_> {
    /// The style of `family` the file called `name`, asked for again with a `content` other than the one it was made with: **a style of its own that says what the file's said**, the text properties among
    /// it, under a name the save gives it, and made once for each content. The remainder is the file's style's, which `name` finds.
    ///
    /// **A content that says nothing is no style**, as it is when it is the first the name is asked for with ([`Editor::held_style`]): a paragraph whose cells and held values write
    /// nothing, because the graphic style of its shape gives every property the file's style stated, and whose style holds nothing no cell reads either, is written with no style, and not with an
    /// automatic style whose properties element has no attribute. A style that holds something no cell reads is still made, with just that. The content is looked at before a name is taken for it,
    /// and a style that [`Editor::make_named_style`] finds nothing to write for after all (what its values state is under a prefix the writer does not spell) is no style either.
    pub(super) fn held_variant(
        &mut self,
        (family, name): (Fam, &str),
        content: &str,
        ops: &[Op],
        values: &[&HeldStyleValue],
        stops: &[Stop],
    ) -> Result<Option<String>, WriteError> {
        let key = (family, name.to_owned(), content.to_owned());
        if let Some(made) = self.texts.held_variants.get(&key) {
            return Ok(made.clone());
        }
        let mut kept: Option<Remainder> = None;
        let mut nothing = false;
        if ops.is_empty() && stops.is_empty() && values.iter().all(|v| v.attrs.is_empty()) {
            let found = self.text_remainder(family, name, &[], &[])?;
            nothing = found.is_empty();
            kept = Some(found);
        }
        let made = if nothing {
            None
        } else {
            let fresh = self.book.as_mut().ok_or(WriteError::Mismatch("a text style without the styles of the part"))?.names.next(family);
            self.make_named_style(family, (&fresh, name), ops, values, kept, stops)?.then_some(fresh)
        };
        self.texts.held_variants.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the styles of a part", max: 0 })?;
        self.texts.held_variants.insert(key, made.clone());
        Ok(made)
    }

    /// What the style says: the same name asked for again with the same content is the style made, and with another content a style of its own. **The faces are the ones the style is written with**,
    /// not the faces the paragraph's own text is in: two paragraphs of one style, one whose text is on the row of the style's text properties and one whose text is all in
    /// spans, write the same names while the part declares the faces the style names, and are one style.
    pub(super) fn style_faces(&mut self, values: &[&HeldStyleValue]) -> Result<String, WriteError> {
        Ok(format!("{:?}", self.written_faces(values)?))
    }

    /// **A run's style is told by the attributes it is written with, and not by the way each reached it**: a run whose row is the first of its text (row 0, the cells that differ
    /// from the shape's) and one whose row is a later one (every cell its chain resolves) say the same style by other routes, a value that says none of a group the later row holds a cell of
    /// among them. A style asked for by name with the other of the two was taken for another content, and its second use was rewritten from the cells alone, which lost what the file's style
    /// stated that no cell reads (the sizes and weights of the Asian and complex scripts). A paragraph's style is told the same way: a value with no attribute writes nothing, so a paragraph on row 0,
    /// which has none, and a later one of the same style, whose row says the left that the style does not, are of one style.
    pub(super) fn style_base(&mut self, paragraph: bool, ops: &[Op], values: &[&HeldStyleValue]) -> Result<String, WriteError> {
        if paragraph {
            Ok(format!(
                "{}#{:?}",
                self.ops_key(ops)?,
                values
                    .iter()
                    .filter(|v| !v.attrs.is_empty())
                    .map(|v| v.attrs.iter().map(|(k, t)| format!("{k}={t}")).collect::<Vec<_>>())
                    .collect::<Vec<_>>()
            ))
        } else {
            self.written_set_key(ops, values)
        }
    }

    /// A style whose cells and held values say nothing still says what its remainder holds: the attributes of the kept style that no cell reads.
    pub(super) fn held_style_remainder(
        &mut self,
        family: Fam,
        name: &str,
        ops: &[Op],
        values: &[&HeldStyleValue],
    ) -> Result<Option<Remainder>, WriteError> {
        if ops.is_empty() && values.iter().all(|v| v.attrs.is_empty()) {
            let kept = self.text_remainder(family, name, &[], &[])?;
            return Ok(Some(kept));
        }
        Ok(None)
    }

    /// Whether the style of the paragraph states by itself every attribute that `row` writes for `slot` (`props`), so that the text on that row needs no style of its own where the package does not hold
    /// the parent of the paragraph's: looked at once for each row of a style.
    pub(super) fn says_all(&mut self, cx: &Ctx<'_, '_>, facts: &mut Facts, (row, slot): (u32, FontSlot), props: &Props) -> Result<bool, WriteError> {
        let Some(style) = cx.held.map(|held| &held.para.style) else { return Ok(false) };
        let key = (row, slot, style.name.clone());
        if let Some(said) = facts.said.get(&key) {
            return Ok(*said);
        }
        let stated = || style.held.iter().filter(|value| !value.group.is_paragraph()).flat_map(|value| value.attrs.iter());
        let written = props.ops.len().saturating_add(props.faces.len());
        self.work.charge_steps(style.held.iter().map(|value| value.attrs.len()).fold(1, usize::saturating_add).saturating_mul(written))?;
        let states = |prefix: &str, local: &str| stated().any(|(name, _)| name.split_once(':') == Some((prefix, local)));
        let said = props.faces.iter().all(|(local, _)| states("style", local))
            && props.ops.iter().filter(|op| op.val != Val::Remove).all(|op| match op.ns {
                // What a style leaves unsaid of another script type is as the file has it.
                Ns::Style if scripts::first_of(op.ns, op.local).is_some_and(|first| states("fo", first)) => true,
                Ns::Fo => states("fo", op.local),
                Ns::Style => states("style", op.local),
                _ => false,
            });
        facts.said.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the styles of a part", max: 0 })?;
        facts.said.insert(key, said);
        Ok(said)
    }

    /// Whether the text on `row` names no face where the style that its paragraph keeps names one, which would show, as no attribute says "none". A style with a parent is taken to name one, since the
    /// parent may.
    pub(super) fn keeps_a_face_over(&mut self, cx: &Ctx<'_, '_>, row: Option<&Row>) -> Result<bool, WriteError> {
        let Some(style) = cx.held.filter(|held| held.row_holds).map(|held| &held.para.style) else { return Ok(false) };
        let Some(name) = style.name.as_deref().filter(|_| row.is_some_and(names_no_face)) else { return Ok(false) };
        self.work.charge_steps(style.held.len().saturating_add(1))?;
        let is_a_face = |group: TextGroup| matches!(group, TextGroup::Font | TextGroup::AsianFont | TextGroup::ComplexScriptFont);
        if self.commons.contains(name) || style.held.iter().any(|value| is_a_face(value.group) && !value.attrs.is_empty()) {
            return Ok(true);
        }
        Ok(self.kept_text_style(Fam::Paragraph, name)?.is_some_and(|kept| kept.parent().is_some()))
    }

    /// Whether the style sheet of a shape's text, of the shape's own `sheet`, says the left alignment and the single line: those of a paragraph for which neither its style nor the shape's states another.
    pub(super) fn text_defaults(&mut self, sheet: &Sheet) -> Result<TextDefaults, WriteError> {
        self.work.charge_steps(1)?;
        let at = SheetRef::Style(sheet.links.text.unwrap_or(0));
        let said = |name: &str| {
            let found = self.resolver.resolve(&at, &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), name));
            found.and_then(|found| found.value.cell?.value.as_ref()?.number())
        };
        Ok(TextDefaults { left: said("HorzAlign") == Some(0.0), single: said("SpLine") == Some(-1.0) })
    }

    /// What the paragraph style `name` of the file stated (`held`), for a shape whose text shows `shown`. In a shape whose style sheet says another alignment or line spacing by now, **a paragraph that
    /// stays at the left, or at a single line, says so**: a style with no parent that stated none of one is not left to what the shape gives.
    pub(super) fn stated_by<'a>(
        &mut self,
        name: &str,
        held: &'a [HeldStyleValue],
        shown: TextDefaults,
    ) -> Result<Cow<'a, [HeldStyleValue]>, WriteError> {
        let none = |value: &HeldStyleValue| {
            let lost = (value.group == TextGroup::HorzAlign && !shown.left) || (value.group == TextGroup::SpLine && !shown.single);
            value.attrs.is_empty() && lost
        };
        if !held.iter().any(none) || self.kept_text_style(Fam::Paragraph, name)?.is_some_and(|kept| kept.parent().is_some()) {
            return Ok(Cow::Borrowed(held));
        }
        Ok(Cow::Owned(held.iter().filter(|value| !none(value)).cloned().collect()))
    }
}

/// What the file's style stated, as the values that still hold and the groups they say the whole of (the cells' attributes for those are not written). **A style whose parent the package does not
/// hold** (`orphan`) no longer says what it said: a group the style stated none of was the parent's, and one it stated a part of was the parent's for the rest, so the cells say both. The text
/// properties a paragraph style stated stand, as its text that is on their row is written with a style of its own where the row says more ([`Editor::says_all`]).
pub(super) fn statement<'a>(family: Fam, row: &Row, held: &'a [HeldStyleValue], orphan: bool) -> (Vec<&'a HeldStyleValue>, Vec<&'static str>) {
    let mut values = held_values(family, row, held);
    if orphan {
        let own_text = |v: &HeldStyleValue| family == Fam::Paragraph && !v.group.is_paragraph();
        values.retain(|v| own_text(v) || !states_whole(v));
        return (values, Vec::new());
    }
    let mut whole = whole_groups(&values);
    whole_run_languages(family, &mut whole);
    (values, whole)
}

/// The held values whose stamps still hold: a row the sheet does not hold stamps as an empty one, as the reader's values were.
fn held_values<'a>(family: Fam, row: &Row, held: &'a [HeldStyleValue]) -> Vec<&'a HeldStyleValue> {
    let paragraph = family == Fam::Paragraph;
    held.iter()
        .filter(|v| {
            // The text properties of a paragraph style stand while the paragraph does: they are written as they were, and the stamp they carry tells the text that is on their row.
            if paragraph && !v.group.is_paragraph() {
                return true;
            }
            v.group.is_paragraph() == paragraph && v.stamp == Some(stamp_text_group(row, v.group))
        })
        .collect()
}

/// Whether a held value is the whole statement of its group on a run's style (the attributes the cells write for the group are then not written): the groups a style states differently than the
/// cells say, `Size` (the row holds one always), `Style` (one number for five attributes), `Color` and `FontScale`, and **any value with no attribute**, which says the style stated none of
/// its group (`read/kept/spelled.rs`). The other values of 0.2 add attributes the cells have no place for.
fn states_whole(value: &HeldStyleValue) -> bool {
    matches!(value.group, TextGroup::Size | TextGroup::Style | TextGroup::Color | TextGroup::FontScale) || value.attrs.is_empty()
}

/// The groups whose whole statement a value is: the attributes the cells write for them are not written (a face of such a group is not declared either).
fn whole_groups(values: &[&HeldStyleValue]) -> Vec<&'static str> {
    values.iter().filter(|v| states_whole(v)).map(|v| v.group.id()).collect()
}

/// **A run whose row is as the file's span was read says the language the file stated, as it stated it**: its `LangID` came from the style's triplets, or through the chain
/// from a style it names, and the style's own attributes (the kept remainder) are what the file said. Written from the cell they would add a language the style never stated, to every
/// span of a drawing whose shape style or default style states one. A run whose row changed is no run of this function: it is written from its cells.
fn whole_run_languages(family: Fam, whole: &mut Vec<&'static str>) {
    if family == Fam::Text {
        whole.extend(["LangLatin", "LangAsian", "LangComplex"]);
    }
}

/// A run that stated no underline is not given one that says "none": the cells of the row hold no `DblUnderline`, and the file's style would read back with it.
pub(super) fn drop_unstated_underline(ops: &mut Vec<Op>, row: &Row) {
    if !row.cells.contains_key("DblUnderline") {
        ops.retain(|o| !(o.local == "text-underline-style" && matches!(&o.val, Val::Text(t) if t == "none")));
    }
}
