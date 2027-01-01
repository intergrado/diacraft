//! `meta.xml` and a flat drawing's `office:meta` written from the model.
//!
//! [`write()`] makes the part and [`flat_element`] the element of a flat drawing, both of the same children ([`children`]): the title, the fields of
//! [`DocProps`] both formats say, each user-defined property, and the fields the reader kept whole ([`diacraft_doc::OdfDoc::meta`]) at their places: typed fields in the schema's order, a kept node after the number of typed fields it came after
//! (`read/kept/keep.rs`). Only a field with a value is written. The generator the model holds is kept while the content is unchanged,
//! DiaCraft's replaces it otherwise, and the dates are the model's: the writer reads no clock. A user-defined property from a VSDX file takes
//! its name, its value and the nearest ODF type ([`odf_custom`]); [`odf_props`] and [`held_props`] give what a read of the file gives back.
//!
//! The root of the part keeps the model's attributes, and each namespace the writer's names are in gets a prefix ([`super::ensure_declarations`]): the one the root binds to it
//! already, else the usual one, else the usual one with a number, so that a root that binds a usual prefix to something else is written and keeps it. The kept
//! nodes are bounded by [`super::bounded`] before a tree is made of them.

use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{CustomProp, DIACRAFT_URN, DocProps, Document, Format, Placed, RawNode, is_program_property};

use super::{Declared, WORDS_NAMES, WORDS_SMALL_PART, bounded, ensure_declarations, name, root_of, set_version};
use crate::limits::Limits;
use crate::package::base::VERSION;
use crate::read::values::units::date_time;
use crate::write::{GENERATOR, WriteError, WriteWork};

use crate::ns::{DC as DC_URI, META as META_URI, OFFICE as OFFICE_URI};

/// The name of the part.
pub(crate) const PART: &str = "meta.xml";

/// The prefixes the root gives the namespaces the names of the children are in.
struct Prefixes<'a> {
    meta: &'a str,
    dc: &'a str,
    /// DiaCraft's, which only a summary property takes a name in.
    dia: &'a str,
}

/// `office:meta` of a flat drawing as the model says it.
pub(in crate::write) struct FlatElement {
    /// The element, whole.
    pub(in crate::write) text: String,
    /// The declarations its names need that the root lacks, each as the attribute's name and the namespace.
    pub(in crate::write) declared: Vec<(String, String)>,
}

/// The children of `office:meta`, and how many items of a tree the ones made from the model's fields come to (an element, an attribute and a text are one each).
struct Children {
    nodes: Vec<Node>,
    made_items: usize,
}

/// The ODF type nearest to a VSDX property's type, read by its local name (`vt:i4` as `i4`): strings are strings, numbers floats, truth values booleans and times (`filetime`) dates; any
/// other type (a blob) is a string, which holds its text exactly.
fn odf_type(vsdx: &str) -> &'static str {
    let local = vsdx.rsplit(':').next().unwrap_or(vsdx);
    match local.to_ascii_lowercase().as_str() {
        "filetime" | "date" => "date",
        "i1" | "i2" | "i4" | "i8" | "int" | "ui1" | "ui2" | "ui4" | "ui8" | "uint" | "r4" | "r8" | "decimal" | "float" | "double" | "number"
        | "cy" => "float",
        "bool" | "boolean" => "boolean",
        _ => "string",
    }
}

/// A user-defined property as `meta.xml` says it, and as the reader gives it back: an ODF property is as it is; a VSDX one is an ODF one with the type and the value
/// [`odf_value`] gives and none of VSDX's own attributes.
pub(crate) fn odf_custom(prop: &CustomProp) -> CustomProp {
    match prop.format {
        Format::Odf => prop.clone(),
        Format::Vsdx | Format::Native => {
            let (value_type, value) = odf_value(&prop.value_type, &prop.value);
            CustomProp {
                format: Format::Odf,
                name: Arc::clone(&prop.name),
                value_type: Arc::from(value_type),
                value,
                raw: diacraft_doc::RawAttrs::new(),
            }
        }
    }
}

/// The ODF type and the value of a VSDX property of the type `vsdx` that holds `value`. The nearest type ([`odf_type`]) takes a value that is one of it, written
/// as ODF writes it: trimmed, a truth value as `true` or `false`. Any other text is a string, which holds it exactly: a file that says `date` for a text that is
/// none is not valid.
fn odf_value(vsdx: &str, value: &Arc<str>) -> (&'static str, Arc<str>) {
    let kind = odf_type(vsdx);
    let trimmed = value.trim();
    let written = match kind {
        "date" => is_odf_date(trimmed).then_some(trimmed),
        "float" => trimmed.parse::<f64>().is_ok_and(f64::is_finite).then_some(trimmed),
        "boolean" => match trimmed {
            "true" | "1" => Some("true"),
            "false" | "0" => Some("false"),
            _ => None,
        },
        _ => None,
    };
    match written {
        Some(text) if text == &**value => (kind, Arc::clone(value)),
        Some(text) => (kind, Arc::from(text)),
        None => ("string", Arc::clone(value)),
    }
}

/// Whether `text` is a date or a date and time as ODF takes it (XML Schema's, with a year of four digits). The calendar and the form are
/// [`date_time`]'s; XML Schema also has no year 0000 and no time zone past fourteen hours.
fn is_odf_date(text: &str) -> bool {
    !text.starts_with("0000") && zone_is_one(text) && date_time(text, false).is_some()
}

/// Whether the time zone `text` ends with, if it ends with one, is at most 14:00 either way.
fn zone_is_one(text: &str) -> bool {
    let zone = text.len().checked_sub(6).and_then(|at| text.get(at..)).and_then(|z| z.strip_prefix(['+', '-'])).and_then(|z| z.split_once(':'));
    let Some((hours, minutes)) = zone else { return true };
    match (hours.parse::<u8>(), minutes.parse::<u8>()) {
        (Ok(hours), Ok(minutes)) => (hours < 14 && minutes < 60) || (hours == 14 && minutes == 0),
        _ => false,
    }
}

/// Whether a user-defined property goes into the file: every one but what a program writes for itself into a file of another format. One the `.odg` held itself stays.
fn goes_along(prop: &CustomProp) -> bool {
    prop.format == Format::Odf || !is_program_property(&prop.name)
}

/// The user-defined properties as `meta.xml` says them: those that [`goes_along`], as [`odf_custom`] makes them.
pub(crate) fn written(custom: &[CustomProp]) -> impl Iterator<Item = CustomProp> + '_ {
    custom.iter().filter(|p| goes_along(p)).map(odf_custom)
}

/// The properties a read of the file this module writes gives back: every property of the document but what does not go into it, the user-defined ones as [`written`] gives them.
/// The fields ODF has no place for are the caller's to have refused or left out first.
pub(crate) fn odf_props(props: &DocProps) -> DocProps {
    DocProps { custom: written(&props.custom).collect(), ..props.clone() }
}

/// The properties `office:meta` holds of `props`, as reading it alone gives them back: an empty field is none, and a field ODF has no place for (the hyperlink base, the program's version) is
/// none. The time of the last save is the save's own and is none of them.
pub(in crate::write) fn held_props(props: &DocProps) -> DocProps {
    let held = |text: &Option<Arc<str>>| text.clone().filter(|text| !text.is_empty());
    DocProps {
        subject: held(&props.subject),
        creator: held(&props.creator),
        last_modified_by: held(&props.last_modified_by),
        keywords: held(&props.keywords),
        description: held(&props.description),
        category: held(&props.category),
        company: held(&props.company),
        manager: held(&props.manager),
        hyperlink_base: None,
        app_version: None,
        created: held(&props.created),
        modified: None,
        last_printed: held(&props.last_printed),
        language: held(&props.language),
        custom: written(&props.custom).collect(),
    }
}

/// A text element `<name>text</name>`.
fn text_el(name: &str, text: &str) -> El {
    El { name: name.to_owned(), attrs: Vec::new(), children: vec![Node::Text(text.to_owned())] }
}

/// The fields of the document, typed, in the order of the schema, each with a value. `modified` is the time of the save, in place of the model's when it is given.
fn typed_fields(doc: &Document, modified: Option<&str>, prefixes: &Prefixes<'_>) -> Vec<El> {
    let &Prefixes { meta, dc, dia } = prefixes;
    let p = &doc.props;
    let mut out = Vec::new();
    let mut put = |prefix: &str, local: &str, value: &str| {
        if !value.is_empty() {
            out.push(text_el(&name(prefix, local), value));
        }
    };
    put(dc, "title", &doc.title);
    put(dc, "description", p.description.as_deref().unwrap_or_default());
    put(dc, "subject", p.subject.as_deref().unwrap_or_default());
    put(meta, "keyword", p.keywords.as_deref().unwrap_or_default());
    put(meta, "initial-creator", p.creator.as_deref().unwrap_or_default());
    put(dc, "creator", p.last_modified_by.as_deref().unwrap_or_default());
    put(meta, "creation-date", p.created.as_deref().unwrap_or_default());
    put(dc, "date", modified.or(p.modified.as_deref()).unwrap_or_default());
    put(meta, "print-date", p.last_printed.as_deref().unwrap_or_default());
    // The drawing's language is the core language as the model holds it, and, where it holds none, `DocLangID` when that is a language tag.
    let language = p.language.as_deref().map(str::to_owned).or_else(|| crate::lang::declared(doc).map(|tag| tag.to_string()));
    put(dc, "language", language.as_deref().unwrap_or_default());
    for (field, value) in summary_copies(p) {
        if let Some(value) = value {
            out.push(El {
                name: name(meta, "user-defined"),
                attrs: vec![
                    (name(meta, "name"), format!("DiaCraft.{field}")),
                    (name(meta, "value-type"), "string".to_owned()),
                    (name(dia, "summary-property"), field.to_owned()),
                ],
                children: vec![Node::Text(value.to_owned())],
            });
        }
    }
    for custom in p.custom.iter().filter(|p| goes_along(p)) {
        let prop = odf_custom(custom);
        let mut attrs = vec![(name(meta, "name"), prop.name.to_string())];
        if !prop.value_type.is_empty() {
            attrs.push((name(meta, "value-type"), prop.value_type.to_string()));
        }
        attrs.extend(prop.raw.iter().map(|(k, v)| (k.to_owned(), v.to_owned())));
        out.push(El { name: name(meta, "user-defined"), attrs, children: vec![Node::Text(prop.value.to_string())] });
    }
    out
}

/// Whether the node is a `meta:generator` element, by the prefix the root binds to the meta namespace.
fn is_generator(node: &RawNode, prefixes: &[&str]) -> bool {
    let RawNode::Element(el) = node else { return false };
    el.name.split_once(':').is_some_and(|(prefix, local)| local == "generator" && prefixes.contains(&prefix))
}

/// The category, the company and the manager by the names of their user-defined fields in `meta.xml`, each with its text when it holds some: an empty one rides in DiaCraft's document
/// file alone, as an empty field of `meta.xml` does (`ext::shell`).
fn summary_copies(p: &DocProps) -> [(&'static str, Option<&str>); 3] {
    [
        ("category", p.category.as_deref().filter(|text| !text.is_empty())),
        ("company", p.company.as_deref().filter(|text| !text.is_empty())),
        ("manager", p.manager.as_deref().filter(|text| !text.is_empty())),
    ]
}

/// The prefixes a root binds to the meta namespace.
fn meta_prefixes(declared: &Declared) -> Vec<&str> {
    declared.bound(META_URI)
}

/// The namespaces the names of the children are in, each with the prefix it usually has.
fn child_namespaces(doc: &Document) -> Vec<(&'static str, &'static str)> {
    let mut namespaces = vec![("meta", META_URI), ("dc", DC_URI)];
    if summary_copies(&doc.props).iter().any(|(_, value)| value.is_some()) {
        namespaces.push(("dia", DIACRAFT_URN));
    }
    namespaces
}

/// `meta.xml` as the model says it. `keep_generator` says to write the generator the model holds as it is (the content is as it was read).
pub(in crate::write) fn write(doc: &Document, keep_generator: bool, limits: &Limits, work: &mut WriteWork) -> Result<Vec<u8>, WriteError> {
    let held = doc.ext.get().map(|d| &d.odf);
    let mut attrs = root_of(held.map(|o| o.roots.as_slice()), PART, VERSION);
    let mut namespaces = vec![("office", OFFICE_URI)];
    namespaces.extend(child_namespaces(doc));
    let declared = ensure_declarations(&mut attrs, &namespaces);
    set_version(&mut attrs, &declared, OFFICE_URI, VERSION);
    let made = children(doc, keep_generator, None, &declared, (limits, &mut *work))?;
    let office = declared.prefix(OFFICE_URI, "office");
    let holder = El { name: name(office, "meta"), attrs: Vec::new(), children: made.nodes };
    let root = El { name: name(office, "document-meta"), attrs, children: vec![Node::El(holder)] };
    let bytes = diacraft_container::xml::to_bytes(&root, b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n", b"\n", true)
        .map_err(|_| WriteError::Unsupported(WORDS_NAMES))?;
    charge_made(bytes.len(), limits, work)?;
    Ok(bytes)
}

/// `office:meta` of a flat drawing as the model says it, under the name `holder` that the file gives the element, with DiaCraft's generator and `modified`, the time of the save. `root` holds
/// the declarations of the flat document's root: each namespace is written with the prefix the root binds to it, and one the root lacks is given a declaration for the root and none on the
/// element, whose fields the reader reads only while it has no attribute.
pub(in crate::write) fn flat_element(
    doc: &Document,
    holder: &str,
    modified: Option<&str>,
    mut root: Vec<(String, String)>,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<FlatElement, WriteError> {
    let before = root.len();
    let declared = ensure_declarations(&mut root, &child_namespaces(doc));
    let Children { nodes, made_items } = children(doc, false, modified, &declared, (limits, &mut *work))?;
    // The flat drawing is one tree, which the reader reads to a cap: what the model's fields add to it is charged as if the file had none of them.
    work.charge_tree_items(made_items as u64, limits)?;
    let element = El { name: holder.to_owned(), attrs: Vec::new(), children: nodes };
    let mut bytes = Vec::new();
    diacraft_container::xml::write_element(&mut bytes, &element).map_err(|_| WriteError::Unsupported(WORDS_NAMES))?;
    charge_made(bytes.len(), limits, work)?;
    let text = String::from_utf8(bytes).map_err(|_| WriteError::Unsupported(WORDS_NAMES))?;
    // The declarations made are put before the root's.
    root.truncate(root.len().saturating_sub(before));
    Ok(FlatElement { text, declared: root })
}

/// Charges the `bytes` made, which are at most what the reader reads of a small part.
fn charge_made(bytes: usize, limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
    work.charge_copy(bytes, limits)?;
    if bytes as u64 > limits.max_small_part_bytes {
        return Err(WriteError::Unsupported(WORDS_SMALL_PART));
    }
    Ok(())
}

/// The children of `office:meta` as the model says them, their names under the prefixes the root binds (`declared`): the typed fields in the schema's order, with each kept node after the number
/// of them it came after. `keep_generator` and `modified` are [`write()`]'s and [`typed_fields`]'.
fn children(
    doc: &Document,
    keep_generator: bool,
    modified: Option<&str>,
    declared: &Declared,
    (limits, work): (&Limits, &mut WriteWork),
) -> Result<Children, WriteError> {
    let names = Prefixes { meta: declared.prefix(META_URI, "meta"), dc: declared.prefix(DC_URI, "dc"), dia: declared.prefix(DIACRAFT_URN, "dia") };
    let kept: Vec<&Placed> = doc.ext.get().map(|d| d.odf.meta.iter().collect()).unwrap_or_default();
    work.charge_steps(kept.len().saturating_add(doc.props.custom.len()))?;
    // The whole of what is written is bounded before a tree is made of it: the kept nodes, and the strings of the fields.
    let field_bytes = typed_fields_bytes(doc).saturating_add(modified.map_or(0, str::len));
    if !bounded(kept.iter().map(|p| &p.node), usize::try_from(limits.max_small_part_bytes).unwrap_or(usize::MAX).saturating_sub(field_bytes)) {
        return Err(WriteError::Unsupported(WORDS_SMALL_PART));
    }
    let typed = typed_fields(doc, modified, &names);
    let prefixes = meta_prefixes(declared);
    let holds_generator = kept.iter().any(|p| is_generator(&p.node, &prefixes));
    let own_generator = text_el(&name(names.meta, "generator"), GENERATOR);
    let mut nodes: Vec<Node> = Vec::new();
    // Each element made has a name, its attributes and one text.
    let mut made_items = typed.iter().fold(0usize, |sum, el| sum.saturating_add(el.attrs.len()).saturating_add(2));
    // DiaCraft's generator comes first, where the schema puts it, unless the content is as it was read and the model holds one.
    let drop_held = !keep_generator;
    if drop_held || !holds_generator {
        nodes.push(Node::El(own_generator));
        made_items = made_items.saturating_add(2);
    }
    let mut typed = typed.into_iter();
    let mut written = 0u32;
    for placed in kept.iter().filter(|p| !(drop_held && is_generator(&p.node, &prefixes))) {
        while written < placed.after {
            let Some(field) = typed.next() else { break };
            nodes.push(Node::El(field));
            written += 1;
        }
        nodes.push(diacraft_sheetxml::passthrough::node_to_tree(&placed.node));
    }
    nodes.extend(typed.map(Node::El));
    Ok(Children { nodes, made_items })
}

/// The bytes the typed fields come to, for the bound on what is written: the length of every string a field is written from, and a fixed overhead for each field and each property.
fn typed_fields_bytes(doc: &Document) -> usize {
    /// What the name of an element and the punctuation of a field take, at most.
    const FIELD: usize = 64;
    let p = &doc.props;
    let fields = [
        Some(&doc.title),
        p.description.as_ref(),
        p.subject.as_ref(),
        p.keywords.as_ref(),
        p.creator.as_ref(),
        p.last_modified_by.as_ref(),
        p.created.as_ref(),
        p.modified.as_ref(),
        p.last_printed.as_ref(),
        p.language.as_ref(),
        p.category.as_ref(),
        p.company.as_ref(),
        p.manager.as_ref(),
    ];
    let mut total = fields.iter().fold(0usize, |sum, s| sum.saturating_add(s.map_or(0, |s| s.len())).saturating_add(FIELD));
    // The language `DocLangID` says when the model holds no core language.
    total = total.saturating_add(diacraft_doc::lang::MAX_TAG_BYTES);
    for c in p.custom.iter().filter(|p| goes_along(p)) {
        let raw: usize = c.raw.iter().fold(0usize, |sum, (k, v)| sum.saturating_add(k.len()).saturating_add(v.len()).saturating_add(4));
        total = total
            .saturating_add(c.name.len())
            .saturating_add(c.value_type.len())
            .saturating_add(c.value.len())
            .saturating_add(raw)
            .saturating_add(FIELD);
    }
    total
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/model/meta/tests.rs"]
mod tests;
