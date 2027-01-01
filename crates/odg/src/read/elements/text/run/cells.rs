//! What the styles of a paragraph and of a span give their letters: the cells that a style sets itself, the size it states, and every cell of a chain of styles.

use std::collections::HashSet;
use std::rc::Rc;

use diacraft_fonts::script::FontSlot;

use crate::error::OdgError;
use crate::read::Reader;
use crate::read::elements::shapes::Cx;
use crate::read::elements::text::TextRules;
use crate::read::styling::props::{self, CharacterInput, Out, Serves, View};
use crate::read::styling::styles::{Kind, P, Resolved};

/// What a paragraph style or a text style sets itself, as the cells it gives: the paragraph cells and the character cells.
pub(super) fn own_cells(
    r: &mut Reader,
    cx: &mut Cx<'_>,
    style: Option<usize>,
    layers: &[(Rc<Resolved>, Serves)],
    size_base: f64,
) -> Result<Out, OdgError> {
    let Some(at) = style else { return Ok(Out::default()) };
    let resolved = cx.res.resolved(r, cx.set, at)?;
    let mut all = vec![(resolved, Serves::All)];
    all.extend(layers.iter().cloned());
    let view = View { set: cx.set, layers: all };
    let set = cx.set;
    let own = |kind: Kind, p: P| set.get(at).is_some_and(|s| s.own(kind, p).is_some());
    let size =
        if set.get(at).is_some_and(|s| s.own(Kind::Text, P::FontSize).is_some()) { Some(cx.res.font_size(r, set, at, size_base)) } else { None };
    let mut out = Out::default();
    props::paragraph(r, &view, &own, &mut out);
    let base = cx.sheets.base();
    props::character(r, CharacterInput { texts: &mut cx.texts, view: &view, own: &own, size, base: &base, slot: FontSlot::Latin, out: &mut out })?;
    if set.get(at).is_some_and(|s| s.tabs.is_some()) {
        r.keep("paragraph_tabs");
    }
    // `DefaultTabStop` is the shape's (a text-block cell), not a paragraph's.
    if !out.direct.is_empty() {
        r.keep_n("paragraph_tabs", out.direct.len() as u64);
        out.direct.clear();
    }
    Ok(out)
}

/// The size of the letters of a paragraph or a span of the style `style` inside one of `holding`: the length that its own chain states, or its share of
/// `share_of`, else `holding`. What the shape's chain states is in the shape's own size already.
pub(super) fn own_size(r: &mut Reader, cx: &mut Cx<'_>, style: Option<usize>, (holding, share_of): (f64, f64)) -> Result<f64, OdgError> {
    let Some(stated) = stated_size(r, cx, style)? else { return Ok(holding) };
    Ok(cx.res.font_size(r, cx.set, stated, share_of))
}

/// The style of the chain of the style `style` that states the size of its letters, if one does.
pub(super) fn stated_size(r: &mut Reader, cx: &mut Cx<'_>, style: Option<usize>) -> Result<Option<usize>, OdgError> {
    let Some(at) = style else { return Ok(None) };
    Ok(cx.res.resolved(r, cx.set, at)?.get(Kind::Text, P::FontSize).map(|found| found.style))
}

/// Every paragraph and character cell the chain `layers` resolves, with the size always: what a row of `IX` 1 or more holds. What
/// these conversions keep is counted once, by the run's own conversion, so the counts are put back. `slot` is the script type of the run's letters, which its language is read through.
/// `size` is the size of the letters that these layers give.
pub(super) fn full_cells(
    r: &mut Reader,
    cx: &mut Cx<'_>,
    layers: &[(Rc<Resolved>, Serves)],
    size: f64,
    slot: FontSlot,
    rules: TextRules,
) -> Result<Out, OdgError> {
    let mut present: HashSet<(Kind, P)> = HashSet::new();
    for (resolved, serves) in layers {
        for (key, _) in resolved.iter() {
            r.style_step();
            if *serves != Serves::ParagraphDefault || key.0 != Kind::Graphic {
                present.insert(*key);
            }
        }
    }
    present.insert((Kind::Text, P::FontSize));
    let counted = ["property_value", "text_position"].map(|k| r.report.kept.get(k).copied());
    let view = View { set: cx.set, layers: layers.to_vec() };
    let own = |k: Kind, p: P| present.contains(&(k, p));
    let mut out = Out::default();
    props::paragraph(r, &view, &own, &mut out);
    let base = cx.sheets.base();
    props::character(r, CharacterInput { texts: &mut cx.texts, view: &view, own: &own, size: Some(size), base: &base, slot, out: &mut out })?;
    if rules == TextRules::Of030WithImplicitBlack && view.has_graphic_default_black(r) {
        out.character.retain(|(name, _)| *name != "Color");
    }
    // `DefaultTabStop` is the shape's, not a row's.
    out.direct.clear();
    for (k, before) in ["property_value", "text_position"].into_iter().zip(counted) {
        match before {
            Some(n) => {
                r.report.kept.insert(k, n);
            }
            None => {
                r.report.kept.remove(k);
            }
        }
    }
    Ok(out)
}
