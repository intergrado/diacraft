//! The fingerprints of the native outputs a shape's markup has, for tier 3: what the reader compares the
//! fingerprints the shape's own style carries with (`ext::tier3::judge`).
//!
//! They are made **once for a shape and only for what its fingerprints ask** (`ext::tier3::Needs`): the outline from the shape's element and its geometry
//! element, the text from the text the reader just read natively, the name from the `draw:name` it took, and each cell from the sheet the markup gave, all before
//! tier 2 is put over them. Every byte an outline's fingerprint reads is charged to the document's budget before it is read, and every element looked at is an
//! item.

use diacraft_container::xml::El;
use diacraft_doc::{Cell, Shape, Sheet};

use crate::error::OdgError;
use crate::ext::fingerprint::{
    Fp, Outline, OutlineFp, OutlineKind, cell_fp, format_fp, is_grid_cell, is_shadow_cell, name_fp, other_marker_fp, outline_parts, picture_fp,
    plain_format_fp, plain_of, shadow_fp, text_fp,
};
use crate::ext::tier3::{MarkupCell, Natives, Needs};
use crate::read::Reader;
use crate::read::kept::stamps::charge;
use crate::read::styling::props::Out;
use crate::read::values::names::{Names, Ns};

/// The natives `needs` asks of the shape `el`, whose outline (if it has one) is of `kind`.
pub(in crate::read) fn natives<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    el: &'t El,
    kind: Option<OutlineKind>,
    (shape, sheet, local): (&Shape, &Sheet, &Out),
    needs: &Needs,
) -> Result<Natives, OdgError> {
    let mut out = Natives::default();
    if needs.outline
        && let Some(kind) = kind
    {
        out.outline = outline_of(r, names, el, kind)?;
    }
    if needs.text {
        let plain = shape.text.as_deref().map(plain_of).unwrap_or_default();
        r.take_model_bytes(plain.len())?;
        out.text = Some(text_fp(&plain));
    }
    if needs.format {
        // The formatting of the text as the markup says it: the rows the markup gave, before tier 2 is put over them. A part walked is an item.
        let mut steps = 0u64;
        out.format = Some(match shape.text.as_deref() {
            Some(text) => format_fp(text, sheet, &mut steps, &mut r.ext.formats),
            None => plain_format_fp(0),
        });
        let hashed = r.ext.formats.take_hashed();
        charge(r, hashed)?;
        let held = r.ext.formats.take_held();
        r.holds_for_later(held);
        r.take_items(usize::try_from(steps).unwrap_or(usize::MAX))?;
    }
    if needs.foreign {
        // The picture the markup shows: its length and its first eight bytes (the foreign data of the shape sits beside it).
        out.foreign = Some(picture_fp(shape.foreign.as_deref().and_then(|f| f.picture.as_deref()).map(|p| &p.bytes[..])));
    }
    if needs.name {
        out.name = Some(name_fp(shape.name_u.as_deref()));
    }
    for name in &needs.cells {
        r.take_items(1)?;
        out.cells.insert(name.clone(), said_of(name, sheet, local));
    }
    Ok(out)
}

/// What the markup says of the cell `name`: `sheet` is what it gave the shape of its own, and `local` what the shape's style says.
fn said_of(name: &str, sheet: &Sheet, local: &Out) -> MarkupCell<Fp> {
    // The shadow's items are judged by the shadow the markup says, not each by one attribute: by what the shape's own style says, and by what is left of it without the values that a style above it says as well.
    if is_shadow_cell(name) {
        let left = shadow_fp(name, sheet);
        let own = local.said.shadow.as_ref().map_or(left, |shadow| shadow_fp(name, shadow));
        return MarkupCell::new(own, left, true, own);
    }
    let shown = local.said.cells.iter().find(|(said, _)| *said == name).map(|(_, cell)| cell);
    let is_own = local.said.own.contains(&name);
    // Judged by what the whole chain of the style says, whatever the shape takes from its links.
    if is_grid_cell(name) {
        return MarkupCell::whole(cell_fp(name, shown), is_own);
    }
    // A line end whose marker is not DiaCraft's own holds the stand-in 4, as DiaCraft's own number 4 does: they are told apart by the marker.
    let fp = |other_ends: &[&str], cell: Option<&Cell>| if other_ends.contains(&name) { other_marker_fp(name) } else { cell_fp(name, cell) };
    let left = fp(&local.other_ends, sheet.cells.get(name));
    MarkupCell::new(fp(&local.said.other_ends, shown), left, is_own, cell_fp(name, None))
}

/// The fingerprint of the outline of the element `el`: a custom shape's geometry element, a path's `svg:d`, a polygon's or polyline's `draw:points`. `None` when
/// a custom shape has no geometry element.
pub(in crate::read) fn outline_of<'t>(r: &mut Reader, names: &mut Names<'t>, el: &'t El, kind: OutlineKind) -> Result<Option<OutlineFp>, OdgError> {
    match kind {
        OutlineKind::Path | OutlineKind::Points => {
            let attrs = names.attrs(el);
            let mut o = Outline::new(kind);
            o.path = if kind == OutlineKind::Path { attrs.peek(Ns::Svg, "d") } else { attrs.peek(Ns::Draw, "points") };
            o.view_box = attrs.peek(Ns::Svg, "viewBox");
            r.take_model_bytes(o.bytes())?;
            Ok(Some(outline_parts(&o)))
        }
        OutlineKind::Custom => {
            let mut found = None;
            for child in el.elements() {
                r.take_items(1)?;
                let mark = names.enter(child);
                let is = names.is(child, Ns::Draw, "enhanced-geometry");
                names.leave(mark);
                if is {
                    found = Some(child);
                    break;
                }
            }
            let Some(eg) = found else { return Ok(None) };
            let mark = names.enter(eg);
            let made = custom_outline(r, names, eg);
            names.leave(mark);
            made
        }
    }
}

/// The outline of a `draw:enhanced-geometry` element, `names` being in its scope.
fn custom_outline<'t>(r: &mut Reader, names: &mut Names<'t>, eg: &'t El) -> Result<Option<OutlineFp>, OdgError> {
    let attrs = names.attrs(eg);
    let mut o = Outline::new(OutlineKind::Custom);
    o.path = attrs.peek(Ns::Draw, "enhanced-path");
    o.view_box = attrs.peek(Ns::Svg, "viewBox");
    o.shape_type = attrs.peek(Ns::Draw, "type");
    o.modifiers = attrs.peek(Ns::Draw, "modifiers");
    for child in eg.elements() {
        r.take_items(1)?;
        let mark = names.enter(child);
        match names.element(child) {
            (Ns::Draw, "equation") => {
                let a = names.attrs(child);
                o.equations.push((a.peek(Ns::Draw, "name").unwrap_or_default(), a.peek(Ns::Draw, "formula").unwrap_or_default()));
            }
            (Ns::Draw, "handle") => {
                let a = names.attrs(child);
                r.take_items(a.len())?;
                o.handles.push(a.iter().map(|x| (x.local, x.value)).collect());
            }
            _ => {}
        }
        names.leave(mark);
    }
    r.take_model_bytes(o.bytes())?;
    Ok(Some(outline_parts(&o)))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/kept/outputs/tests.rs"]
mod tests;
