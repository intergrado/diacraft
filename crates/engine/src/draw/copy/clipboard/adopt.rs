//! A paste of shapes that came from another drawing: what they refer to outside themselves is brought into this drawing or taken off.
//!
//! Our rule. *Masters* are matched as a stencil's are (`stencil/store/bring.rs`): the drawing's own master that is the same is used, and a
//! master it lacks is added under an `ID` of its own, with the styles, colours, faces and pictures it uses; a pattern master named only by `USE()` is the
//! drawing's master of that name when it has one and every `USE` text that names it finds a master of the drawing. *Styles* are found by name and definition, else added under a free `ID`; *colours* by colour, else added
//! under a free number; *faces* by name. *Layers* are matched as every arrival is (`layers/arrivals.rs`): a shape joins the drawing's layer that stands for its own, made with its settings
//! when there is none, and a locked layer takes no new member. *Pictures* the drawing holds already are its own; another one is added under a part name no
//! picture of the drawing has, within what a drawing's pictures may hold. A formula that names, by name or by `Pages[..]`, `Masters[..]` or
//! `Styles!`, something that did not come with the shapes is made the constant of its cached value, as one that names a shape by `ID` that did not come is.
//! A master that a copy of this drawing's puts back, the drawing having lost it since, comes the same way ([`put_back`]). The styles, colours and faces the
//! copied shapes hold of their own and the drawing lost come back too, under the `ID`s, numbers and names they had.

mod held_pictures;

pub(crate) use held_pictures::{FileTies, Pictures};

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, ColorEntry, Document, FaceName, FormulaSlot, MAX_SHAPE_DEPTH, Master, MasterKeys, Shape, ShapeList, Style, Value};

use super::{Contents, Entry, Foreign, each_shape};
use crate::draw::pictures::MAX_DRAWING_MEDIA_BYTES;
use crate::draw::{Problem, data_graphic, layers, remap};
use crate::stencil::{Copying, StyleSheets, StyleWalk, bring_shapes, prefix_key, used_by};

/// What a paste of another drawing's shapes uses in place of the copy's entries.
pub(super) struct Adopted {
    pub entries: Vec<Entry>,
    /// What it says: what it left off, in words.
    pub notes: Vec<String>,
}

/// What a paste does with the pattern masters of the copy (those no shape is an instance of) that it does not bring as it brings any master.
#[derive(Default)]
struct Patterns {
    /// The drawing has a master of their `NameU` or `UniqueID` (`Document::master_by_use`), and no `USE` that names them finds nothing: they stay out.
    held: HashSet<u32>,
    /// A `USE` that names them finds nothing in the drawing: they are added even where the drawing has a master that is the same by its ids, which that `USE` would not find.
    added: HashSet<u32>,
}

/// The bytes that the pictures of a drawing take, `held` so far, with one more of `more` bytes; `None` where they would pass what a drawing's pictures may hold.
fn with_one_more(held: u64, more: usize) -> Option<u64> {
    Some(held.saturating_add(more as u64)).filter(|total| *total <= MAX_DRAWING_MEDIA_BYTES)
}

/// `shape` and its members naming the drawing's masters: `map` gives the drawing's `ID` for each master of the copy. A shape whose master did not come names none, and neither do the members
/// that stood for shapes of it (`inside` says whether the group above stands for a master that came).
fn with_masters(shape: &Arc<Shape>, map: &HashMap<u32, u32>, inside: bool, depth: usize) -> Result<Arc<Shape>, Problem> {
    if depth >= MAX_SHAPE_DEPTH {
        return Err(Problem::failed("shapes are nested too deeply"));
    }
    let (master, master_shape, inside) = match shape.master {
        Some(held) => match map.get(&held) {
            Some(given) => (Some(*given), shape.master_shape, true),
            None => (None, None, false),
        },
        None if inside => (None, shape.master_shape, true),
        None => (None, None, false),
    };
    let members = shape.children.iter().map(|m| with_masters(m, map, inside, depth + 1)).collect::<Result<Vec<_>, _>>()?;
    let same =
        master == shape.master && master_shape == shape.master_shape && shape.children.iter().zip(&members).all(|(was, now)| Arc::ptr_eq(was, now));
    if same {
        return Ok(Arc::clone(shape));
    }
    let mut copy = (**shape).clone();
    copy.master = master;
    copy.master_shape = master_shape;
    if !members.is_empty() {
        copy.children = ShapeList::from_vec(members);
    }
    Ok(Arc::new(copy))
}

/// The drawing's master of each master of the copy, brought in where it lacks one.
fn masters(
    doc: &mut Document,
    from: &Document,
    foreign: &Foreign,
    shapes: &[Arc<Shape>],
    notes: &mut Vec<String>,
) -> Result<(HashMap<u32, u32>, Copying), Problem> {
    let mut instanced: HashSet<u32> = HashSet::new();
    for shape in shapes {
        each_shape(shape, |s| {
            instanced.extend(s.master);
            Ok(())
        })?;
    }
    let patterns = patterns(doc, from, shapes, &instanced)?;
    let mut map = HashMap::new();
    let mut copying = Copying::of_pasted();
    for (position, master) in from.masters.iter().enumerate() {
        // A data graphic definition is brought by its name, once the shapes are here (`data_graphic::bring_definitions`).
        if data_graphic::definition::is_definition(master) {
            continue;
        }
        if patterns.held.contains(&master.id) {
            continue;
        }
        let identity =
            foreign.identity(master.id).ok_or_else(|| Problem::failed("the shapes are damaged: a master of theirs says nothing of itself"))?;
        let brought = if patterns.added.contains(&master.id) {
            copying.add(doc, from, position)
        } else if instanced.contains(&master.id) {
            copying.bring(doc, from, position, identity)
        } else {
            copying.bring_by_ids(doc, from, position, identity)
        };
        let brought = brought.map_err(|why| {
            let name = master.name_u.as_deref().or(master.name.as_deref()).unwrap_or("");
            Problem::failed(format!("the master \"{}\" cannot be pasted: {why}", crate::text::shown(name, 64)))
        })?;
        notes.extend(brought.notes);
        map.insert(master.id, brought.id);
    }
    Ok((map, copying))
}

fn patterns(doc: &Document, from: &Document, shapes: &[Arc<Shape>], instanced: &HashSet<u32>) -> Result<Patterns, Problem> {
    let drawing = MasterKeys::of(doc.masters.iter());
    let unfound = unfound_by_use(&drawing, from, shapes)?;
    // A master whose `UniqueID` starts as one of the drawing's would be given another when added, so it is matched as any master is.
    let taken: HashSet<String> = doc.masters.iter().filter_map(|m| m.unique_id.as_deref()).map(prefix_key).collect();
    let has = |name: &Option<Arc<str>>| name.as_deref().is_some_and(|n| drawing.find(n).is_some());
    let mut out = Patterns::default();
    for master in from.masters.iter().filter(|m| !instanced.contains(&m.id)) {
        if !unfound.contains(&master.id) {
            if has(&master.name_u) || has(&master.unique_id) {
                out.held.insert(master.id);
            }
        } else if master.unique_id.as_deref().is_none_or(|u| !taken.contains(&prefix_key(u))) {
            out.added.insert(master.id);
        }
    }
    Ok(out)
}

/// The masters of the copy that a `USE` text of the copy (of its shapes and of its masters) names, as the copy was made, and that the drawing holds no master for.
fn unfound_by_use(drawing: &MasterKeys, from: &Document, shapes: &[Arc<Shape>]) -> Result<HashSet<u32>, Problem> {
    let styles = StyleSheets::of(from);
    let mut walk = StyleWalk::of(&styles);
    for master in from.masters.iter() {
        walk.add_sheet(&master.sheet);
    }
    for shape in shapes.iter().chain(from.masters.iter().flat_map(|m| m.shapes.iter())) {
        each_shape(shape, |s| {
            walk.add_sheet(&s.sheet);
            Ok(())
        })?;
    }
    let texts = walk.into_found();
    let theirs = MasterKeys::of(from.masters.iter());
    Ok(texts.iter().filter(|text| drawing.find(text).is_none()).filter_map(|text| theirs.find(text)).collect())
}

/// Gives the drawing back the styles, colours and faces that the shapes of a copy of its own name and it no longer holds, from `from`, what it held of them when the shapes were
/// copied: each under the `ID`, number or name it had. What the drawing holds under them stays as it is, so nothing is held twice and no change made since the copy is undone.
fn restore_parts(doc: &mut Document, from: &Document, entries: &[Entry]) -> Result<(), Problem> {
    let shapes = ShapeList::from_vec(entries.iter().map(|e| Arc::clone(&e.shape)).collect());
    // Shapes that cannot be read through for what they use are pasted as they are.
    let Ok(used) = used_by(from, &shapes, &[]) else { return Ok(()) };
    let held: HashSet<u32> = doc.styles.iter().map(|s| s.id).collect();
    for style in used.styles.iter().filter(|s| !held.contains(&s.id)) {
        doc.add_style(Style::clone(style)).map_err(|why| Problem::failed(format!("the shapes cannot be pasted: {why}")))?;
    }
    let numbers: HashSet<u32> = doc.colors.iter().map(|c| c.ix).collect();
    let colours: Vec<ColorEntry> = from.colors.iter().filter(|c| used.colours.contains(&c.ix) && !numbers.contains(&c.ix)).cloned().collect();
    if !colours.is_empty() {
        Arc::make_mut(&mut doc.colors).extend(colours);
    }
    let names: HashSet<Arc<str>> = doc.fonts.iter().map(|f| Arc::clone(&f.name_u)).collect();
    let faces: Vec<FaceName> = from.fonts.iter().filter(|f| used.faces.contains(&*f.name_u) && !names.contains(&f.name_u)).cloned().collect();
    if !faces.is_empty() {
        Arc::make_mut(&mut doc.fonts).extend(faces);
    }
    Ok(())
}

/// `from` with each style that the drawing still holds as the drawing has it, so that what is brought from it finds that style and adds no second one. A style is still held when
/// the drawing has one of its `ID` with its names or its sheet.
fn with_styles_held(doc: &Document, from: &Document) -> Result<Document, Problem> {
    let mut held: HashMap<u32, &Arc<Style>> = HashMap::new();
    for style in doc.styles.iter() {
        held.entry(style.id).or_insert(style);
    }
    let mut from = from.clone();
    for at in 0..from.styles.len() {
        let Some(was) = from.styles.get(at) else { continue };
        let still = held.get(&was.id).copied().filter(|now| (now.name_u == was.name_u && now.name == was.name) || now.sheet == was.sheet);
        if let Some(now) = still.map(Arc::clone) {
            from.styles.set(at, now).map_err(|_| Problem::failed("a style went away"))?;
        }
    }
    Ok(from)
}

/// The masters of a copy of this drawing's, as `ensure_masters` gives them (its map, and the count of references left out). One the drawing still has stays as it is, whatever was
/// changed in it since. One it lacks is put back, and comes as a master of another drawing does: with the styles, colours, faces and pictures of `from`, what the drawing
/// held of them when the shapes were copied. A style the drawing still holds is taken as the drawing has it ([`with_styles_held`]). What the shapes of `entries` hold of their own
/// comes back first ([`restore_parts`]), so that a style a master shares with one of them is the drawing's one.
pub(super) fn put_back(doc: &mut Document, from: &Document, entries: &[Entry], held: &[Arc<Master>]) -> Result<(HashMap<u32, u32>, usize), Problem> {
    restore_parts(doc, from, entries)?;
    let had: HashSet<u32> = doc.masters.iter().map(|m| m.id).collect();
    // The pictures are listed before the masters are back, so that one of theirs takes no name that another picture of the drawing has taken since.
    let mut shows = false;
    for shape in held.iter().flat_map(|m| m.shapes.iter()) {
        each_shape(shape, |s| {
            shows |= s.foreign.as_ref().is_some_and(|f| f.picture.is_some());
            Ok(())
        })?;
    }
    let mut pictures = shows.then(|| Pictures::of(doc)).transpose()?;
    if let Some(pictures) = &mut pictures {
        pictures.bringing(&from.stand_ins);
    }
    let (map, left_out) = super::ensure_masters(doc, held)?;
    let added: HashSet<u32> = map.values().copied().filter(|id| !had.contains(id)).collect();
    if added.is_empty() {
        return Ok((map, left_out));
    }
    let from = with_styles_held(doc, from)?;
    let places: Vec<usize> = doc.masters.iter().enumerate().filter(|(_, m)| added.contains(&m.id)).map(|(at, _)| at).collect();
    for at in places {
        let Some(mut master) = doc.masters.get(at).map(|m| Master::clone(m)) else { continue };
        if let Some(pictures) = &mut pictures {
            master.shapes = ShapeList::from_vec(master.shapes.iter().map(|s| pictures.shape(s, FileTies::Kept, 1)).collect::<Result<Vec<_>, _>>()?);
        }
        // The page sheet goes as a shape of its own, so that the colours of its layers are the drawing's too.
        let page_sheet = Arc::new(Shape { sheet: Arc::clone(&master.sheet), ..Shape::default() });
        let list = ShapeList::from_vec(std::iter::once(page_sheet).chain(master.shapes.iter().cloned()).collect());
        let brought = bring_shapes(doc, &from, &list).map_err(|why| Problem::failed(format!("the shapes cannot be pasted: {why}")))?;
        let mut brought = brought.iter().cloned();
        if let Some(page_sheet) = brought.next() {
            master.sheet = Arc::clone(&page_sheet.sheet);
        }
        master.shapes = ShapeList::from_vec(brought.collect());
        doc.masters.set(at, Arc::new(master)).map_err(|_| Problem::failed("a master went away"))?;
    }
    if let Some(pictures) = &pictures {
        pictures.carry_stand_ins(&from.stand_ins, &mut doc.stand_ins);
    }
    Ok((map, left_out))
}

/// The lists of layers of the shapes, rewritten to the layers of page `page` that stand for theirs on page `from_page` of `from` ([`layers::Arrivals::layer_for`]), made where
/// the page has none. A layer of theirs that the page does not take is left off the lists, and `notes` says why. → the shapes, and a word for each hidden layer they were put on.
pub(crate) fn carry_layers(
    doc: &mut Document,
    page: u32,
    from: &Document,
    from_page: u32,
    shapes: Vec<Arc<Shape>>,
    notes: &mut Vec<String>,
) -> Result<(Vec<Arc<Shape>>, Vec<String>), Problem> {
    let mut used: BTreeSet<u32> = BTreeSet::new();
    let mut budget = layers::MemberBudget::default();
    for shape in &shapes {
        each_shape(shape, |s| {
            used.extend(layers::shape_layers_charged(s, &mut budget)?);
            Ok(())
        })?;
    }
    if used.is_empty() {
        return Ok((shapes, Vec::new()));
    }
    let theirs = layers::read_layers(from, from_page)?;
    let repeated = layers::repeated_universals(&theirs);
    let mut arrivals = layers::Arrivals::on(doc, page)?;
    let mut map: HashMap<u32, u32> = HashMap::new();
    let mut hidden = Vec::new();
    for layer in theirs.iter().filter(|l| used.contains(&l.ix)) {
        match arrivals.layer_for(&layers::Arriving::of(layer, &repeated))? {
            layers::Joined::On(ix) => {
                map.insert(layer.ix, ix);
                let word =
                    |name: &str| format!("the layer \"{}\" of the page is hidden: a shape on it alone is not shown", crate::text::shown(name, 64));
                hidden.extend(arrivals.hidden(ix).map(word));
            }
            layers::Joined::Locked(name) => {
                notes.push(format!("the layer \"{}\" of the page is locked, and takes no new member", crate::text::shown(&name, 64)));
            }
            // A name the page cannot take (one an OpenDocument drawing reserves, or none): the shapes are on no layer for it, and it is said.
            layers::Joined::Refused(why) => notes.push(format!("a layer did not come with the shapes: {}", why.message)),
        }
    }
    arrivals.write_and_settle(doc)?;
    let shapes = shapes.iter().map(|s| relayered(s, &map, 0)).collect::<Result<Vec<_>, _>>()?;
    Ok((shapes, hidden))
}

fn relayered(shape: &Arc<Shape>, map: &HashMap<u32, u32>, depth: usize) -> Result<Arc<Shape>, Problem> {
    if depth >= MAX_SHAPE_DEPTH {
        return Err(Problem::failed("shapes are nested too deeply"));
    }
    let mut changed: Option<Shape> = None;
    let held = layers::shape_layers(shape);
    if !held.is_empty() {
        let given: BTreeSet<u32> = held.iter().filter_map(|ix| map.get(ix).copied()).collect();
        let text = given.iter().map(u32::to_string).collect::<Vec<_>>().join(";");
        let mut sheet = (*shape.sheet).clone();
        let was = sheet.cell("LayerMember").cloned().unwrap_or_default();
        let cell = Cell { formula: FormulaSlot::Absent, value: Some(Value::from_text(&text)), error: None, ..was };
        sheet.set_cell(&diacraft_doc::CellAddr::direct("LayerMember"), cell)?;
        changed.get_or_insert_with(|| (**shape).clone()).sheet = Arc::new(sheet);
    }
    if !shape.children.is_empty() {
        let members = shape.children.iter().map(|m| relayered(m, map, depth + 1)).collect::<Result<Vec<_>, _>>()?;
        if shape.children.iter().zip(&members).any(|(was, now)| !Arc::ptr_eq(was, now)) {
            changed.get_or_insert_with(|| (**shape).clone()).children = ShapeList::from_vec(members);
        }
    }
    Ok(changed.map_or_else(|| Arc::clone(shape), Arc::new))
}

/// Whether the formula `source` names, by something other than what looks after (`Sheet.<id>`, and the master stem and `ID` of a shape of `stems`, copied with no name of its own),
/// what did not come with the shapes: a shape by a name no shape of theirs has, or a page, a master or a style. `ThePage!` and `TheDoc!` are the drawing the shapes are pasted into.
fn names_outside(source: &str, names: &HashSet<String>, stems: &HashMap<u32, Arc<str>>) -> bool {
    if !source.contains('!') {
        return false;
    }
    let Ok(chains) = diacraft_formula::qualifier_chains(source) else { return false };
    chains.iter().any(|chain| {
        let Some(Some(qualifier)) = chain.first() else { return false };
        let path = &qualifier.path;
        let Some(head) = path.first().map(|segment| segment.name.to_ascii_lowercase()) else { return false };
        match head.as_str() {
            "thepage" | "thedoc" => false,
            "pages" | "masters" | "styles" => true,
            "sheet" => false,
            _ => {
                let whole = path.iter().map(|segment| segment.name.to_ascii_lowercase()).collect::<Vec<_>>().join(".");
                !head.starts_with("sheet.") && !names.contains(&whole) && remap::instance_named(path, stems).is_none()
            }
        }
    })
}

fn frozen_names(shape: &Arc<Shape>, names: &HashSet<String>, stems: &HashMap<u32, Arc<str>>, depth: usize) -> Result<Arc<Shape>, Problem> {
    if depth >= MAX_SHAPE_DEPTH {
        return Err(Problem::failed("shapes are nested too deeply"));
    }
    let outside: Vec<_> = remap::cells(&shape.sheet)
        .into_iter()
        .filter_map(|(addr, cell)| {
            let FormulaSlot::Local(formula) = &cell.formula else { return None };
            (cell.value.is_some() && names_outside(&formula.source, names, stems))
                .then(|| (addr, Cell { formula: FormulaSlot::Absent, error: None, ..cell.clone() }))
        })
        .collect();
    let mut changed: Option<Shape> = None;
    if !outside.is_empty() {
        let mut sheet = (*shape.sheet).clone();
        for (addr, cell) in outside {
            sheet.set_cell(&addr, cell)?;
        }
        changed.get_or_insert_with(|| (**shape).clone()).sheet = Arc::new(sheet);
    }
    if !shape.children.is_empty() {
        let members = shape.children.iter().map(|m| frozen_names(m, names, stems, depth + 1)).collect::<Result<Vec<_>, _>>()?;
        if shape.children.iter().zip(&members).any(|(was, now)| !Arc::ptr_eq(was, now)) {
            changed.get_or_insert_with(|| (**shape).clone()).children = ShapeList::from_vec(members);
        }
    }
    Ok(changed.map_or_else(|| Arc::clone(shape), Arc::new))
}

/// Brings into `doc`, onto `page`, what the shapes of a copy from another drawing use, and gives the shapes that name it.
pub(super) fn adopt(doc: &mut Document, page: u32, c: &Contents, foreign: &Foreign) -> Result<Adopted, Problem> {
    let mut notes = Vec::new();
    let mut pictures = Pictures::of(doc)?;
    pictures.bringing(&c.from.stand_ins);
    let shapes = c.entries.iter().map(|e| pictures.shape(&e.shape, FileTies::Kept, 0)).collect::<Result<Vec<_>, _>>()?;
    let mut from = (*c.from).clone();
    let mut brought: Vec<Arc<Master>> = Vec::with_capacity(c.masters.len());
    for master in &c.masters {
        let members = master.shapes.iter().map(|s| pictures.shape(s, FileTies::Kept, 1)).collect::<Result<Vec<_>, _>>()?;
        let mut master = Master::clone(master);
        master.shapes = ShapeList::from_vec(members);
        brought.push(Arc::new(master));
    }
    from.masters = brought.into_iter().collect();
    let (map, mut copying) = masters(doc, &from, foreign, &shapes, &mut notes)?;
    let shapes = copying.rename_uses(doc, shapes);
    let shapes = shapes.iter().map(|s| with_masters(s, &map, false, 0)).collect::<Result<Vec<_>, _>>()?;
    let list =
        bring_shapes(doc, &from, &ShapeList::from_vec(shapes)).map_err(|why| Problem::failed(format!("the shapes cannot be pasted: {why}")))?;
    let shapes = data_graphic::bring_definitions(doc, &from, list.iter().cloned().collect(), &mut notes)?;
    // The members of a data graphic stand their gap from their shape by a row of the page they are on.
    data_graphic::carry_gap(doc, page, &shapes)?;
    let (shapes, hidden) = carry_layers(doc, page, &from, c.page, shapes, &mut notes)?;
    notes.extend(hidden);
    let mut names: HashSet<String> = HashSet::new();
    for shape in &shapes {
        each_shape(shape, |s| {
            names.extend([&s.name_u, &s.name].into_iter().flatten().map(|n| n.to_ascii_lowercase()));
            Ok(())
        })?;
    }
    pictures.carry_stand_ins(&c.from.stand_ins, &mut doc.stand_ins);
    let stems = super::instance_stems(c)?;
    let shapes = shapes.iter().map(|s| frozen_names(s, &names, &stems, 0)).collect::<Result<Vec<_>, _>>()?;
    let entries = shapes.into_iter().zip(&c.entries).map(|(shape, e)| Entry { shape, lifted_by: e.lifted_by, leaves: e.leaves.clone() }).collect();
    Ok(Adopted { entries, notes })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/copy/clipboard/adopt/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/draw/copy/clipboard/adopt/kani_proofs.rs"]
mod kani_proofs;
