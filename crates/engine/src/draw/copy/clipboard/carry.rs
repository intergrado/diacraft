//! The copy in the shapes format of the clipboard (`diacraft_native::fragment`): what `draw/copy/clipboard.rs` took, as a fragment that holds the shapes
//! and what they use, and nothing else of their drawing; and the copy a fragment read from another drawing is.
//!
//! Our rule. *What goes*: the shapes copied with everything inside them, the `Connect` rows between two of them (an end glued to a shape left behind
//! is a plain point, as a paste makes it), the masters they use, the masters their formulas name by `USE()` (a line, fill or arrow pattern, say), the data graphic definitions they name and the style masters of their items, the styles those reach,
//! the colour table entries and faces their cells name, the page's scale and size cells, the rows of the layers they are on, and their pictures. *What stays*:
//! every other shape, master, style, layer and picture of the drawing, its comments, themes, document settings and package parts, and every relationship and
//! package name the shapes held (`clean.rs`). A copy for a person takes one thing of the package with it: the documents of the embedded objects among the shapes, and the addresses of linked ones
//! ([`write_with_objects`], `held_objects/crossing.rs`).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::standin::StandIns;
use diacraft_doc::{CellAddr, ColorEntry, Connect, Document, FaceName, Master, Page, SectionKey, Shape, ShapeList, SharedVec, Sheet};
use diacraft_native::fragment::{self, Fragment, FragmentError, Lifted, MasterIdentity};
use diacraft_vsdx::MasterNames;

use super::held_objects::Crossing;
use super::{Contents, Entry, Foreign, MAX_COPY_SHAPES, clean, each_shape, end_of, unglued};
use crate::draw::arrange::Rect;
use crate::draw::lift::Affine;
use crate::draw::{Problem, data_graphic, layers, pictures};
use crate::solutions::process::{settings, simulation};
use crate::stencil::{Identity, MAX_PATTERNS, StyleSheets, guid_key, masters_called, used_by};

/// The cells of a page's sheet that say how its drawing units and its paper relate.
const PAGE_CELLS: [&str; 6] = ["PageWidth", "PageHeight", "PageScale", "DrawingScale", "DrawingScaleType", "DrawingSizeType"];

/// Why the objects of a copy go to another drawing as pictures.
const PICTURES_ALONE: &str = crate::said!("the documents of the objects pass 64 MiB, so another drawing gets the pictures they show");

/// The identity each master of a drawing has among its own, counted in one pass over them (`Identity::within` for all at once).
struct Identities {
    unique: HashMap<String, usize>,
    base: HashMap<String, usize>,
}

impl Identities {
    fn of(masters: &SharedVec<Arc<Master>>) -> Identities {
        let (mut unique, mut base) = (HashMap::new(), HashMap::new());
        for master in masters.iter() {
            if let Some(id) = &master.unique_id {
                *unique.entry(guid_key(id)).or_insert(0) += 1;
            }
            if let Some(id) = master.raw.get("BaseID") {
                *base.entry(guid_key(id)).or_insert(0) += 1;
            }
        }
        Identities { unique, base }
    }

    fn within(&self, master: &Master) -> Identity {
        let once = |held: &HashMap<String, usize>, id: Option<&str>| id.is_some_and(|id| held.get(&guid_key(id)) == Some(&1));
        Identity { unique_is_unique: once(&self.unique, master.unique_id.as_deref()), base_is_unique: once(&self.base, master.raw.get("BaseID")) }
    }
}

/// The masters a fragment carries: the ones the shapes are instances of, the masters their formulas (and those masters') name by `USE()`, by name or by `UniqueID` and in any letter case,
/// and the data graphic definitions the shapes name with what their members name in turn, in the order the drawing lists them.
fn masters_of(from: &Document, shapes: &[Arc<Shape>]) -> Result<Vec<Arc<Master>>, Problem> {
    let mut instances: HashSet<u32> = HashSet::new();
    let mut names: BTreeSet<String> = BTreeSet::new();
    let styles = StyleSheets::of(from);
    for shape in shapes {
        each_shape(shape, |s| {
            instances.extend(s.master);
            styles.add_sheet(&s.sheet, &mut names);
            Ok(())
        })?;
    }
    let mut places: HashMap<u32, usize> = HashMap::new();
    for (place, master) in from.masters.iter().enumerate() {
        places.entry(master.id).or_insert(place);
    }
    let called = MasterNames::of(from.masters.iter());
    // The definitions are looked at as the other masters are: their members name the masters of their styles.
    let graphics = data_graphic::definition_masters(from, shapes);
    instances.extend(&graphics);
    let most = MAX_PATTERNS.saturating_add(shapes.len().min(MAX_COPY_SHAPES)).saturating_add(graphics.len());
    let started = instances.iter().filter_map(|id| places.get(id).copied()).collect();
    let wanted = masters_called(
        names,
        started,
        most,
        &styles,
        |name| called.find(name).and_then(|master| places.get(&master.id).copied()),
        |place| from.masters.get(place).cloned(),
    )
    .ok_or_else(|| Problem::failed("the shapes use more masters through their patterns than a copy follows"))?;
    Ok(wanted.into_iter().filter_map(|place| from.masters.get(place).cloned()).collect())
}

/// `shape` and its members with the ends in `unglue` made plain points.
fn without_glue(shape: &Arc<Shape>, unglue: &HashMap<u32, (bool, bool)>, depth: usize) -> Arc<Shape> {
    if unglue.is_empty() || depth >= diacraft_doc::MAX_SHAPE_DEPTH {
        return Arc::clone(shape);
    }
    let mut changed: Option<Shape> = None;
    if let Some(ends) = unglue.get(&shape.id) {
        changed.get_or_insert_with(|| (**shape).clone()).sheet = unglued(&shape.sheet, *ends);
    }
    let members: Vec<Arc<Shape>> = shape.children.iter().map(|m| without_glue(m, unglue, depth + 1)).collect();
    if shape.children.iter().zip(&members).any(|(was, now)| !Arc::ptr_eq(was, now)) {
        changed.get_or_insert_with(|| (**shape).clone()).children = ShapeList::from_vec(members);
    }
    changed.map_or_else(|| Arc::clone(shape), Arc::new)
}

/// The page's sheet cut to what the copy needs of it: the cells of its scale and size, and the rows of the layers the shapes are on.
fn page_sheet(sheet: &Sheet, used: &BTreeSet<u32>) -> Result<Arc<Sheet>, Problem> {
    let mut out = Sheet::default();
    for name in PAGE_CELLS {
        if let Some(cell) = sheet.cell(name) {
            out.set_cell(&CellAddr::direct(name), cell.clone())?;
        }
    }
    if !used.is_empty()
        && let Some(section) = sheet.section(&SectionKey::new("Layer", None))
    {
        let mut rows = diacraft_doc::Section::clone(section);
        rows.retain_rows(|row| row.ix.is_some_and(|ix| used.contains(&ix)));
        out.push_section(Arc::new(rows));
    }
    clean::sheet(&Arc::new(out))
}

/// The layers the shapes are on, by the saved text of their lists.
fn layers_used(shapes: &[Arc<Shape>]) -> Result<BTreeSet<u32>, Problem> {
    let mut used = BTreeSet::new();
    let mut budget = layers::MemberBudget::default();
    for shape in shapes {
        each_shape(shape, |s| {
            used.extend(layers::shape_layers_charged(s, &mut budget)?);
            Ok(())
        })?;
    }
    Ok(used)
}

/// The fragment of a copy, its objects the pictures that they show.
pub(super) fn write(c: &Contents, source: Option<&str>) -> Result<Vec<u8>, Problem> {
    written(c, source, &Crossing::default()).map_err(|why| Problem::failed(why.to_string()))?
}

/// The fragment of a copy with its objects, and why they are the pictures they show, in words, when they are more than a fragment holds.
pub(super) fn write_with_objects(c: &Contents, source: Option<&str>) -> Result<(Vec<u8>, Option<String>), Problem> {
    let objects = Crossing::of(&c.objects, &c.entries)?;
    if !objects.is_too_large() {
        match written(c, source, &objects) {
            Ok(fragment) => return Ok((fragment?, None)),
            Err(FragmentError::TooLarge(_)) if !objects.is_empty() => {}
            Err(why) => return Err(Problem::failed(why.to_string())),
        }
    }
    Ok((write(c, source)?, Some(PICTURES_ALONE.to_owned())))
}

/// The bytes of the fragment of a copy that takes `objects` along. The outer refusal is the format's, the inner one that of the copy.
fn written(c: &Contents, source: Option<&str>, objects: &Crossing) -> Result<Result<Vec<u8>, Problem>, FragmentError> {
    let mut made = match made(c, source, objects) {
        Ok(made) => made,
        Err(problem) => return Ok(Err(problem)),
    };
    match fragment::encode(&made) {
        // A copy too large for the PNGs beside its pictures goes without them: they are drawn again, where they can be, when it is pasted.
        Err(FragmentError::TooLarge(_)) if !made.document.stand_ins.is_empty() => {
            made.document.stand_ins = StandIns::default();
            fragment::encode(&made).map(Ok)
        }
        other => other.map(Ok),
    }
}

/// The fragment of a copy that takes `objects` along.
fn made(c: &Contents, source: Option<&str>, objects: &Crossing) -> Result<Fragment, Problem> {
    let mut copied: HashSet<u32> = HashSet::new();
    for entry in &c.entries {
        each_shape(&entry.shape, |s| {
            copied.insert(s.id);
            Ok(())
        })?;
    }
    let mut unglue: HashMap<u32, (bool, bool)> = HashMap::new();
    let mut connects: Vec<Connect> = Vec::new();
    for connect in &c.connects {
        if !copied.contains(&connect.from_sheet) {
            continue;
        }
        if copied.contains(&connect.to_sheet) {
            let mut kept = connect.clone();
            kept.ext = Default::default();
            connects.push(kept);
        } else if let Some(end) = end_of(connect.from_cell.as_deref()) {
            let ends = unglue.entry(connect.from_sheet).or_default();
            if end {
                ends.1 = true;
            } else {
                ends.0 = true;
            }
        }
    }
    let originals: Vec<Arc<Shape>> = c.entries.iter().map(|e| Arc::clone(&e.shape)).collect();
    let masters = masters_of(&c.from, &originals)?;
    let identities = Identities::of(&c.from.masters);
    let said: Vec<MasterIdentity> = masters
        .iter()
        .map(|m| {
            let known = c.foreign.as_ref().and_then(|f| f.identity(m.id)).unwrap_or_else(|| identities.within(m));
            MasterIdentity { id: m.id, unique_is_unique: known.unique_is_unique, base_is_unique: known.base_is_unique }
        })
        .collect();
    let root = clean::content_root(&c.from);
    let shapes = c.entries.iter().map(|e| clean::page_shape(&without_glue(&e.shape, &unglue, 0), root, objects)).collect::<Result<Vec<_>, _>>()?;
    let masters = masters.iter().map(|m| clean::master(m, root).map(Arc::new)).collect::<Result<Vec<_>, _>>()?;
    let list = ShapeList::from_vec(shapes);
    let used = used_by(&c.from, &list, &masters).map_err(|why| Problem::failed(format!("the shapes cannot be copied to another drawing: {why}")))?;
    let layers = layers_used(&originals)?;

    let mut document = Document::empty();
    objects.put_into(&mut document);
    document.stand_ins = c.from.stand_ins.clone();
    for style in used.styles {
        document.styles.push(style);
    }
    let colours: Vec<ColorEntry> = c.from.colors.iter().filter(|e| used.colours.contains(&e.ix)).cloned().collect();
    document.colors = Arc::new(colours);
    let faces: Vec<FaceName> = c.from.fonts.iter().filter(|f| used.faces.contains(&*f.name_u)).cloned().collect();
    document.fonts = Arc::new(faces);
    document.masters = masters.into_iter().collect();
    // The values that the shapes have in the drawing's simulation go with them, and nothing else of it.
    let shapes_copied: BTreeSet<(u32, u32)> = copied.iter().map(|id| (c.page, *id)).collect();
    document.diacraft = simulation::carry::data_of(&c.from, &shapes_copied, c.foreign.is_some());
    // The settings that the shapes name, and those these lead to.
    settings::carry::put_into(&mut document, &c.from, &originals);
    let mut page = Page::new(c.page, "Clipboard");
    if let Some(held) = c.from.page(c.page) {
        page.sheet = page_sheet(&held.sheet, &layers)?;
    }
    page.shapes = list;
    page.connects = connects.into_iter().collect();
    document.pages.push(Arc::new(page));
    let bounds = c.bounds;
    let entries = c
        .entries
        .iter()
        .map(|e| {
            let lift = e.lifted_by.map(|map| {
                let (angle, flip_x, flip_y, (dx, dy)) = map.parts();
                Lifted { angle, flip_x, flip_y, dx, dy }
            });
            fragment::Entry { lift, leaves: e.leaves.clone() }
        })
        .collect();
    Ok(Fragment { document, bounds: [bounds.x0, bounds.y0, bounds.x1, bounds.y1], entries, masters: said, source: source.map(str::to_owned) })
}

/// The copy a fragment read from another drawing is, from the bytes of the shapes format, within `limits`, and the source it names.
pub(super) fn read(bytes: &[u8], limits: &diacraft_native::Limits) -> Result<(Contents, Option<String>), Problem> {
    let made = fragment::decode(bytes, limits).map_err(|why| Problem::failed(why.to_string()))?;
    let mut document = made.document;
    // All that the fragment held is on the budget of the process, the documents of its objects among it.
    let foreign = Foreign::new(&document, made.masters);
    let objects = Crossing::taken_from(&mut document);
    let Some(page) = document.pages.iter().next().cloned() else { return Err(Problem::failed("the shapes are damaged: they hold no page")) };
    let mut copied: HashSet<u32> = HashSet::new();
    let (mut count, mut has_pictures) = (0_usize, false);
    let mut entries = Vec::with_capacity(page.shapes.len());
    for (shape, said) in page.shapes.iter().zip(&made.entries) {
        let shape = clean::page_shape(shape, None, &objects)?;
        each_shape(&shape, |s| {
            count = count.saturating_add(1);
            copied.insert(s.id);
            if let Some(media) = s.foreign.as_ref().and_then(|f| f.picture.as_ref()) {
                pictures::refuse_oversize(&media.bytes)?;
                has_pictures = true;
            }
            Ok(())
        })?;
        let lifted_by = said.lift.map(|l| Affine::from_parts(l.angle, l.flip_x, l.flip_y, (l.dx, l.dy)));
        entries.push(Entry { shape, lifted_by, leaves: said.leaves.clone() });
    }
    let mut masters = Vec::with_capacity(document.masters.len());
    for master in document.masters.iter() {
        for shape in master.shapes.iter() {
            each_shape(shape, |s| match s.foreign.as_ref().and_then(|f| f.picture.as_ref()) {
                Some(media) => pictures::refuse_oversize(&media.bytes),
                None => Ok(()),
            })?;
        }
        masters.push(Arc::new(clean::master(master, None)?));
    }
    let connects = page.connects.iter().filter(|c| copied.contains(&c.from_sheet) && copied.contains(&c.to_sheet)).cloned().collect();
    let [x0, y0, x1, y1] = made.bounds;
    let page_id = page.id;
    let source = made.source;
    let contents = Contents {
        entries,
        connects,
        masters,
        page: page_id,
        bounds: Rect { x0, y0, x1, y1 },
        shapes: count,
        pictures: has_pictures,
        named: Vec::new(),
        from: Arc::new(document),
        foreign: Some(Arc::new(foreign)),
        taken: None,
        links: Vec::new(),
        objects: objects.into_objects(),
        holds: Vec::new(),
        in_master_window: false,
    };
    Ok((contents, source))
}
