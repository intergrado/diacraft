//! What a data graphic definition must be before a command writes it: the check `data_graphic.define`, `data_graphic.edit` and `data_graphic.item` run on each item, and the one Edit
//! Item runs on a draft at OK. It reads the definition and writes nothing.

use super::{
    Definition, Item, ItemType, MAX_ASSIGNMENTS, MAX_DETAIL_NAME_CHARS, MAX_DETAILS, MAX_FIELD_CHARS, MAX_ITEMS, MAX_VALUE_CHARS, Matches, RULES,
    check_name, is_unwritable,
};
use crate::draw::Problem;
use crate::draw::data_graphic::colour::theme_of_rgb;
use crate::draw::data_graphic::share_of;
use crate::draw::data_graphic::styles::bar_styles;
use crate::error::shown;
use crate::formatting::{Paint, parse_paint};

/// `text` where it is at most `most` characters and holds no control characters.
pub(crate) fn text_fits(text: &str, what: &str, most: usize) -> Result<(), Problem> {
    if text.chars().count() > most {
        return Err(Problem::bad(format!(
            // i18n: what = the name of a detail | the value of a detail | an operand | a value of a color assignment
            "{what} is at most {most} characters"
        )));
    }
    if text.chars().any(is_unwritable) {
        return Err(Problem::bad(format!(
            // i18n: what = the name of a detail | the value of a detail | an operand | a value of a color assignment
            "{what} holds no control characters"
        )));
    }
    Ok(())
}

/// A data field: a label in braces, or an expression that reads as one.
pub(crate) fn field_fits(text: &str) -> Result<(), Problem> {
    text_fits(text, "`field`", MAX_FIELD_CHARS)?;
    let refuse =
        || Problem::bad(format!("`field` is a Shape Data label in braces, like {{Cost}}, or a ShapeSheet expression; not `{}`", shown(text)));
    let fits = match text.strip_prefix('{') {
        Some(rest) => rest.strip_suffix('}').is_some_and(|label| !label.trim().is_empty() && !label.contains(['{', '}'])),
        None => !text.trim().is_empty() && diacraft_formula::parse(text).ast.is_ok(),
    };
    if fits { Ok(()) } else { Err(refuse()) }
}

/// A colour of an assignment in DiaCraft's spelling: `#rrggbb` or `theme:accent2`; `None` for `default` (Use Default), a colour of the text alone. A fill may also be the colour as
/// a file of the reference app holds it, the THEME of an RGB colour, which is kept as it is written.
pub(crate) fn colour_word(text: &str, key: &str, of_text: bool) -> Result<Option<String>, Problem> {
    if !of_text && theme_of_rgb(text).is_some() {
        return Ok(Some(text.trim().to_owned()));
    }
    match parse_paint(text, key, false)? {
        Paint::Colour(rgb) => Ok(Some(rgb.hex())),
        Paint::Theme(pick) => Ok(Some(pick.word())),
        Paint::Default if of_text => Ok(None),
        _ => Err(Problem::bad(format!("`{key}` must be a color like #3C78D8 or a color of the theme like theme:accent2"))),
    }
}

/// The ends of a data bar, where its details name them: two numbers, the Maximum Value above the Minimum Value.
fn bar_ends(details: &[(String, String)]) -> Result<(), Problem> {
    let end = |name: &str, otherwise: f64| match details.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)) {
        None => Ok(otherwise),
        Some((_, text)) => diacraft_calc::parse_decimal(text.trim())
            .filter(|n| n.is_finite())
            .ok_or_else(|| Problem::bad(format!("`{name}` of a data bar must be a number, not `{}`", shown(text)))),
    };
    let (min, max) = (end("Minimum Value", 0.0)?, end("Maximum Value", 100.0)?);
    if share_of(min, min, max).is_none() {
        return Err(Problem::bad(format!("the Maximum Value of a data bar ({max}) must be above its Minimum Value ({min})")));
    }
    Ok(())
}

/// Field 2 to Field 5 of a data bar that draws several values name a data field each, or `[Not used]`, which a blank is too.
fn further_fields(details: &[(String, String)]) -> Result<(), Problem> {
    for (name, value) in details.iter().filter(|(name, _)| bar_styles::field_number(name).is_some()) {
        let unused = value.trim().is_empty() || value.trim().eq_ignore_ascii_case(bar_styles::NOT_USED);
        if !unused && field_fits(value).is_err() {
            return Err(Problem::bad(format!(
                "`{name}` is {}, a Shape Data label in braces, like {{Cost}}, or a ShapeSheet expression; not `{}`",
                bar_styles::NOT_USED,
                shown(value)
            )));
        }
    }
    Ok(())
}

/// The style and the settings of an item that draws.
fn drawn_fits(item: &Item) -> Result<(), Problem> {
    if !item.kind.styles().iter().any(|s| s.eq_ignore_ascii_case(&item.style)) {
        return Err(Problem::bad(format!(
            // i18n: caption = Text | Data Bar | Icon Set | Color by Value
            "there is no {} style `{}`; the styles are {}",
            item.kind.caption(),
            shown(&item.style),
            item.kind.styles().join(", ")
        )));
    }
    if item.details.len() > MAX_DETAILS {
        return Err(Problem::bad(format!("`details` holds at most {MAX_DETAILS} settings")));
    }
    for (name, value) in &item.details {
        text_fits(name, "the name of a detail", MAX_DETAIL_NAME_CHARS)?;
        if name.trim().is_empty() {
            return Err(Problem::bad("a detail has a name"));
        }
        text_fits(value, "the value of a detail", MAX_VALUE_CHARS)?;
    }
    if item.kind == ItemType::DataBar {
        bar_ends(&item.details)?;
        if bar_styles::takes_fields(&item.style) {
            further_fields(&item.details)?;
        }
    }
    if item.kind == ItemType::IconSet {
        rules_fit(item)?;
    }
    Ok(())
}

/// The five rules of an icon set, each with no more operands than its operator takes.
fn rules_fit(item: &Item) -> Result<(), Problem> {
    if item.rules.len() != RULES {
        return Err(Problem::bad(format!("an icon set has exactly {RULES} rules")));
    }
    for operand in item.rules.iter().flat_map(|r| [&r.first, &r.second]).flatten() {
        text_fits(&operand.text, "an operand", MAX_VALUE_CHARS)?;
    }
    Ok(())
}

/// The rows of one of the two tables of a Color by Value item: values that fit and colours that are colours.
fn assignments_fit(rows: &[super::Assignment], other: bool) -> Result<(), Problem> {
    if rows.len() > MAX_ASSIGNMENTS {
        return Err(Problem::bad(if other {
            format!("a Color by Value item has at most {MAX_ASSIGNMENTS} color assignments in `other_assignments`")
        } else {
            format!("a Color by Value item has at most {MAX_ASSIGNMENTS} color assignments")
        }));
    }
    for row in rows {
        match &row.matches {
            Matches::Value(value) => text_fits(value, "a value of a color assignment", MAX_VALUE_CHARS)?,
            Matches::Range { from, to } => {
                text_fits(from, "a value of a color assignment", MAX_VALUE_CHARS)?;
                text_fits(to, "a value of a color assignment", MAX_VALUE_CHARS)?;
            }
        }
        if !row.fill.is_empty() && colour_word(&row.fill, "fill", false)?.is_none() {
            return Err(Problem::bad("`fill` must be a color"));
        }
        if let Some(colour) = &row.text_color {
            colour_word(colour, "text_color", true)?;
        }
    }
    Ok(())
}

/// Whether `item` is one a command writes.
pub(crate) fn check_item(item: &Item) -> Result<(), Problem> {
    field_fits(&item.field)?;
    text_fits(&item.tag, "`tag`", MAX_VALUE_CHARS)?;
    if item.kind == ItemType::ColorByValue {
        assignments_fit(&item.assignments, false)?;
        return assignments_fit(&item.other_assignments, true);
    }
    drawn_fits(item)
}

/// Whether `definition` is one `data_graphic.define` and `data_graphic.edit` write, and if not the words they say. An item is named by its place, counted from 1.
pub fn check(definition: &Definition) -> Result<(), Problem> {
    check_name(&definition.name).map_err(Problem::bad)?;
    if definition.items.len() > MAX_ITEMS {
        return Err(Problem::bad(format!("a data graphic holds at most {MAX_ITEMS} items")));
    }
    for (item, n) in definition.items.iter().zip(1_usize..) {
        check_item(item).map_err(|p| Problem { message: format!("item {n}: {why}", why = p.message), ..p })?;
    }
    Ok(())
}
