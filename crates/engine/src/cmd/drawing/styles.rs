//! `style.list`, `style.add`, `style.set`, `style.delete` and `style.apply`: the styles of Define Styles and Drawing Explorer.

use serde_json::{Map, Value, json};

use crate::cmd::format::shape_format_of;
use crate::cmd::params::{optional_bool, optional_whole, page_for, required_ids};
use crate::cmd::{CommandSpec, find_command, has_document, optional_text, param_keys, parse_text_format, required_text, required_u32};
use crate::draw::sheet::styles::{StyleChange, add_style, apply_style, change_style, delete_style, format_style, list_styles};
use crate::draw::{checked_name, same_name};
use crate::error::{Result, bad, shown};
use crate::formatting::{ShapeFormat, TextFormat};
use crate::{Session, undo_label};

const ADD: &str = "style.add";
const SET: &str = "style.set";
const DELETE: &str = "style.delete";
const APPLY: &str = "style.apply";

/// The keys of `shape.format` and of `text.format` that name shapes, pages, steps or ranges, which a style has none of, and the pattern masters, which the style's sheet does not take.
const NOT_A_STYLES: [&str; 11] = [
    "ids",
    "page",
    "label",
    "id",
    "start",
    "end",
    "pattern_stencil",
    "fill_pattern_master",
    "line_pattern_master",
    "begin_arrow_master",
    "end_arrow_master",
];

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(query "style.list", "Styles", ["Developer", "Show/Hide"], None, "none", has_document, list),
        cmd!(
            "style.add",
            "Add Style",
            ["Developer", "Show/Hide"],
            None,
            "name: text, the name of the new style, trimmed, 1 to 255 characters with no control character, which no style holds in any case; \
             based_on: whole number, optional, the id of the style it is based on (default 0, No Style); \
             includes_text: true or false, optional, whether the style defines text (default true); \
             includes_line: true or false, optional, whether it defines lines (default true); \
             includes_fill: true or false, optional, whether it defines fill (default true); \
             hidden: true or false, optional, whether it is left out of the lists that offer styles (default false); \
             shape_format: object, optional, the line and fill it is given, keys as shape.format takes them but for the shapes and the pattern masters; \
             text_format: object, optional, the letters and paragraphs it is given, keys as text.format takes them but for the shapes and ranges. \
             One undo step named Define Styles",
            has_document,
            add
        ),
        cmd!(
            "style.set",
            "Change Style",
            ["Developer", "Show/Hide"],
            None,
            "id: whole number, the id of the style to change; \
             based_on: whole number, optional, the id of the style it is based on, which is neither itself nor one based on it; \
             includes_text: true or false, optional, whether the style defines text; \
             includes_line: true or false, optional, whether it defines lines; \
             includes_fill: true or false, optional, whether it defines fill; \
             hidden: true or false, optional, whether it is left out of the lists that offer styles; \
             shape_format: object, optional, the line and fill it is given, keys as shape.format takes them but for the shapes and the pattern masters; \
             text_format: object, optional, the letters and paragraphs it is given, keys as text.format takes them but for the shapes and ranges. \
             One undo step named Define Styles",
            has_document,
            set
        ),
        cmd!(
            "style.delete",
            "Delete Style",
            ["Developer", "Show/Hide"],
            None,
            "id: whole number, the id of the style to delete, which is no built-in one. The shapes and styles that have it take the style it was based on and keep their own formatting. \
             One undo step named Define Styles",
            has_document,
            delete
        ),
        cmd!(
            "style.apply",
            "Apply Style",
            ["Developer", "Show/Hide"],
            None,
            "id: whole number, optional, the id of the style to give. Give id or name; \
             name: text, optional, the name of the style to give instead of its id, in any case; \
             ids: array of whole numbers, the shapes that take it, a group with its members; \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes); \
             preserve: true or false, optional, whether the shapes keep their own formatting of text, line and fill (default true). One undo step named Define Styles",
            has_document,
            apply
        ),
    ]
}

/// → `{styles: [{id, name, based_on, text, line, fill, hidden, built_in}]}`.
fn list(s: &mut Session, _p: &Value) -> Result<Value> {
    let doc = s.document_or("style.list")?;
    let styles: Vec<Value> = list_styles(doc)
        .into_iter()
        .map(|info| {
            json!({ "id": info.id, "name": info.name, "based_on": info.based_on, "text": info.text, "line": info.line, "fill": info.fill,
                    "hidden": info.hidden, "built_in": info.built_in })
        })
        .collect();
    Ok(json!({ "styles": styles }))
}

/// What a call asks of the style's parent, what it includes and whether it is hidden.
fn change_of(p: &Value, cmd: &str) -> Result<StyleChange> {
    Ok(StyleChange {
        based_on: optional_whole(p, "based_on", cmd)?,
        text: optional_bool(p, "includes_text", cmd)?,
        line: optional_bool(p, "includes_line", cmd)?,
        fill: optional_bool(p, "includes_fill", cmd)?,
        hidden: optional_bool(p, "hidden", cmd)?,
    })
}

/// The object `p` gives for `key`, with every key one that the command `of` takes of a style; none when it gives none.
fn object_for<'a>(p: &'a Value, key: &str, of: &str, cmd: &str) -> Result<Option<&'a Value>> {
    let given = match p.get(key) {
        None | Some(Value::Null) => return Ok(None),
        Some(given) => given,
    };
    let map: &Map<String, Value> = given.as_object().ok_or_else(|| bad(cmd, format!("`{key}` must be an object")))?;
    let keys = find_command(of).and_then(|spec| param_keys(spec.params).ok()).unwrap_or_default();
    if let Some(other) = map.keys().find(|k| NOT_A_STYLES.contains(&k.as_str()) || !keys.contains(&k.as_str())) {
        return Err(bad(cmd, format!("`{key}` takes the keys of {of}, not `{}`", shown(other))));
    }
    Ok(Some(given))
}

/// The line, fill and text formats a call gives a style, checked before anything is written.
fn formats_of(s: &mut Session, p: &Value, cmd: &str) -> Result<(Option<ShapeFormat>, Option<TextFormat>)> {
    let shape = object_for(p, "shape_format", "shape.format", cmd)?;
    let text = object_for(p, "text_format", "text.format", cmd)?;
    let shape = match shape {
        Some(object) => {
            let page = s.document_or(cmd)?.pages.iter().next().map(|page| page.id).ok_or_else(|| bad(cmd, "the drawing has no page"))?;
            // No key of a pattern master gets here, so nothing waits to come from a stencil file.
            Some(shape_format_of(s, object, page, cmd)?.0)
        }
        None => None,
    };
    let text = text.map(parse_text_format).transpose()?;
    Ok((shape, text))
}

/// → `{id, name}`.
fn add(s: &mut Session, p: &Value) -> Result<Value> {
    let name = checked_name(required_text(p, "name", ADD)?).map_err(|why| bad(ADD, why))?.to_owned();
    let change = change_of(p, ADD)?;
    let (shape, text) = formats_of(s, p, ADD)?;
    s.edit(undo_label::DEFINE_STYLES, |doc| {
        let id = add_style(doc, &name, &change).map_err(|e| e.into_engine(ADD))?;
        format_style(doc, id, shape.as_ref(), text.as_ref()).map_err(|e| e.into_engine(ADD))?;
        Ok(json!({ "id": id, "name": name }))
    })
}

/// → `{id}`.
fn set(s: &mut Session, p: &Value) -> Result<Value> {
    let id = required_u32(p, "id", SET)?;
    let change = change_of(p, SET)?;
    let (shape, text) = formats_of(s, p, SET)?;
    s.edit(undo_label::DEFINE_STYLES, |doc| {
        change_style(doc, id, &change).map_err(|e| e.into_engine(SET))?;
        if shape.is_some() || text.is_some() {
            format_style(doc, id, shape.as_ref(), text.as_ref()).map_err(|e| e.into_engine(SET))?;
        }
        Ok(json!({ "id": id }))
    })
}

/// → `{id, shapes, styles}`: how many shapes, of pages and masters, and styles took the parent.
fn delete(s: &mut Session, p: &Value) -> Result<Value> {
    let id = required_u32(p, "id", DELETE)?;
    s.edit(undo_label::DEFINE_STYLES, |doc| {
        let deleted = delete_style(doc, id).map_err(|e| e.into_engine(DELETE))?;
        Ok(json!({ "id": id, "shapes": deleted.shapes, "styles": deleted.styles }))
    })
}

/// The style that `id` or `name` says, one of them.
fn style_named(s: &Session, p: &Value) -> Result<u32> {
    match (optional_whole(p, "id", APPLY)?, optional_text(p, "name", APPLY)?) {
        (Some(id), None) => Ok(id),
        (None, Some(name)) => {
            let styles = list_styles(s.document_or(APPLY)?);
            let found = styles.iter().find(|style| same_name(Some(&style.name), name));
            found.map(|style| style.id).ok_or_else(|| bad(APPLY, format!("there is no style {}", shown(name))))
        }
        _ => Err(bad(APPLY, "give one of id and name")),
    }
}

/// → `{page, changed}`: how many shapes changed.
fn apply(s: &mut Session, p: &Value) -> Result<Value> {
    let id = style_named(s, p)?;
    let ids = required_ids(p, "ids", APPLY)?;
    let preserve = optional_bool(p, "preserve", APPLY)?.unwrap_or(true);
    let page = page_for(s.document_or(APPLY)?, optional_whole(p, "page", APPLY)?, &ids, APPLY)?;
    // A shape with LockFormat is passed over and listed.
    let (ids, passed) = crate::cmd::protect::formattable(s, page, &ids, APPLY)?;
    let mut out = s.edit(undo_label::DEFINE_STYLES, |doc| {
        let changed = apply_style(doc, page, &ids, id, preserve).map_err(|e| e.into_engine(APPLY))?;
        Ok(json!({ "page": page, "changed": changed }))
    })?;
    crate::cmd::protect::note(&passed, "styled", &mut out);
    Ok(out)
}
