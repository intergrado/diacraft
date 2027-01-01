//! **What a copy of a shape holds of what the file said of the shape**. A copy is written as a new element, with other cells that show the same.
//!
//! - The style of a shape may say a thing in part and leave the rest to the style above it: it names a marker and no width of it, a gradient and not that the fill is one, or a dashed stroke and no
//!   dash. A copy with no link to that style would leave the rest to nothing at all, and a reader would take another width, fill or dash for it. So its values are made whole first: what the shape's
//!   own style says, and what the nearest style above says of the rest.
//! - A value is written while the cells beside it are as they were read. The cells of a copy say for themselves what the shape takes from its style and its master, so its fill and its dash get the
//!   stamp of those cells.

use std::borrow::Cow;

use diacraft_doc::{FILL_STYLE_CELLS, FILL_STYLE_SECTIONS, Held, HeldGroup, Links, Passthrough, RawAttrs, Section, Shape, Sheet, Style};

use super::super::dash::DashKey;
use super::{End, Value, attribute, has_another_pattern, kind_of_held, value_of, value_of_fill, value_of_held_fill};

/// The most style sheets of one chain that are looked at.
const MOST_SHEETS: usize = 64;

/// The most held values of one style sheet that are looked at. A reader of an `.odg` makes a dozen at most, one of a kind; a file of DiaCraft's own can say any number.
const MOST_VALUES: usize = 64;

/// The most attributes of a held value of a style sheet, and of any fill, that are looked at. A reader makes a dozen at most.
const MOST_ATTRS: usize = 64;

/// How often the looks of [`held_of_copy`] go through the values of the shape, at most.
const LOOKS: u64 = 16;

/// What the markup says of a fill, and the attribute that names it.
const FILLS: [(&str, &str); 3] = [("gradient", "draw:fill-gradient-name"), ("hatch", "draw:fill-hatch-name"), ("bitmap", "draw:fill-image-name")];

/// The held values of `shape`, a shape that an `.odg` reader made, as a copy of it holds them that has the cells `copy`. `None` where they are the shape's own. `style_of` gives a style sheet by its
/// `ID` that the shape takes its look from and the copy does not: none for a copy that keeps the link of the shape. Each style sheet, each held value, each attribute and each row of a gradient that is
/// looked at is one of `steps`. A value of the shape is never held against each of a style's.
pub fn held_of_copy<'s>(shape: &Shape, copy: &Sheet, style_of: impl Fn(u32) -> Option<&'s Style>, steps: &mut u64) -> Option<Vec<Held>> {
    let own = shape.ext.get().map_or(&[][..], |slot| slot.odf.held.as_slice());
    *steps = steps.saturating_add(LOOKS.saturating_mul(attributes_of(own)));
    let mut held = Cow::Borrowed(own);
    // A reader makes one value of a marker for each end.
    for end in [End::Begin, End::End] {
        let found = own.iter().enumerate().find(|(_, held)| value_of(held) == Some(Value::ForeignMarker(end)));
        if let Some((at, value)) = found
            && let Some(whole) = whole_end(value, end, &shape.sheet, &style_of, steps)
            && let Some(place) = held.to_mut().get_mut(at)
        {
            *place = whole;
        }
    }
    if let Some(dashes) = dash_above(own, (&shape.sheet, copy), &style_of, steps) {
        held.to_mut().extend(dashes);
    }
    // (A master stands between a shape and its style sheets, and no other program's file has one.)
    if shape.master.is_none()
        && shape.master_shape.is_none()
        && let Some(fill) = whole_fill(own, (&shape.sheet, copy), &style_of, steps)
    {
        let values = held.to_mut();
        match values.iter_mut().find(|value| is_fill(value)) {
            Some(place) => *place = fill,
            None => values.push(fill),
        }
    }
    stamp_the_fill(&mut held, (&shape.sheet, copy), &style_of, steps);
    stamp_the_dash(&mut held, &shape.sheet, copy);
    if let Cow::Owned(held) = held { Some(held) } else { None }
}

/// Gives the fill of `held`, the values of a shape with the cells `sheet`, the stamp of the cells `copy`, where it was the shape's. A name with no kind is none that the copy has. Nor is a kind whose
/// name a style above says, once [`whole_fill`] did not take that name: the cells say the fill.
fn stamp_the_fill<'s>(held: &mut Cow<'_, [Held]>, (sheet, copy): (&Sheet, &Sheet), style_of: &impl Fn(u32) -> Option<&'s Style>, steps: &mut u64) {
    let Some((at, fill)) = held.iter().enumerate().find(|(_, value)| is_fill(value)) else { return };
    // (A value that says no `draw:fill` has the kind of the styles above, where its stamp says that they fill with a hatch.)
    let Some(kind) = kind_of_held(fill, sheet) else { return };
    let value = value_of_fill(Some(kind));
    *steps = steps.saturating_add(rows_of_a_fill(sheet)).saturating_add(rows_of_a_fill(copy));
    let stamp = value.stamp(copy);
    if fill.stamp == stamp || fill.stamp != value.stamp(sheet) {
        return;
    }
    let name = FILLS.iter().find(|(is, _)| *is == kind).map(|(_, name)| *name).filter(|name| fill.attrs.get(name).is_none());
    let above = name.and_then(|name| nearest(sheet.links, |links| links.fill, style_of, steps, |value| value.attrs.get(name)));
    // (A hatch that no style names draws no lines, and a copy with no style above says its fill by its cells.)
    let is_nameless = kind == "hatch" && name.is_some() && above.is_none() && sheet.links.fill.and_then(style_of).is_some();
    if above.is_none()
        && !is_nameless
        && let Some(fill) = held.to_mut().get_mut(at)
    {
        fill.stamp = stamp;
    }
}

/// Gives the dashed stroke of `held`, the values of a shape with the cells `sheet`, the stamp of the cells `copy`, where the shape has that dash. **A copy has the stroke and the name of the dash, or
/// neither.** A stroke whose dash nobody names would be a dash of no lengths, or the one of the file's default style, so the copy has none and its cells say the dash.
fn stamp_the_dash(held: &mut Cow<'_, [Held]>, sheet: &Sheet, copy: &Sheet) {
    let is_stroke = |value: &Held| value_of(value) == Some(Value::DashStroke);
    if !held.iter().any(is_stroke) {
        return;
    }
    if !held.iter().any(|value| value_of(value) == Some(Value::Dash)) {
        held.to_mut().retain(|value| !is_stroke(value));
        return;
    }
    let (was, stamp) = (Value::DashStroke.stamp(sheet), Value::DashStroke.stamp(copy));
    if was != stamp && !has_another_pattern(sheet, held) {
        // (Each stroke has the stamp of the shape's cells, or the line would have another pattern.)
        for value in held.to_mut().iter_mut().filter(|value| is_stroke(value)) {
            value.stamp = stamp;
        }
    }
}

/// How many values `held` are, and attributes in them.
fn attributes_of(held: &[Held]) -> u64 {
    held.iter().fold(0, |sum: u64, value| sum.saturating_add(1).saturating_add(value.attrs.len() as u64))
}

/// What `find` gives of the held values of the first style sheet that it gives something of, from the one that `links` name by `link`. The root is no style that a copy is without.
fn nearest<'s, T>(
    links: Links,
    link: impl Fn(Links) -> Option<u32>,
    style_of: &impl Fn(u32) -> Option<&'s Style>,
    steps: &mut u64,
    find: impl Fn(&'s Held) -> Option<T>,
) -> Option<T> {
    let mut next = link(links);
    for _ in 0..MOST_SHEETS {
        let style = next.filter(|id| *id != 0).and_then(style_of)?;
        if let Some(found) = values_of(style, steps).filter(|value| value.attrs.len() <= MOST_ATTRS).find_map(&find) {
            return Some(found);
        }
        next = link(style.sheet.links);
    }
    None
}

/// The held values of `style` that are looked at, [`MOST_VALUES`] at most.
fn values_of<'s>(style: &'s Style, steps: &mut u64) -> std::slice::Iter<'s, Held> {
    let values = first_values(style);
    *steps = steps.saturating_add(1).saturating_add(attributes_of(values));
    values.iter()
}

fn first_values(style: &Style) -> &[Held] {
    let values = style.ext.get().map_or(&[][..], |slot| slot.odf.held.as_slice());
    values.get(..MOST_VALUES).unwrap_or(values)
}

/// `held`, another program's marker at the end `end` of a line, with the width, and the word for its place, that a style above says of it; `None` where the value is not the shape's any more or is
/// whole.
fn whole_end<'s>(held: &Held, end: End, sheet: &Sheet, style_of: &impl Fn(u32) -> Option<&'s Style>, steps: &mut u64) -> Option<Held> {
    if held.stamp != Value::ForeignMarker(end).stamp(sheet) {
        return None;
    }
    let names = match end {
        End::Begin => ["draw:marker-start-width", "draw:marker-start-center"],
        End::End => ["draw:marker-end-width", "draw:marker-end-center"],
    };
    let mut attrs: Vec<(&str, &str)> = held.attrs.iter().collect();
    let own = attrs.len();
    for name in names {
        if held.attrs.get(name).is_none()
            && let Some(said) = nearest(sheet.links, |links| links.line, style_of, steps, |value| value.attrs.get(name))
        {
            attrs.push((name, said));
        }
    }
    (attrs.len() > own).then(|| Held { attrs: RawAttrs::from_pairs(attrs), ..held.clone() })
}

/// The dash that a style above names for a line whose own style says that it is dashed and names none, or says neither and takes the whole dash from the style above. (A dash
/// of DiaCraft's own is said by the cells.) A line that the cells `copy` draw solid takes none: a style between says so, and it holds no value of its own.
fn dash_above<'s>(own: &[Held], (sheet, copy): (&Sheet, &Sheet), style_of: &impl Fn(u32) -> Option<&'s Style>, steps: &mut u64) -> Option<Vec<Held>> {
    const NAME: &str = "draw:stroke-dash";
    let is = |value: Value| own.iter().find(|held| value_of(held) == Some(value));
    if is(Value::Dash).is_some() {
        return None;
    }
    let dash = |name: &str| Held {
        group: HeldGroup::Line,
        stamp: Value::Dash.stamp(sheet),
        attrs: RawAttrs::from_pairs([(NAME, name)]),
        kept: Passthrough::new(),
    };
    match is(Value::DashStroke) {
        Some(stroke) => {
            if stroke.stamp != Value::DashStroke.stamp(sheet) {
                return None;
            }
            let name = nearest(sheet.links, |links| links.line, style_of, steps, |value| value.attrs.get(NAME))
                .filter(|name| DashKey::of_name(name).is_none())?;
            Some(vec![dash(name)])
        }
        None if sheet.cell("LinePattern").is_none() && is_dashed_line(copy) => {
            nearest(
                sheet.links,
                |links| links.line,
                style_of,
                steps,
                |value| (value_of(value) == Some(Value::DashStroke) && value.attrs.get("draw:stroke") == Some("dash")).then_some(()),
            )?;
            let name = nearest(sheet.links, |links| links.line, style_of, steps, |value| value.attrs.get(NAME))
                .filter(|name| DashKey::of_name(name).is_none())?;
            let stroke = Held {
                group: HeldGroup::Line,
                stamp: Value::DashStroke.stamp(sheet),
                attrs: RawAttrs::from_pairs([("draw:stroke", "dash")]),
                kept: Passthrough::new(),
            };
            Some(vec![stroke, dash(name)])
        }
        None => None,
    }
}

/// Whether the cells `copy` draw their line with a dash: a `LinePattern` of 2 or more.
fn is_dashed_line(copy: &Sheet) -> bool {
    copy.cell("LinePattern").and_then(|cell| cell.value.as_ref()?.number()).is_some_and(|pattern| pattern >= 2.0)
}

/// Whether `held` says what a fill is, or names it.
fn is_fill(held: &Held) -> bool {
    matches!(value_of(held), Some(Value::FillStyle | Value::HatchFill))
}

/// **The gradient, the hatch or the picture that the shape is filled with**: its kind, its name and, of a hatch, the switch of its ground and the colour of it, each from the nearest of the shape's own style (`own`, beside the cells
/// `sheet`) and those above it, for the cells `copy`. `None` where a nearer style than the one that says it has set the fill in its cells, where nobody says the whole, and where the shape's own style does.
fn whole_fill<'s>(own: &[Held], (sheet, copy): (&Sheet, &Sheet), style_of: &impl Fn(u32) -> Option<&'s Style>, steps: &mut u64) -> Option<Held> {
    let mut pairs: Vec<(&str, &str)> = Vec::new();
    let (mut held, mut cells) = (own, sheet);
    // The shape's own value where it is one of the fill, whether a style above was looked at, and whether a nearer style than the one that says the fill gives the shape a colour of its own.
    let (mut mine, mut above, mut coloured) = (None, false, false);
    for level in 0..MOST_SHEETS {
        *steps = steps.saturating_add(rows_of_a_fill(cells));
        let said = held.iter().find(|value| is_fill(value)).filter(|value| value_of_held_fill(value, cells).stamp(cells) == value.stamp);
        match said {
            Some(value) if value.attrs.len() > MOST_ATTRS => return None,
            Some(value) => {
                mine = mine.or((level == 0).then_some(value));
                take_said(&mut pairs, value, steps);
            }
            // (A nearer style has set the fill in its cells, so what is said by now is all that is the styles' own.)
            None if sets_a_fill(cells) => break,
            None => coloured |= kind_of(&pairs).is_none() && cells.cell("FillForegnd").is_some(),
        }
        if is_said_whole(&pairs) {
            break;
        }
        let Some(style) = cells.links.fill.and_then(style_of) else { break };
        above = true;
        held = values_of(style, steps).as_slice();
        cells = &style.sheet;
    }
    let kind = kind_of(&pairs)?;
    let value = value_of_fill(Some(kind));
    // (The colour of a shape is no part of a gradient. It is the hatch's own, and a picture is drawn in it.)
    if kind != "gradient" && coloured {
        return None;
    }
    let stamp = value.stamp(copy);
    // (A switch of the ground that no style says is what the cells of the copy draw, for a copy that takes the fill from styles it has no link to.)
    if above && kind == "hatch" && !pairs.iter().any(|(name, _)| *name == "draw:fill-hatch-solid") && draws_a_ground(copy) {
        pairs.push(("draw:fill-hatch-solid", "true"));
    }
    let ground = (kind == "hatch").then(|| ground_of_the_cells(&pairs, copy)).flatten();
    let is_own = ground.is_none() && mine.is_some_and(|value| value.stamp == stamp && value.attrs.len() == pairs.len());
    let attrs = pairs.iter().copied().chain(ground.as_deref().map(|colour| ("draw:fill-color", colour)));
    (!is_own).then(|| Held { group: HeldGroup::Fill, stamp, attrs: RawAttrs::from_pairs(attrs), kept: Passthrough::new() })
}

/// Adds the attributes of the value `value` of a style that `pairs` do not hold. The first value is taken as it is, and of one above it only the attributes that a style is written with, each once.
fn take_said<'h>(pairs: &mut Vec<(&'h str, &'h str)>, value: &'h Held, steps: &mut u64) {
    let is_first = pairs.is_empty();
    *steps = steps.saturating_add((value.attrs.len() as u64).saturating_mul(pairs.len() as u64));
    for (name, text) in value.attrs.iter() {
        if is_first || attribute(name).is_some() && !pairs.iter().any(|(have, _)| *have == name) {
            pairs.push((name, text));
        }
    }
}

/// Whether `pairs` say the whole of a fill: its kind with its name, and of a hatch the switch of its ground and, for a solid one, the colour of it.
fn is_said_whole(pairs: &[(&str, &str)]) -> bool {
    let said = |wanted: &str| pairs.iter().find(|(name, _)| *name == wanted).map(|(_, value)| *value);
    match kind_of(pairs) {
        Some("hatch") => said("draw:fill-hatch-solid").is_some_and(|solid| solid != "true" || said("draw:fill-color").is_some()),
        kind => kind.is_some(),
    }
}

/// Whether the cells `copy` draw the ground of a hatch: they have a colour for it, and it is not clear.
fn draws_a_ground(copy: &Sheet) -> bool {
    let clear = copy.cell("FillBkgndTrans").and_then(|cell| cell.value.as_ref()?.number());
    copy.cell("FillBkgnd").is_some() && clear != Some(1.0)
}

/// The colour of the ground of a solid hatch that `pairs` name no colour for, as the markup written from the cells `copy` says it (`FillBkgnd`), so that the hatch holds it as a reader of that
/// markup does.
pub(super) fn ground_of_the_cells(pairs: &[(&str, &str)], copy: &Sheet) -> Option<String> {
    if !pairs.contains(&("draw:fill-hatch-solid", "true")) || pairs.iter().any(|(name, _)| *name == "draw:fill-color") {
        return None;
    }
    let colour = copy.cell("FillBkgnd")?.value.as_ref()?.text();
    colour.starts_with('#').then(|| colour.to_ascii_lowercase())
}

/// The kind of the fill that `pairs` say whole, with its name.
fn kind_of<'a>(pairs: &[(&'a str, &'a str)]) -> Option<&'a str> {
    let said = |wanted: &str| pairs.iter().find(|(name, _)| *name == wanted).map(|(_, value)| *value);
    let kind = said("draw:fill")?;
    let (_, name) = FILLS.iter().find(|(is, _)| *is == kind)?;
    said(name).map(|_| kind)
}

/// How many sections `sheet` has, and rows in those that say what a fill is: a stamp goes through them.
fn rows_of_a_fill(sheet: &Sheet) -> u64 {
    let rows = |section: &Section| if FILL_STYLE_SECTIONS.contains(&section.name.as_str()) { section.rows.len() as u64 } else { 0 };
    sheet.sections.iter().fold(0, |sum: u64, section| sum.saturating_add(1).saturating_add(rows(section)))
}

/// Whether `sheet` sets a cell or a row that says what a fill is.
fn sets_a_fill(sheet: &Sheet) -> bool {
    FILL_STYLE_CELLS.iter().any(|name| sheet.cell(name).is_some())
        || sheet.sections.iter().any(|section| FILL_STYLE_SECTIONS.contains(&section.name.as_str()))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/styling/held/of_copy/tests.rs"]
mod tests;
