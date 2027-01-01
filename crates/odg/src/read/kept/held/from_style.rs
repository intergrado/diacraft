//! The values that a shape or a style sheet holds of the templates of its graphic style.

use diacraft_doc::{Held, RawAttrs, Sheet};

use super::{End, Value, cells_give_dash, hatch_in_part};
use crate::error::OdgError;
use crate::read::styling::styles::{Kind, OdfStyle, P, StyleSet};
use crate::read::styling::typed::{Marker, Name, Typed};
use crate::read::{Reader, cost};

/// The values a shape gets from the templates of its own automatic graphic style `graphic`: the foreign dash, the foreign markers and the widths of DiaCraft's own, and the
/// others as they are, and a hatch that the style says in part, where `kind`, what its chain fills with, is a hatch. Each is charged ([`crate::read::cost::HELD`]) before it is made; its stamp is that of `sheet`, the sheet as read.
pub(super) fn from_style(
    r: &mut Reader,
    set: &StyleSet,
    graphic: Option<usize>,
    sheet: &Sheet,
    kind: Option<&str>,
    out: &mut Vec<Held>,
) -> Result<(), OdgError> {
    let Some(style) = graphic.and_then(|g| set.get(g)) else { return Ok(()) };
    let from = out.len();
    // Whether the style itself names a dash DiaCraft wrote **and the cells give the same name back**: the pattern the dash's name says is the `LinePattern` the reader made of it (its lengths are the
    // table's), and the form its name says is the form the style's own cap draws (`LineCap` 1 is flat). That dash is regenerated from the cells, as for a new shape; any other
    // (another make's, one the drawing does not hold, and one of ours whose cells say another name: a style that names a dash and says no stroke has no pattern, a cap that is another style's)
    // is held as written.
    let regenerated = || {
        let Some(Typed::Dash(Name::Found(index))) = style.own_prop(Kind::Graphic, P::StrokeDash).map(|p| &p.typed) else { return false };
        let Some((pattern, flat)) = set.dash(*index).and_then(|d| d.own) else { return false };
        let value = |cell: &str| sheet.cell(cell).and_then(|c| c.value.as_ref());
        // (A cell that holds the word for the theme's value shows what the file was written with, which the dash says.)
        let shown = |cell: &str, said: u8| match value(cell) {
            Some(themed) if themed.is_themed() => Some(f64::from(said)),
            other => other.and_then(diacraft_doc::Value::number),
        };
        cells_give_dash((pattern, flat), shown("LinePattern", pattern), shown("LineCap", u8::from(flat)))
    };
    for template in &style.templates {
        let value = match template.value {
            Value::Dash if regenerated() => continue,
            // The stroke of a style whose dash the cells regenerate is held no more than that dash is: the cells say both. The stroke of a style that names none, or one the
            // cells cannot say, is held, and the writer then names no dash of DiaCraft's own beside it (`write::held`).
            Value::DashStroke if regenerated() => continue,
            Value::ForeignMarker(end) => match marker_of(style, end) {
                // No line end (an empty name), or no marker name of its own (a width alone): the width is held under the width's value, and the name is the cells' to write. (An
                // empty name's width and centre flag would else be lost: a style written anew would say neither and its end read the parent's width.)
                Some(Marker::Empty | Marker::Own(..)) | None => Value::OwnMarkerWidth(end),
                Some(Marker::Other(_) | Marker::Missing | Marker::Unresolved) => Value::ForeignMarker(end),
            },
            other => other,
        };
        let attrs = if let Value::OwnMarkerWidth(_) = value {
            // Only the width and the centre flag, never the name (DiaCraft's own markers are written from the cells).
            let kept: Vec<(&str, &str)> = template.attrs.iter().filter(|(name, _)| name.ends_with("-width") || name.ends_with("-center")).collect();
            if kept.is_empty() {
                continue;
            }
            r.take_items(2usize.saturating_mul(kept.len()))?;
            r.take_bytes(kept.iter().map(|(n, v)| n.len() + v.len()).fold(0usize, usize::saturating_add))?;
            RawAttrs::from_pairs(kept)
        } else {
            template.attrs.clone()
        };
        r.take_items(cost::HELD)?;
        out.push(Held { group: value.group(), stamp: value.stamp(sheet), attrs, kept: template.kept.clone() });
    }
    hatch_in_part::hold(r, style, kind, sheet, out, from)
}

/// What a style's own marker property at `end` resolved to, if it sets one.
fn marker_of(style: &OdfStyle, end: End) -> Option<Marker> {
    let p = if end == End::Begin { P::MarkerStart } else { P::MarkerEnd };
    match style.own_prop(Kind::Graphic, p).map(|prop| &prop.typed) {
        Some(Typed::Marker(m)) => Some(*m),
        _ => None,
    }
}
