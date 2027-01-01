//! Reads the elements of a table's styles: a cell, column or row style and a table template.

use std::sync::Arc;

use diacraft_container::xml::El;

use super::{CellStyle, ColumnStyle, FillKind, Line, Look, PARTS, RowStyle, Template};
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::values::names::{Attrs, LOEXT_URI, Names, Ns};
use crate::read::values::units;
use crate::table::{Dash, VerticalAlign};

/// The sides of a box in the order the styles hold them.
const SIDES: [&str; 4] = ["left", "top", "right", "bottom"];

/// The longest length kept, hundredths of a millimetre (100 m).
const LONGEST: f64 = 1e7;

/// The items of a cell style, a column style, a row style or a template.
const STYLE_ITEMS: usize = 8;

/// The attributes of the properties elements of `el`, by element.
struct Sources<'t> {
    graphic: Vec<Attrs<'t>>,
    table: Vec<Attrs<'t>>,
    paragraph: Vec<Attrs<'t>>,
}

/// A length as whole hundredths of a millimetre.
#[expect(clippy::cast_possible_truncation, reason = "the value is clamped to a small range first")]
fn hundredths(text: &str) -> Option<i64> {
    let length = units::length(text)?;
    Some((length.inches * units::HUNDREDTHS_PER_INCH).round().clamp(-LONGEST, LONGEST) as i64)
}

fn sources<'t>(r: &mut Reader, names: &mut Names<'t>, el: &'t El) -> Sources<'t> {
    let mut sources = Sources { graphic: Vec::new(), table: Vec::new(), paragraph: Vec::new() };
    for child in el.elements() {
        r.saw_element();
        let mark = names.enter(child);
        let of = match names.element(child) {
            (Ns::Style, "graphic-properties") => Some(&mut sources.graphic),
            (Ns::Other, "graphic-properties") if names.uri_of(&child.name) == Some(LOEXT_URI) => Some(&mut sources.graphic),
            (Ns::Style, "table-cell-properties") => Some(&mut sources.table),
            (Ns::Style, "paragraph-properties") => Some(&mut sources.paragraph),
            _ => None,
        };
        if let Some(of) = of {
            let attrs = names.attrs(child);
            r.saw_attrs(attrs.len());
            of.push(attrs);
        }
        names.leave(mark);
    }
    sources
}

/// The first of the elements that states `local`.
fn said<'t>(list: &[Attrs<'t>], ns: Ns, local: &str) -> Option<&'t str> {
    list.iter().find_map(|attrs| attrs.peek(ns, local))
}

/// A `fo:border` value: `Some(None)` is no line.
fn line(text: &str) -> Option<Line> {
    let (mut width, mut style, mut colour) = (0, None, None);
    for word in text.split_ascii_whitespace() {
        if word.starts_with('#') {
            colour = units::colour(word);
        } else if let Some(stated) = hundredths(word) {
            width = stated;
        } else {
            style = Some(word);
        }
    }
    let (dash, double) = match style? {
        "solid" => (Dash::Solid, false),
        "double" | "double-thin" | "groove" | "ridge" | "inset" | "outset" => (Dash::Solid, true),
        "dotted" => (Dash::Dotted, false),
        "dashed" => (Dash::Dashed, false),
        "fine-dashed" => (Dash::FineDashed, false),
        "dash-dot" => (Dash::DashDot, false),
        "dash-dot-dot" => (Dash::DashDotDot, false),
        _ => return None,
    };
    (width > 0).then(|| Line { width, dash, double, colour: Arc::from(colour.as_deref().unwrap_or("#000000")) })
}

/// Three widths of `style:border-line-width`: inner line, gap, outer line.
fn widths(text: &str) -> Option<[i64; 3]> {
    let mut words = text.split_ascii_whitespace();
    let mut next = || hundredths(words.next()?).filter(|w| *w >= 0);
    let three = [next()?, next()?, next()?];
    words.next().is_none().then_some(three)
}

fn padding(sources: &Sources<'_>, side: usize) -> Option<f64> {
    let own = format!("padding-{}", SIDES.get(side)?);
    let inches = said(&sources.graphic, Ns::Fo, &own)
        .or_else(|| said(&sources.table, Ns::Fo, &own))
        .or_else(|| said(&sources.graphic, Ns::Fo, "padding"))
        .or_else(|| said(&sources.table, Ns::Fo, "padding"))
        .and_then(units::length)?
        .inches;
    Some(inches.clamp(0.0, LONGEST / units::HUNDREDTHS_PER_INCH))
}

/// The lines and widths of one side: the side's own attribute over the one for all sides, the paragraph properties over the cell's.
fn lines(sources: &Sources<'_>, look: &mut Look) {
    for (side, name) in SIDES.iter().enumerate() {
        let own = format!("border-{name}");
        let border =
            [&sources.paragraph, &sources.table].into_iter().find_map(|list| said(list, Ns::Fo, &own).or_else(|| said(list, Ns::Fo, "border")));
        if let (Some(text), Some(slot)) = (border, look.lines.get_mut(side)) {
            *slot = Some(line(text));
        }
        let own = format!("border-line-width-{name}");
        let three = [&sources.paragraph, &sources.table]
            .into_iter()
            .find_map(|list| said(list, Ns::Style, &own).or_else(|| said(list, Ns::Style, "border-line-width")));
        if let Some(slot) = look.widths.get_mut(side) {
            *slot = three.and_then(widths);
        }
    }
}

/// The fill: a `draw:fill` over a background colour in the same style.
fn fill(sources: &Sources<'_>, look: &mut Look) {
    let draw = |local| said(&sources.graphic, Ns::Draw, local).or_else(|| said(&sources.table, Ns::Draw, local));
    look.colour = draw("fill-color").and_then(units::colour).map(Arc::from);
    look.fill = draw("fill").and_then(|kind| match kind {
        "none" => Some(FillKind::None),
        "solid" => Some(FillKind::Solid),
        "gradient" | "hatch" | "bitmap" => Some(FillKind::Other),
        _ => None,
    });
    if look.fill.is_none()
        && let Some(background) = said(&sources.table, Ns::Fo, "background-color")
    {
        if background == "transparent" {
            look.fill = Some(FillKind::None);
        } else if let Some(colour) = units::colour(background) {
            look.fill = Some(FillKind::Solid);
            look.colour = Some(Arc::from(colour));
        }
    }
    look.transparency = draw("opacity").and_then(units::percent).map(|p| ((100.0 - p) / 100.0).clamp(0.0, 1.0));
}

fn look(sources: &Sources<'_>) -> Look {
    let mut look = Look::default();
    fill(sources, &mut look);
    for side in 0..SIDES.len() {
        let value = padding(sources, side);
        if let Some(slot) = look.padding.get_mut(side) {
            *slot = value;
        }
    }
    let align = said(&sources.graphic, Ns::Draw, "textarea-vertical-align")
        .or_else(|| said(&sources.table, Ns::Style, "vertical-align"))
        .or_else(|| said(&sources.graphic, Ns::Style, "vertical-align"));
    look.vertical_align = align.and_then(|word| match word {
        "top" | "justify" | "automatic" => Some(VerticalAlign::Top),
        "middle" => Some(VerticalAlign::Middle),
        "bottom" => Some(VerticalAlign::Bottom),
        _ => None,
    });
    look.vertical = said(&sources.paragraph, Ns::Style, "writing-mode")
        .or_else(|| said(&sources.table, Ns::Style, "writing-mode"))
        .map(|mode| matches!(mode, "tb-rl" | "tb"));
    lines(sources, &mut look);
    look
}

/// A `style:family="table-cell"` style, or the default graphic style, without its words.
pub(crate) fn cell<'t>(r: &mut Reader, names: &mut Names<'t>, el: &'t El) -> Result<CellStyle, OdgError> {
    let parent = names.attrs(el).peek(Ns::Style, "parent-style-name").filter(|p| !p.is_empty()).map(str::to_owned);
    let sources = sources(r, names, el);
    let look = look(&sources);
    r.take_items(STYLE_ITEMS)?;
    r.take_bytes(parent.as_ref().map_or(0, String::len))?;
    Ok(CellStyle { parent, words: None, look })
}

/// The properties element `name` of `el`, as attributes.
fn properties<'t>(r: &mut Reader, names: &mut Names<'t>, el: &'t El, name: &str) -> Option<Attrs<'t>> {
    let mut found = None;
    for child in el.elements() {
        r.saw_element();
        let mark = names.enter(child);
        if found.is_none() && names.is(child, Ns::Style, name) {
            found = Some(names.attrs(child));
        }
        names.leave(mark);
    }
    found
}

pub(crate) fn column<'t>(r: &mut Reader, names: &mut Names<'t>, el: &'t El) -> Result<ColumnStyle, OdgError> {
    let attrs = properties(r, names, el, "table-column-properties");
    r.take_items(STYLE_ITEMS)?;
    let Some(attrs) = attrs else { return Ok(ColumnStyle::default()) };
    let share = attrs.peek(Ns::Style, "rel-column-width").and_then(|text| text.strip_suffix('*')).and_then(|n| n.parse::<u32>().ok());
    Ok(ColumnStyle { width: attrs.peek(Ns::Style, "column-width").and_then(hundredths).filter(|w| *w > 0), share: share.filter(|s| *s > 0) })
}

pub(crate) fn row<'t>(r: &mut Reader, names: &mut Names<'t>, el: &'t El) -> Result<RowStyle, OdgError> {
    let attrs = properties(r, names, el, "table-row-properties");
    r.take_items(STYLE_ITEMS)?;
    let Some(attrs) = attrs else { return Ok(RowStyle::default()) };
    let length = |local| attrs.peek(Ns::Style, local).and_then(hundredths).filter(|h| *h >= 0);
    Ok(RowStyle { height: length("row-height"), least: length("min-row-height") })
}

/// A `table:table-template` with its name; `None` without one.
pub(super) fn template<'t>(r: &mut Reader, names: &mut Names<'t>, el: &'t El) -> Result<Option<(String, Template)>, OdgError> {
    let attrs = names.attrs(el);
    let Some(name) = attrs.peek(Ns::Table, "name").or_else(|| attrs.peek(Ns::Text, "style-name")) else { return Ok(None) };
    let mut template = Template::default();
    let mut bytes = name.len();
    for child in el.elements() {
        r.saw_element();
        let mark = names.enter(child);
        let (ns, local) = names.element(child);
        if ns == Ns::Table
            && let Some(at) = PARTS.iter().position(|part| *part == local)
            && let Some(slot) = template.parts.get_mut(at)
        {
            let part = names.attrs(child);
            let style = part.peek(Ns::Table, "style-name").or_else(|| part.peek(Ns::Text, "style-name"));
            bytes = bytes.saturating_add(style.map_or(0, str::len));
            *slot = style.map(str::to_owned);
        }
        names.leave(mark);
    }
    r.take_items(STYLE_ITEMS)?;
    r.take_bytes(bytes)?;
    Ok(Some((name.to_owned(), template)))
}
