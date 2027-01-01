//! Taking out of a copy that crosses to another drawing what names a place in the package of the drawing it came from: an attribute of the
//! relationships namespace, a `ForeignData`'s relationship, and the data of a format's own that names styles and parts of that package. The copy keeps its
//! cells, text, data, pictures and the rest of what it holds, and the hyperlinks and marks of a text of an `.odg`. A shape whose object goes along names it by the relationship that it has on the
//! way ([`Crossing`]).

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellExtra, Document, Ext, ForeignData, Held, HeldGroup, MAX_SHAPE_DEPTH, Master, OdfShape, OdfText, Passthrough, RawAttrs, RawElement,
    RawNode, Shape, ShapeList, Sheet, Text, TextPart, copied_text, without_names,
};
use diacraft_native::fragment::OBJECTS_SOURCE;

use super::held_objects::Crossing;
use crate::draw::pictures::foreign_type_of;
use crate::draw::{Problem, remap};
use crate::stencil::refs;

/// The attributes a shape of a page keeps as text that win over its model's fields on a write: the copy has `ID`s and masters of its own, and `UniqueID`,
/// `xml:id` and `draw:id` name one element of a file.
const PAGE_ATTRS: [&str; 6] = ["ID", "Master", "MasterShape", "UniqueID", "xml:id", "draw:id"];

/// The part of an `.odg` that holds its pages.
const CONTENT: &str = "content.xml";

/// The namespace of the elements of an OpenDocument text.
const TEXT_NAMESPACE: &str = "urn:oasis:names:tc:opendocument:xmlns:text:1.0";

/// The marks of an OpenDocument text that a copy keeps, by their local names: they have no width, and name no part of the package.
const MARKS: [&str; 7] =
    ["bookmark", "bookmark-start", "bookmark-end", "reference-mark", "reference-mark-start", "reference-mark-end", "soft-page-break"];

/// What the copies of one crossing share.
struct Way<'a> {
    /// The attributes that they leave behind.
    attrs: &'a [&'a str],
    /// What declares the prefixes of the markup of an `.odg`'s texts ([`content_root`]).
    root: Option<&'a RawAttrs>,
    /// The objects that go along; `None` for the shapes of a master, which take none.
    objects: Option<&'a Crossing>,
}

/// The attributes of the root of the content of the `.odg` that `doc` was read from, which declare the prefixes of its markup.
pub(super) fn content_root(doc: &Document) -> Option<&RawAttrs> {
    doc.ext.get()?.odf.roots.iter().find(|(part, _)| &**part == CONTENT).map(|(_, attrs)| attrs)
}

/// `context`, what a copy holds of the drawing `doc` beside its shapes, with the declarations that the markup of their texts needs ([`content_root`]).
pub(super) fn with_content_root(mut context: Document, doc: &Document) -> Document {
    if let Some(root) = content_root(doc) {
        context.ext.make_mut().odf.roots = vec![(Arc::from(CONTENT), root.clone())];
    }
    context
}

/// The element `el` of a text, one of `kinds`, as another drawing can hold it: without its own name and the names of styles, and with a declaration of each prefix that it uses, which the root of
/// its content (`root`) declares. `None` for an element of another kind, one that holds elements, and one whose prefix nothing declares.
fn of_a_text(el: &RawElement, kinds: &[&str], root: Option<&RawAttrs>) -> Option<RawElement> {
    let (own, kind) = el.name.split_once(':')?;
    if !kinds.contains(&kind) || el.children.iter().any(|child| matches!(child, RawNode::Element(_))) {
        return None;
    }
    let mut attrs = without_names(&el.attrs, |_| false);
    let used = attrs.iter().filter_map(|(name, _)| Some(name.split_once(':')?.0)).filter(|prefix| !matches!(*prefix, "xml" | "xmlns"));
    let used: BTreeSet<String> = used.chain([own]).map(str::to_owned).collect();
    for prefix in used {
        let name = format!("xmlns:{prefix}");
        if attrs.get(&name).is_none() {
            attrs.push(&name, root?.get(&name)?);
        }
    }
    (attrs.get(&format!("xmlns:{own}")) == Some(TEXT_NAMESPACE)).then(|| RawElement {
        name: Arc::clone(&el.name),
        attrs,
        children: el.children.clone(),
    })
}

fn without(raw: &RawAttrs, names: &[&str]) -> RawAttrs {
    if raw.iter().all(|(name, _)| !names.contains(&name)) {
        return raw.clone();
    }
    RawAttrs::from_pairs(raw.iter().filter(|(name, _)| !names.contains(name)))
}

/// What a slot keeps for a format, made fit for another drawing: the format's own data (which names styles and parts of the package) goes, and the relationship
/// attributes among what else it keeps.
fn ext<T: Default + Clone + PartialEq>(slot: &mut Ext<T>) {
    if slot.get().is_none() {
        return;
    }
    let data = slot.make_mut();
    data.odf = T::default();
    for (_, kept) in &mut data.vsdx.0 {
        strip(&mut kept.raw, &mut kept.kept);
    }
    strip(&mut data.native.raw, &mut data.native.kept);
    slot.tidy();
}

/// The hyperlinks a shape of an `.odg` stands in, as another drawing can hold them: an address names nothing of the package. Their ids go, each the name of one element of the file, and so does
/// the markup that stood in them beside the shape, which may name the file's styles.
fn hyperlinks(slot: &Ext<OdfShape>) -> Vec<Held> {
    let held = slot.get().into_iter().flat_map(|data| data.odf.held.iter());
    let mut links: Vec<Held> = held.filter(|held| held.group == HeldGroup::Link).cloned().collect();
    for link in &mut links {
        link.attrs = diacraft_doc::without_element_ids(&link.attrs);
        link.kept = Passthrough::new();
    }
    links
}

/// Takes the relationship attributes out of the attributes and the kept nodes of one element.
fn strip(raw: &mut RawAttrs, kept: &mut Passthrough) {
    if raw.is_empty() && kept.is_empty() {
        return;
    }
    if let Some((attrs, nodes)) = refs::without_relationships(raw, kept) {
        *raw = attrs;
        *kept = nodes;
    }
}

/// Whether anything of a cell may name the package.
fn cell_keeps(cell: &Cell) -> bool {
    !cell.raw.is_empty() || cell.extra.as_ref().is_some_and(|extra| !extra.passthrough.is_empty() || extra.ext.get().is_some())
}

fn cell(held: &Cell) -> Cell {
    let mut out = held.clone();
    let mut nodes = out.extra.as_ref().map(|extra| extra.passthrough.clone()).unwrap_or_default();
    strip(&mut out.raw, &mut nodes);
    if let Some(extra) = &out.extra {
        let mut next = CellExtra::clone(extra);
        next.passthrough = nodes;
        ext(&mut next.ext);
        out.extra = (next != CellExtra::default()).then(|| Arc::new(next));
    }
    out
}

/// A sheet with nothing in it that names the package of its drawing; the very sheet when it holds no kept data at all.
pub(super) fn sheet(held: &Arc<Sheet>) -> Result<Arc<Sheet>, Problem> {
    let cells: Vec<_> = remap::cells(held).into_iter().filter(|(_, c)| cell_keeps(c)).map(|(addr, c)| (addr, cell(c))).collect();
    let plain = held.raw.is_empty()
        && held.passthrough.is_empty()
        && held.ext.get().is_none()
        && held.sections.iter().all(|s| {
            s.raw.is_empty()
                && s.passthrough.is_empty()
                && s.ext.get().is_none()
                && s.rows.iter().all(|r| r.raw.is_empty() && r.passthrough.is_empty() && r.ext.get().is_none())
        });
    if plain && cells.is_empty() {
        return Ok(Arc::clone(held));
    }
    let mut out = Sheet::clone(held);
    strip(&mut out.raw, &mut out.passthrough);
    ext(&mut out.ext);
    for section in &mut out.sections {
        let section = Arc::make_mut(section);
        strip(&mut section.raw, &mut section.passthrough);
        ext(&mut section.ext);
        for row in section.rows.iter_mut() {
            if row.raw.is_empty() && row.passthrough.is_empty() && row.ext.get().is_none() {
                continue;
            }
            let row = Arc::make_mut(row);
            strip(&mut row.raw, &mut row.passthrough);
            ext(&mut row.ext);
        }
    }
    for (addr, made) in cells {
        // The cell is there: it was found by its address.
        out.set_cell(&addr, made)?;
    }
    Ok(Arc::new(out))
}

/// The hyperlinks round the characters of a text of an `.odg`, as another drawing can hold them ([`of_a_text`]); `None` for a text with none.
fn links_of_text(held: &OdfText, root: Option<&RawAttrs>) -> Option<OdfText> {
    let links = copied_text(held, |el| of_a_text(el, &["a"], root));
    links.paragraphs.iter().flat_map(|paragraph| &paragraph.runs).any(|run| run.element.is_some()).then_some(links)
}

/// The text of a shape with nothing in it that names the package: the kept nodes among its parts, but for the marks of an `.odg`'s, and its format's data, but for the hyperlinks of an `.odg`'s.
/// `root` declares the prefixes of the markup ([`content_root`]).
fn text(held: &Arc<Text>, root: Option<&RawAttrs>) -> Arc<Text> {
    let kept = held.parts.iter().any(|part| matches!(part, TextPart::Raw(_) | TextPart::OdfRaw(_) | TextPart::NativeRaw(_)));
    if !kept && held.ext.get().is_none() {
        return Arc::clone(held);
    }
    let mut out = Text::clone(held);
    let links = held.ext.get().and_then(|data| links_of_text(&data.odf, root));
    ext(&mut out.ext);
    if let Some(links) = links {
        out.ext.make_mut().odf = links;
    }
    if kept {
        out.parts = out
            .parts
            .into_iter()
            .filter_map(|part| match part {
                TextPart::Raw(node) => clean_node(node).map(TextPart::Raw),
                TextPart::NativeRaw(node) => clean_node(*node).map(|node| TextPart::NativeRaw(Box::new(node))),
                TextPart::OdfRaw(node) => match *node {
                    RawNode::Element(el) => of_a_text(&el, &MARKS, root).map(|el| TextPart::OdfRaw(Box::new(RawNode::Element(el)))),
                    _ => None,
                },
                other => Some(other),
            })
            .collect();
    }
    Arc::new(out)
}

/// A kept node without its relationship attributes; `None` for one that is taken out whole.
fn clean_node(node: RawNode) -> Option<RawNode> {
    let mut nodes = Passthrough::new();
    nodes.push(0, node.clone());
    match refs::without_relationships(&RawAttrs::new(), &nodes) {
        Some((_, made)) => made.iter().next().map(|placed| placed.node.clone()),
        None => Some(node),
    }
}

/// The `ForeignData` of a shape as another drawing can hold it: its picture, and the relationship `led` to what goes along. An object that stays behind leaves the picture it shows, which the shape
/// then is; one with none cannot cross.
fn foreign(held: &Arc<ForeignData>, shape: u32, led: Option<Arc<str>>) -> Result<Arc<ForeignData>, Problem> {
    let object = held.is_object() && led.is_none();
    if held.picture.is_none() && led.is_none() && (held.rel_id.is_some() || object) {
        return Err(Problem::failed(format!(
            "shape {shape} holds an embedded object or a picture that only its drawing's file keeps, which cannot be carried to another drawing"
        )));
    }
    let mut out = ForeignData::clone(held);
    out.rel_id = led;
    strip(&mut out.attrs, &mut out.passthrough);
    if object && let Some(media) = &out.picture {
        out.attrs = RawAttrs::from_pairs([("ForeignType", foreign_type_of(media))]);
        out.passthrough = Passthrough::new();
    }
    out.ext = Ext::default();
    Ok(Arc::new(out))
}

/// A shape of the page, with everything inside it, as another drawing can hold it, with what `objects` takes along. `root` declares the prefixes of the markup of an `.odg`'s texts
/// ([`content_root`]).
pub(super) fn page_shape(held: &Shape, root: Option<&RawAttrs>, objects: &Crossing) -> Result<Arc<Shape>, Problem> {
    shape(held, 0, &Way { attrs: &PAGE_ATTRS, root, objects: Some(objects) })
}

fn shape(held: &Shape, depth: usize, way: &Way<'_>) -> Result<Arc<Shape>, Problem> {
    if depth >= MAX_SHAPE_DEPTH {
        return Err(Problem::failed("shapes are nested too deeply"));
    }
    let mut out = Shape::clone(held);
    out.sheet = sheet(&held.sheet)?;
    out.raw = without(&held.raw, way.attrs);
    strip(&mut out.raw, &mut out.passthrough);
    let led = way.objects.and_then(|objects| objects.id_of(held));
    let links = hyperlinks(&held.ext);
    ext(&mut out.ext);
    if !links.is_empty() {
        out.ext.make_mut().odf.held = links;
    }
    out.set_rel_source(led.as_ref().map(|_| OBJECTS_SOURCE));
    out.text = held.text.as_ref().map(|held| text(held, way.root));
    out.foreign = held.foreign.as_ref().map(|f| foreign(f, held.id, led)).transpose()?;
    if !held.children.is_empty() {
        let members = held.children.iter().map(|m| shape(m, depth + 1, way)).collect::<Result<Vec<_>, _>>()?;
        out.children = ShapeList::from_vec(members);
    }
    Ok(Arc::new(out))
}

/// A master as another drawing can hold it: it names no part of its package (`refs::leave_package_for_another`), and neither do its shapes.
pub(super) fn master(held: &Master, root: Option<&RawAttrs>) -> Result<Master, Problem> {
    let mut out = held.clone();
    refs::leave_package_for_another(&mut out);
    out.sheet = sheet(&held.sheet)?;
    strip(&mut out.raw, &mut out.passthrough);
    let way = Way { attrs: &[], root, objects: None };
    let shapes = held.shapes.iter().map(|s| shape(s, 1, &way)).collect::<Result<Vec<_>, _>>()?;
    out.shapes = ShapeList::from_vec(shapes);
    Ok(out)
}
