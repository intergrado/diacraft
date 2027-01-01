//! What a shape's own automatic style carries of tier 2, as a value ([`Tier2`]): the cells, sections and text the reader would not rebuild from the
//! shape's native markup, and the few fields of the shape that are no cell, with their encoding in the attributes of [`super::names`] ([`encode`])
//! and the inverse ([`decode`], [`apply`]).
//!
//! **The fragments** are XML text: a `Sheet` of `Cell` elements (`cells`), a `Sheet` of one `Section` (`s-...`) or a `Text`, in no namespace, written
//! and read by the ShapeSheet codec (`diacraft-sheetxml`), so that whatever a sheet keeps of a cell, a row and a section rides. LibreOffice
//! keeps the escaped value exactly.
//!
//! **Costs.** A fragment is charged by its bytes before it is parsed, parsed within the container's caps for a tree, read by a sheet reader whose
//! budgets are the document's own, and never kept longer than the shape that holds it.
mod bare;
mod blank_ends;
mod glue;
mod let_go;
mod pose_lists;
mod read_state;
mod riding;
mod sheet_overlay;
mod tier2;

pub use riding::text_rides;
use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{Cells, RawNode, Section, ShapeType, Sheet, Text, TextPart};
use diacraft_sheetxml::passthrough::{canonical_u32, raw_element};
use diacraft_sheetxml::{Cx, Scope, price};

use super::as_master;
use super::frame_as_master;
use super::names::{self, Gone};
use super::units::{Of, Units};
use crate::error::OdgError;
use crate::ext::fingerprint::DIGITS;
use crate::read::{ITEM_BYTES, Reader};
pub(crate) use bare::Bare;
pub(crate) use glue::Glue;
pub(crate) use pose_lists::pose_lists;
pub(crate) use read_state::ReadState;
pub(crate) use riding::{Riding, of_new_shape};
pub(crate) use sheet_overlay::overlay;
pub(crate) use tier2::Tier2;

/// The most one attribute of the extension may hold, in bytes: the writer refuses a section past it (the reader reads up to the container's cap, a megabyte).
pub(crate) const MOST_ITEM_BYTES: usize = 512 * 1024;

/// The most attributes of the extension one style is read with: a section each, a fingerprint for each section (tier 3 fingerprints the `Geometry` sections, a
/// subset of them), and the fixed names (seventeen, and the fingerprints of the text, the names, the master's link and geometry and the eleven cells).
pub(crate) const MOST_ATTRIBUTES: usize = 2 * diacraft_doc::MAX_SECTIONS_PER_SHEET + 32;

/// The most glue a segment has: one for each end.
const MOST_GLUE: usize = 2;

/// The state the attribute families of [`decode`] read into.
struct Decode<'a, 'r> {
    r: &'a mut Reader<'r>,
    t: Tier2,
}

// ------------------------------------------------------------------------------------------------------------------ writing

/// The text of `el`, or `None` when it holds a character XML cannot hold.
pub(crate) fn text_of(el: &El) -> Option<String> {
    let mut out = Vec::new();
    diacraft_container::xml::write_element(&mut out, el).ok()?;
    String::from_utf8(out).ok()
}

/// The `Sheet` fragment holding `cells` and `sections`.
pub(crate) fn sheet_fragment(cells: &Cells, sections: &[Arc<Section>]) -> Option<String> {
    let sheet = Sheet { cells: cells.clone(), sections: sections.to_vec(), ..Sheet::default() };
    text_of(&diacraft_sheetxml::build::sheet_only_el("Sheet", &sheet))
}

/// The fragment of a shape's shell: the codec's `shape` element (it declares DiaCraft's namespace itself), as XML text. `None` when it holds a character XML cannot hold.
pub(crate) fn shell_fragment(shell: &diacraft_doc::Shape) -> Option<String> {
    let el = diacraft_sheetxml::model::encode_shape(shell, &mut super::body::NoBlobs).ok()?;
    text_of(&el)
}

/// The `Text` fragment of a text.
pub(crate) fn text_fragment(text: &Text) -> Option<String> {
    let mut children: Vec<Node> = Vec::with_capacity(text.parts.len());
    for part in &text.parts {
        children.push(match part {
            TextPart::Chars(c) => blank_ends::node_of(c),
            TextPart::OdfRaw(_) | TextPart::NativeRaw(_) => continue, // Not written into a tier-2 text yet
            TextPart::Raw(raw) => diacraft_sheetxml::passthrough::node_to_tree(raw),
            TextPart::Cp(ix) => Node::El(marker("cp", *ix, Vec::new())),
            TextPart::Pp(ix) => Node::El(marker("pp", *ix, Vec::new())),
            TextPart::Tp(ix) => Node::El(marker("tp", *ix, Vec::new())),
            TextPart::Fld { ix, text } => Node::El(marker("fld", *ix, vec![Node::Text(text.to_string())])),
            TextPart::Hidden(words) => Node::El(marker("hidden", 0, vec![Node::Text(words.to_string())])),
        });
    }
    text_of(&El { name: "Text".to_owned(), attrs: Vec::new(), children })
}

fn marker(name: &str, ix: u32, children: Vec<Node>) -> El {
    El { name: name.to_owned(), attrs: vec![("IX".to_owned(), ix.to_string())], children }
}

/// What `t` says of where the words of the shape are, or whose they are. A picture that lost its words may still hold a text of no characters: it says that it has none.
fn words_value(t: &Tier2) -> Option<&'static str> {
    if t.no_words {
        Some(names::WORDS_NONE)
    } else if t.image_words {
        Some(names::WORDS_IMAGE)
    } else {
        t.master_words.then_some(names::WORDS_MASTER)
    }
}

/// The attributes of the extension that carry `t`, in the order written (`id`, `name`, `name-u`, `master`, `master-shape`, `as-master`, `frame-as-master`, `type`, `cells`, the sections, `text`, `vsdx`, `foreign`, `markup`,
/// `gone`, `units`, the fingerprints), each as its local name and its value, with no `version`. `None` when something in it cannot be written as text (a character XML cannot hold),
/// and `Err` with the name of an attribute whose value is past [`MOST_ITEM_BYTES`]. A list of units past it is left out: a unit refuses no save.
pub(crate) fn encode(t: &Tier2) -> Result<Option<Vec<(String, String)>>, &'static str> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut put = |local: String, value: String| -> Result<(), &'static str> {
        if value.len() > MOST_ITEM_BYTES {
            return Err("a shape's data past what one attribute of the file holds");
        }
        out.push((local, value));
        Ok(())
    };
    if let Some(id) = t.id {
        put(names::ID.to_owned(), id.to_string())?;
    }
    if let Some(v) = &t.name {
        put(names::NAME.to_owned(), v.clone())?;
    }
    if let Some(v) = &t.name_u {
        put(names::NAME_U.to_owned(), v.clone())?;
    }
    for (name, value) in t.of_the_master() {
        put(name.to_owned(), value)?;
    }
    if let Some(kind) = &t.kind {
        put(names::TYPE.to_owned(), kind.text().unwrap_or_default().to_owned())?;
    }
    if let Some(value) = &t.member_positions {
        put(super::member_positions::ATTR.to_owned(), value.clone())?;
    }
    if let Some(place) = &t.line_place {
        put(super::line_place::ATTR.to_owned(), place.text())?;
    }
    if let Some(value) = words_value(t) {
        put(names::WORDS.to_owned(), value.to_owned())?;
    }
    if t.text_end {
        put(names::TEXT_END.to_owned(), names::TEXT_END_LF.to_owned())?;
    }
    if !t.cells.is_empty() {
        let Some(text) = sheet_fragment(&t.cells, &[]) else { return Ok(None) };
        put(names::CELLS.to_owned(), text)?;
    }
    for (key, held) in super::section_twins::by_key(&t.sections) {
        let Some(text) = sheet_fragment(&Cells::new(), &held) else { return Ok(None) };
        put(names::section_attr(&key), text)?;
    }
    if let Some(text) = &t.text {
        let Some(text) = text_fragment(text) else { return Ok(None) };
        put(names::TEXT.to_owned(), text)?;
    }
    if let Some(shell) = &t.vsdx {
        let Some(text) = shell_fragment(shell) else { return Ok(None) };
        put(names::VSDX.to_owned(), text)?;
    }
    if let Some(foreign) = &t.foreign {
        let holder = diacraft_doc::Shape { foreign: Some(Arc::new(foreign.clone())), ..diacraft_doc::Shape::default() };
        let Some(text) = shell_fragment(&holder) else { return Ok(None) };
        put(names::FOREIGN.to_owned(), text)?;
    }
    if let Some(markup) = &t.markup {
        let Some(text) = shell_fragment(&super::shell::markup_shell(markup)) else { return Ok(None) };
        put(names::MARKUP.to_owned(), text)?;
    }
    if !t.connects.is_empty() {
        put(names::CONNECTS.to_owned(), t.connects.iter().map(Glue::token).collect::<Vec<_>>().join(" "))?;
    }
    if !t.gone.is_empty() {
        put(names::GONE.to_owned(), t.gone.iter().map(Gone::token).collect::<Vec<_>>().join(" "))?;
    }
    let units = t.units.text();
    if !units.is_empty() && units.len() <= MOST_ITEM_BYTES {
        put(crate::ext::units::ATTR.to_owned(), units)?;
    }
    if let Some(record) = &t.inherited_extrusion {
        put(names::INHERITED_EXTRUSION.to_owned(), record.clone())?;
    }
    for (local, value) in &t.fps {
        put(local.clone(), value.clone())?;
    }
    t.say_whose_block(&mut out);
    Ok(Some(out))
}

// ------------------------------------------------------------------------------------------------------------------ reading

/// The tree of a fragment, parsed within the caps, its bytes charged first.
fn parse_fragment(r: &mut Reader<'_>, text: &str) -> Result<Option<El>, OdgError> {
    r.take_bytes(text.len())?;
    let mut limits = r.limits.container.xml.clone();
    limits.max_nodes = limits.max_nodes.min(r.limits.max_read_xml_nodes);
    Ok(r.data_tree(text, &limits)?.ok())
}

/// Reads a `Sheet` fragment through the document's sheet reader and charges the reader's totals for what it spent: its cells against the cap of cells, and **the larger of the steps it took and of the
/// bytes it priced the model it made at**, beyond what the fragment's text paid. Gives the items that pay for the nodes of the map of the sheet's own cells beside it. The steps take no memory, and the bytes hold every cell already, with its place in its map, its value and its
/// formula's tree: a cell of a formula of 5,000 arguments keeps 280 KB for the 10 KB of its text. The sheet reader prices what it makes as the VSDX reader does, with its margin, and
/// `integration-tests/crates/odg/it/read/memory_counted.rs` holds the charge to what the model takes.
fn read_sheet_fragment(r: &mut Reader<'_>, text: &str) -> Result<Option<(Sheet, usize)>, OdgError> {
    let Some(el) = parse_fragment(r, text)? else { return Ok(None) };
    if el.name != "Sheet" {
        return Ok(None);
    }
    let (before, kept_before) = (r.ext.sheets.stats(), r.ext.sheets.kept_for_later_bytes());
    let sc = Scope::<Bare>::empty().enter(&el);
    let read = {
        let state = &mut r.ext;
        let mut cx = Cx::new(&mut state.notes, "the extension");
        state.sheets.read_sheet_only(&mut cx, &el, &sc)
    };
    let mut sheet = read.map_err(sheet_limit)?;
    let after = r.ext.sheets.stats();
    r.count_cells(after.cells.saturating_sub(before.cells))?;
    let steps = after.items.saturating_sub(before.items);
    let made = usize::try_from(after.bytes.saturating_sub(before.bytes)).unwrap_or(usize::MAX);
    let items = |made: usize| steps.max(made.saturating_sub(crate::read::cost::text(text.len())).div_ceil(ITEM_BYTES));
    r.take_items(items(made))?;
    let made = made.saturating_sub(share_rows(r, &mut sheet, made, items));
    let nodes = usize::try_from(price::with_margin(price::cells_map_bytes(sheet.cells.len()))).unwrap_or(usize::MAX);
    let nodes = items(made).saturating_sub(items(made.saturating_sub(nodes)));
    // The formulas, the orders of cells and the short words that the sheet reader keeps from here on are shared by the shapes after this one.
    let kept = r.ext.sheets.kept_for_later_bytes().saturating_sub(kept_before);
    r.holds_for_later(usize::try_from(kept).unwrap_or(usize::MAX).div_ceil(ITEM_BYTES));
    Ok(Some((sheet, nodes)))
}

/// Gives `sheet`, just read, the rows that shapes before it said alike, and gives back what paid for those it lets go of: `items` says the items that so many bytes `made` are charged. Gives the bytes let go of.
fn share_rows(r: &mut Reader<'_>, sheet: &mut Sheet, made: usize, items: impl Fn(usize) -> usize) -> usize {
    let held = r.ext.rows.held();
    let let_go = usize::try_from(r.ext.rows.share_sections(&mut sheet.sections, price::row_at_least)).unwrap_or(0);
    let left = items(made.saturating_sub(let_go));
    r.give_back(items(made).saturating_sub(left));
    if r.ext.rows.held() > held {
        // The rows that are new are held for the shapes after this one, and are a part of what is left.
        r.holds_for_later(left);
    }
    let_go
}

/// Reads a shape's shell from its fragment through the codec, within the room the reader has left (it spends the reader's items and bytes), and **its depth the codec's own** (a kept element a
/// shape's data holds is as deep as the codec writes one). `None` for a fragment that does not read, with a note.
fn read_shell_fragment(r: &mut Reader<'_>, text: &str, what: &str) -> Result<Option<diacraft_doc::Shape>, OdgError> {
    r.take_bytes(text.len())?;
    let mut limits = super::docfile::parse_limits(r.limits);
    limits.max_nodes = limits.max_nodes.min(r.limits.max_read_xml_nodes);
    let Ok(el) = r.data_tree(text, &limits)? else {
        r.warn("diacraft_tier2_unreadable", || format!("a shape's DiaCraft {what} does not read, and is left out"));
        return Ok(None);
    };
    let shape = super::body::decode_in_at(r, &format!("a shape's DiaCraft {what}"), |budget, notes| {
        diacraft_sheetxml::model::decode_shape(&el, &super::body::NoBlobs, budget, notes)
    })?;
    Ok(shape)
}

fn sheet_limit(e: diacraft_sheetxml::LimitError) -> OdgError {
    OdgError::TooComplex { what: e.kind.what(), max: e.max }
}

/// A `Text` fragment as a text: characters, comments, instructions and unknown elements kept, the four markers read.
pub(crate) fn read_text_fragment(r: &mut Reader<'_>, text: &str) -> Result<Option<Text>, OdgError> {
    let Some(el) = parse_fragment(r, text)? else { return Ok(None) };
    if el.name != "Text" {
        return Ok(None);
    }
    let mut parts: Vec<TextPart> = Vec::new();
    for node in &el.children {
        r.take_items(1)?;
        parts.push(match node {
            Node::Text(t) | Node::CData(t) => TextPart::Chars(Arc::from(t.as_str())),
            Node::Comment(c) => TextPart::Raw(RawNode::Comment(Arc::from(c.as_str()))),
            Node::Pi { target, data } => TextPart::Raw(RawNode::Pi { target: Arc::from(target.as_str()), data: Arc::from(data.as_str()) }),
            Node::El(child) => match marker_of(child) {
                Some(part) => part,
                None => {
                    r.take_items(crate::read::elements::shapes::element_cost(child).saturating_sub(1))?;
                    TextPart::Raw(RawNode::Element(raw_element(child)))
                }
            },
        });
    }
    let read = parts.len();
    let parts = blank_ends::drawn(parts, &el.children);
    r.take_items(parts.len().saturating_sub(read))?;
    Ok(Some(Text { parts, ..Default::default() }))
}

fn marker_of(el: &El) -> Option<TextPart> {
    let ix = match el.attrs.as_slice() {
        [(k, v)] if k == "IX" => canonical_u32(v)?,
        _ => return None,
    };
    let plain = el.children.iter().all(|n| matches!(n, Node::Text(_) | Node::CData(_)));
    match el.name.as_str() {
        "cp" if el.children.is_empty() => Some(TextPart::Cp(ix)),
        "pp" if el.children.is_empty() => Some(TextPart::Pp(ix)),
        "tp" if el.children.is_empty() => Some(TextPart::Tp(ix)),
        "fld" if plain => Some(TextPart::Fld { ix, text: Arc::from(el.text()) }),
        "hidden" if plain && ix == 0 => Some(TextPart::Hidden(Arc::from(el.text()))),
        _ => None,
    }
}

/// The units a value lists, its bytes and tokens charged first. A list past [`MOST_ITEM_BYTES`] and a token that does not read are left out, with a warning.
pub(crate) fn read_units(r: &mut Reader<'_>, value: &str) -> Result<Units, OdgError> {
    let (units, left_out) = if value.len() > MOST_ITEM_BYTES {
        (Units::default(), 1)
    } else {
        r.take_bytes(value.len())?;
        r.take_items(value.split_ascii_whitespace().count())?;
        Units::parse(value)
    };
    if left_out > 0 {
        r.warn("diacraft_tier2_unreadable", || "a unit of a length in DiaCraft's data does not read, and is left out".to_owned());
    }
    Ok(units)
}

/// The record of an inherited extrusion as the attribute has it; a longer value is no record of this build's.
fn read_record(r: &mut Reader<'_>, value: &str) -> Result<Option<String>, OdgError> {
    if value.len() > crate::extrusion::MOST_RECORD_BYTES {
        return Ok(None);
    }
    charged_copy(r, value).map(Some)
}

/// A copy of an attribute's value, its bytes charged first: a style's attributes are copied for each shape that takes them.
fn charged_copy(r: &mut Reader<'_>, value: &str) -> Result<String, OdgError> {
    r.take_bytes(value.len())?;
    Ok(value.to_owned())
}

/// Charges an attribute's name that is about to be copied: the item an attribute costs covers a short one.
fn charge_name(r: &mut Reader<'_>, name: &str) -> Result<(), OdgError> {
    r.take_bytes(name.len().saturating_sub(ITEM_BYTES / 2))
}

/// The first `most` tokens of a list, each an item of the read's budget, and the bytes walked to them that those items do not cover: a list of white space alone is
/// walked to its end by each shape that takes the style that holds it.
fn charged_tokens<'v>(r: &mut Reader<'_>, value: &'v str, most: usize) -> Result<std::iter::Take<std::str::SplitAsciiWhitespace<'v>>, OdgError> {
    let tokens = value.split_ascii_whitespace().take(most);
    let (mut count, mut walked) = (0usize, 0usize);
    for token in tokens.clone() {
        count += 1;
        walked = token.as_ptr().addr() - value.as_ptr().addr() + token.len();
    }
    if count < most {
        walked = value.len();
    }
    r.take_items(count)?;
    r.take_bytes(walked.saturating_sub(count.saturating_mul(ITEM_BYTES / 2)))?;
    Ok(tokens)
}

/// What a style's attributes of the extension say, read: the pairs are the local names and values of the owned attributes ([`names::owned`]). A value that
/// does not read is a warning and is left out, never an error (a file edited by hand, or by a newer DiaCraft, is read as far as it can be): only a cap passed is one.
pub(crate) fn decode(r: &mut Reader<'_>, pairs: &[(String, String)]) -> Result<Tier2, OdgError> {
    // The formulas parsed before are paid for first: what an attribute is charged is its own then.
    r.take_items(0)?;
    let mut state = Decode { r, t: Tier2::default() };
    for (local, value) in pairs {
        let before = state.r.report.work.items;
        attribute(&mut state, local, value)?;
        if let_go::is_let_go(local) {
            let items = state.r.report.work.items.saturating_sub(before);
            state.t.said_items = state.t.said_items.saturating_add(usize::try_from(items).unwrap_or(0));
        }
    }
    state.t.said_items = state.t.said_items.saturating_add(let_go::tokens_let_go(&state.t.units));
    Ok(state.t)
}

/// One attribute of the extension.
fn attribute(state: &mut Decode<'_, '_>, local: &str, value: &str) -> Result<(), OdgError> {
    if local == crate::ext::units::ATTR {
        state.t.units = read_units(state.r, value)?;
    } else if !(identity(state, local, value)?
        || fragments(state, local, value)?
        || glue_and_gone(state, local, value)?
        || fingerprints(state, local, value)?
        || sections(state, local, value)?)
    {
        state.r.keep("diacraft_attribute");
    }
    Ok(())
}

/// Identity and the shape's own fields: `id`, `name`, `name-u`, `master`, `master-shape`, `as-master`, `frame-as-master`, `type`, the member positions, the place of a line in a group, the place of the words, the line break that ends them and the inherited extrusion.
fn identity(state: &mut Decode<'_, '_>, local: &str, value: &str) -> Result<bool, OdgError> {
    let Decode { r, t } = state;
    match local {
        names::ID => t.id = canonical_u32(value),
        names::NAME => t.name = Some(charged_copy(r, value)?),
        names::NAME_U => t.name_u = Some(charged_copy(r, value)?),
        names::MASTER => t.master = canonical_u32(value),
        names::MASTER_SHAPE => t.master_shape = canonical_u32(value),
        names::AS_MASTER => t.as_master = as_master::read(r, value)?,
        names::FRAME_AS_MASTER => t.frame_as_master = frame_as_master::read(r, value)?,
        // Only a guide is carried: any other kind is a kind the reader gives from the markup, and is left out with a warning.
        names::TYPE => match value {
            "Guide" => t.kind = Some(ShapeType::Guide),
            _ => r.warn("diacraft_tier2_unreadable", || "a shape's DiaCraft type is not one this build reads, and is left out".to_owned()),
        },
        super::member_positions::ATTR => {
            // The recognised encoding is bounded. A malformed or newer record supplies no position evidence.
            if value.len() <= 256 {
                t.member_positions = Some(charged_copy(r, value)?);
            }
        }
        // A record of another version, or none at all, is left out: the ends say the place then.
        super::line_place::ATTR => t.line_place = super::line_place::LinePlace::parse(value),
        names::WORDS | names::TEXT_END | names::TEXT_BLOCK => t.take_word(local, value),
        // Read as it is, and judged by the reader of the shape (`read::elements::extrude`).
        names::INHERITED_EXTRUSION => t.inherited_extrusion = read_record(r, value)?,
        _ => return Ok(false),
    }
    Ok(true)
}

/// The fragments: the cells, the text, the VSDX data, the foreign data and the kept markup.
fn fragments(state: &mut Decode<'_, '_>, local: &str, value: &str) -> Result<bool, OdgError> {
    let Decode { r, t } = state;
    match local {
        names::CELLS => match read_sheet_fragment(r, value)? {
            Some((sheet, nodes)) => {
                t.map_nodes = nodes;
                for (name, cell) in sheet.cells {
                    t.cells.entry(name).or_insert(cell);
                }
            }
            None => r.warn("diacraft_tier2_unreadable", || "a shape's DiaCraft cells do not read, and are left out".to_owned()),
        },
        names::TEXT => match read_text_fragment(r, value)? {
            Some(text) => t.text = Some(text),
            None => r.warn("diacraft_tier2_unreadable", || "a shape's DiaCraft text does not read, and is left out".to_owned()),
        },
        names::VSDX => {
            if let Some(shell) = read_shell_fragment(r, value, "data")? {
                t.vsdx = Some(Arc::new(shell));
            }
        }
        names::FOREIGN => {
            if let Some(shell) = read_shell_fragment(r, value, "foreign data")? {
                match shell.foreign {
                    Some(foreign) => t.foreign = Some(Arc::unwrap_or_clone(foreign)),
                    None => r.warn("diacraft_tier2_unreadable", || "a shape's DiaCraft foreign data holds none, and is left out".to_owned()),
                }
            }
        }
        names::MARKUP => {
            if let Some(shell) = read_shell_fragment(r, value, "markup")? {
                match super::shell::markup_of(&shell) {
                    Some(markup) => t.markup = Some(markup),
                    None => r.warn("diacraft_tier2_unreadable", || "a shape's DiaCraft markup holds none, and is left out".to_owned()),
                }
            }
        }
        _ => return Ok(false),
    }
    Ok(true)
}

/// The glue and the gone tokens: the ends the element cannot say, and what the reader rebuilt and the model does not have.
fn glue_and_gone(state: &mut Decode<'_, '_>, local: &str, value: &str) -> Result<bool, OdgError> {
    let Decode { r, t } = state;
    match local {
        // The glue of an end the element cannot say: at most one for each end, and a token that reads as none is left out with a warning.
        names::CONNECTS => {
            for token in charged_tokens(r, value, MOST_GLUE)? {
                match Glue::parse(token) {
                    Some(glue) if !t.connects.iter().any(|g| g.begin == glue.begin) => t.connects.push(glue),
                    _ => r.warn("diacraft_tier2_unreadable", || {
                        "a token of a shape's DiaCraft glue names none, or a second end, and is left out".to_owned()
                    }),
                }
            }
        }
        names::GONE => {
            for token in charged_tokens(r, value, MOST_ATTRIBUTES * 4)? {
                match Gone::parse(token) {
                    Some(g) => t.gone.push(g),
                    None => {
                        r.warn("diacraft_tier2_unreadable", || "a token of a shape's DiaCraft removals names nothing, and is left out".to_owned())
                    }
                }
            }
        }
        _ => return Ok(false),
    }
    Ok(true)
}

/// The fingerprints of tier 3: read as they are, and judged by the reader of the shape (`tier3::judge`): decoding says nothing of them.
fn fingerprints(state: &mut Decode<'_, '_>, local: &str, value: &str) -> Result<bool, OdgError> {
    if super::fingerprint::Key::parse(local).is_none() {
        return Ok(false);
    }
    state.r.take_items(1)?;
    charge_name(state.r, local)?;
    // A fingerprint is [`DIGITS`] digits: a longer value reads as none whatever it says, and is not copied.
    let value = if value.len() > DIGITS { "?" } else { value };
    state.t.fps.insert(local.to_owned(), value.to_owned());
    Ok(true)
}

/// The sections, each key named by its attribute's local name and holding the sections of the key its name says.
fn sections(state: &mut Decode<'_, '_>, local: &str, value: &str) -> Result<bool, OdgError> {
    let Decode { r, t } = state;
    charge_name(r, local)?;
    let Some(key) = names::section_of_attr(local) else { return Ok(false) };
    match read_sheet_fragment(r, value)? {
        Some((sheet, _)) => {
            let before = t.sections.len();
            t.sections.extend(sheet.sections.into_iter().filter(|s| s.name == key.name && s.ix == key.ix));
            if t.sections.len() == before {
                r.warn("diacraft_tier2_unreadable", || "a shape's DiaCraft section holds another section than its name says".to_owned());
            }
        }
        None => r.warn("diacraft_tier2_unreadable", || "a shape's DiaCraft section does not read, and is left out".to_owned()),
    }
    Ok(true)
}

// ------------------------------------------------------------------------------------------------------------------ applying

/// [`decode`] for a caller that has no read in hand (the writer, which reads what a style carries to edit it): a read of its own, under `limits` but for the
/// items, of which it has `room` at most, which is what the save has left of the budget of all its decodes (a read of each style
/// with a budget of its own would let a save of many styles pass any cap). Gives what it read and the items the read took.
pub(crate) fn decode_free(limits: &crate::limits::Limits, room: u64, pairs: &[(String, String)]) -> Result<(Tier2, u64), OdgError> {
    let mut own = limits.clone();
    own.max_items = usize::try_from(room).unwrap_or(usize::MAX).min(limits.max_items);
    let mut r = Reader::new(&own);
    let tier2 = decode(&mut r, pairs)?;
    Ok((tier2, r.report.work.items))
}

/// Puts a tier 2 over what the reader rebuilt: the units of the rebuilt lengths first (what is carried keeps its own), then removals, cells, sections, names, master links and text.
pub(crate) fn apply(mut t: Tier2, shape: &mut diacraft_doc::Shape, sheet: &mut Sheet) -> Result<(), OdgError> {
    if t.as_master.is_some() {
        t.units.apply_beside_the_masters(sheet);
    } else {
        t.units.apply(sheet, Of::Shape);
    }
    frame_as_master::settle(&mut t, sheet);
    for gone in &t.gone {
        match gone {
            Gone::Name => shape.name = None,
            Gone::NameU => shape.name_u = None,
            Gone::Text => shape.text = None,
            Gone::Cell(_) | Gone::Section(_) => {}
        }
    }
    super::said_cap::take_out(&t, sheet);
    overlay(sheet, t.cells, t.sections, &t.gone)?;
    if let Some(v) = t.name {
        shape.name = Some(Arc::from(v));
    }
    if let Some(v) = t.name_u {
        shape.name_u = Some(Arc::from(v));
    }
    if t.master.is_some() {
        shape.master = t.master;
    }
    if t.master_shape.is_some() {
        shape.master_shape = t.master_shape;
    }
    if let Some(text) = t.text {
        shape.text = Some(Arc::new(text));
    }
    // The VSDX data: the shell's, over what the markup and the rest of the extension gave (the text first, since the shell puts the text's slot).
    if let Some(shell) = &t.vsdx {
        super::shell::apply(shape, sheet, shell);
    }
    if let Some(foreign) = &t.foreign {
        super::shell::apply_foreign(shape, foreign);
    }
    if let Some(kind) = t.kind {
        shape.kind = kind;
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/ext/payload/tests.rs"]
mod tests;
