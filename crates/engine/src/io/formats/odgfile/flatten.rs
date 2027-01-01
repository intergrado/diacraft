//! The copy of the drawing an `.odg` save hands the writer: **each shape the file does not hold yet is flattened to what a new shape of an `.odg`
//! is**, and the engine's model is not changed. What a flattened shape holds, what is carried and what is said are in `docs/commands/file.md`.
//!
//! The writer writes a new shape as a native element, and the engine's new shapes are not that: an instance holds only its pin, a stencil shape links
//! to its style sheet, formatted text holds rows, and `connector.add` writes no route cell the writer reads. So a flattened shape keeps its links to
//! its master, has the root style's, and holds its frame and style cells as the constants they resolve to, its `Geometry` and `Connection` sections
//! merged with the master's and, for a connector, its route style. Everything else it holds is carried in
//! DiaCraft's data, and the three losses left are classed ([`KINDS`]). Which shapes are flattened is [`flatten`]'s doc. Each step counts against
//! [`MAX_STEPS`], and each copy is charged to the memory a save may hold before it is made ([`Work::charge`]).

mod basis;
pub(super) mod came_back;
mod context;
mod copies;
mod effects;
pub(super) mod empty_groups;
mod entry;
mod faces;
mod flattened;
pub(crate) mod flattener;
mod group_names;
mod own_styles;
mod shapes;
mod style_names;
mod walk;
mod work;

pub(crate) use basis::Basis;
pub(crate) use came_back::{flatten, is_of_an_object};
pub(crate) use copies::give_copies;
pub(crate) use flattened::Flattened;
pub(crate) use work::{Look, TOO_MUCH, Work};

use came_back::check_object;
use context::Context;
use flattener::Flattener;
use std::collections::HashMap;
use std::sync::Arc;

use crate::draw::{PathStyle, Reader as DrawReader};
use crate::formatting::{LookReader, look_eval_ctx};
use diacraft_doc::package::OBJECT_ELEMENTS;
use diacraft_doc::{Cell, CellName, Document, FormulaSlot, MAX_SHAPE_DEPTH, Master, Owner, Resolver, Shape, ShapeList, ShapeRef};
use diacraft_odg::TEXT_OBJECT_ROW;

use crate::import::of_count;
use crate::{counted, said};

pub(crate) use effects::shown_effects;

/// The name of the `User` row the reader gives an object DiaCraft cannot draw and has no picture of (`crates/render/src/painting/picture/placeholder.rs`).
const OBJECT_ROW: &str = "ODFObject";

/// The most steps one flattening may take (shapes visited, cells resolved and audited, rows and their cells copied): a quarter more than a page of 5,000 BPMN tasks with their flows takes where one
/// group of the page has no name of its own, so that every shape is looked through for what names a group (2,278 steps a task).
pub(crate) const MAX_STEPS: u64 = 14_300_000;

// The kinds of what a new shape holds that the writer does not carry: a bit each, in what a flattened shape remembers of what a save said of it. The line ends, rounded corners, a
// shadow, a text block that is not the whole shape, shape data, the layer and any other cell or section are carried: the writer writes the line ends, and the rest go in DiaCraft's own data on
// the shape's style.
pub(crate) const TEXT_FORMAT: Lost = 16;
pub(crate) const THEME_LINK: Lost = 1024;
pub(crate) const STYLE_LOOK: Lost = 2048;

/// What the writer does not carry, by kind: the bit and the words a warning of the save uses. A kind of loss that is not here is not said.
pub(crate) const KINDS: [(Lost, &str); 3] = [
    (TEXT_FORMAT, said!("text formatting (the character and paragraph settings a style sheet gives the text)")),
    (
        THEME_LINK,
        said!(
            "the link to the Theme style (the file says one parent, so only a shape whose three links are that style keeps it: this one follows no theme when the file is opened again)"
        ),
    ),
    (STYLE_LOOK, said!("a setting of the fill or the line that a style sheet gives by a formula that comes to no value")),
];

/// The colour cells the writer has an attribute for.
const COLOUR_CELLS: [&str; 2] = ["FillForegnd", "LineColor"];

/// One shape flattened by a save.
#[derive(Clone, Debug)]
struct Made {
    source: Arc<Shape>,
    flat: Arc<Shape>,
    lost: Lost,
    master: Option<Arc<Master>>,
    glued: Option<[Option<diacraft_odg::EndGlue>; 2]>,
    style: Option<PathStyle>,
    /// What the page selected of a theme (`theme::SELECTORS`): a shape that follows the `Theme` style through its master changes nothing of its own, or of the master, when its page takes a
    /// theme, and its copy holds the link or the look as constants by what the page selects ([`Flattener::carried_link`]).
    selection: [u32; 7],
    /// The outlines the copy holds and the shape, or the member it is of, leaves to its master ([`Flat::left_sections`]).
    left: Vec<(u32, u32, Option<u32>)>,
}

/// What a flattening made.
#[derive(Debug, Default)]
pub(crate) struct Flat {
    /// The document the writer is given: the model with the shapes flattened. `None` when no shape needed it (the model itself is given).
    pub doc: Option<Document>,
    /// The shapes flattened, which the next save may give again.
    pub made: Flattened,
    /// What is not carried, in words, for the warnings of the save.
    pub notes: Vec<String>,
    /// What it cost: the shapes it visited, the shapes it flattened, the copies it gave again and the steps it took.
    pub visited: u64,
    pub flattened: u64,
    pub reused: u64,
    pub steps: u64,
    /// The bytes of the shapes of the model that the copy replaced: still in the model, so beside what the writer counts.
    pub replaced: u64,
    /// The figure each group of the drawing draws itself ([`group_figures`]), for the writer to write as one more member of the group.
    pub figures: diacraft_odg::GroupFigures,
    /// The shapes whose text is hidden (`HideText` works out to a number that is not 0), for the writer to write as no characters ([`walk::walk`]).
    pub hidden_text: diacraft_odg::HiddenText,
    /// The faces of the texts that name none ([`faces::text_faces`]).
    pub text_faces: diacraft_odg::TextFaces,
    /// What the copies hold for the markup alone: the look a shape takes from the `Theme` style.
    pub looks: flattener::look_of_the_link::Looks,
    /// The glue ids of the groups whose connection rows are the four side middles in an order of their own ([`walk::walk`]).
    pub group_sides: diacraft_odg::GroupSides,
    /// The connection points of the groups that a connector is glued to at one ([`walk::walk`]).
    pub group_points: diacraft_odg::GroupPoints,
    /// The names to draw the groups with whose own name another group of the page has ([`group_names::of_page`]): the drawing and the copy hold their own.
    pub group_drawn: diacraft_odg::GroupDrawn,
    /// The shapes of the copy that stand for members the groups leave to their masters, which the drawing does not hold.
    pub from_master: diacraft_odg::FromMaster,
    /// The `Geometry` sections that shapes of the copy hold, with the values they show, and that the drawing's shapes leave to their masters.
    pub left_sections: diacraft_odg::LeftSections,
    /// What the shapes show of the effect cells that they do not hold themselves, for the writer to make their extrusion from ([`effects::shown_effects`]).
    pub shown_effects: diacraft_odg::ShownEffects,
    /// The bytes those hold, beside what the writer counts.
    pub shown_effects_held: u64,
}

/// What the basis says of one page.
#[derive(Clone, Copy)]
enum PageBasis<'a> {
    Index(&'a diacraft_odg::PageShapes),
    Model,
}

/// Shapes by their place on a page, each to take the place of the one there.
type Placed = Vec<(usize, Arc<Shape>)>;

/// The shapes of one page that are replaced by others (by their place on it), and the page's place in the document.
type Swaps = (usize, Placed);

/// The bits (`KINDS`) of what a shape holds that the writer has no attribute for.
pub(crate) type Lost = u16;

/// How [`constants_with`] copies a member: its place in the group and the member, giving the copy when it is not the member itself.
type MemberCopy<'f> = dyn FnMut(usize, &Arc<Shape>, &mut Work) -> Result<Option<Arc<Shape>>, String> + 'f;

impl PageBasis<'_> {
    /// Whether the file's own markup for `name` of the shape `id` is the value the constant `cell` holds. With no file there is no markup to ask.
    fn native_cell_is(&self, id: u32, name: &str, cell: &Cell) -> bool {
        match self {
            PageBasis::Index(page) => page.native_cell_is(id, name, cell),
            PageBasis::Model => false,
        }
    }

    /// Whether the shape is the file's: the index holds it, or (with no file) it holds the data of one.
    fn holds(&self, shape: &Shape) -> bool {
        match self {
            PageBasis::Index(page) => page.ordinal(shape.id).is_some(),
            PageBasis::Model => shape.ext.get().is_some_and(|data| data.odf != diacraft_doc::OdfShape::default()),
        }
    }
}

/// Whether the element called `name` (as the file wrote it, prefix and all) is one that makes a frame an object. **The local name decides, and no namespace**: the model
/// keeps an element's name as written and has lost the declarations of the ancestors that bound its prefix, so a frame that binds `draw` to another prefix is told by what
/// follows the colon. That errs toward refusing: a picture frame that keeps a child of another namespace with one of these local names is refused too.
fn is_object_element(name: &str) -> bool {
    let local = name.rsplit_once(':').map_or(name, |(_, local)| local);
    OBJECT_ELEMENTS.contains(&local)
}

/// Whether `shape` is an **object**: a foreign shape (a picture frame) that the reader read from a frame that holds an object, or any shape whose text holds the frame of one.
/// A picture frame with **no picture** has the `User` row `ODFObject`, which names it for the box that stands for it; one **with a picture** (its replacement,
/// which the shape shows) has no row, and its object's element is among the children the shape keeps; a shape whose **text holds the frame of an object** has the row
/// [`TEXT_OBJECT_ROW`], which the reader gives it because the model keeps nothing of that frame. Only the shape's own sections and (for a picture frame) top-level kept
/// children are looked at, each charged a step in `work` before it is looked at, so that many copies of a shape that holds a great deal are refused by the cap and are not
/// walked one by one without a limit. **A shape that is not a picture frame is charged its sections** and the rows of its `User` section, since any shape's `User` section can
/// hold the row of a text.
pub(crate) fn is_object(shape: &Shape, work: &mut Work) -> Result<bool, String> {
    // **A callout, a dimension line and a 3-D scene are no object here**: they have no entry of the package, and a copy of one is written
    // as its own element again from the element the shape holds ([`diacraft_odg::write::holds_object_element`]).
    if diacraft_odg::write::holds_object_element(shape) {
        return Ok(false);
    }
    let foreign = shape.kind == diacraft_doc::ShapeType::Foreign;
    for section in shape.sheet.sections.iter() {
        work.tick(1)?;
        if section.name.as_str() != "User" {
            continue;
        }
        work.tick(section.rows.len() as u64)?;
        let marks = |name: &str| name == TEXT_OBJECT_ROW || (foreign && name == OBJECT_ROW);
        if section.rows.iter().any(|r| r.name.as_deref().is_some_and(marks)) {
            return Ok(true);
        }
    }
    if !foreign {
        return Ok(false);
    }
    work.tick((shape.passthrough.len() + shape.ext.get().map_or(0, |data| data.odf.kept.kept.len())) as u64)?;
    Ok(keeps_an_object(shape))
}

/// Whether the element of an object is among the top-level children that `shape` keeps: those that the `.odg` reader keeps are in the `odf` slot of the shape, and what the model made itself may be in
/// `passthrough`.
fn keeps_an_object(shape: &Shape) -> bool {
    let odf = shape.ext.get().map(|data| &data.odf.kept.kept);
    let is_object = |p: &diacraft_doc::Placed| matches!(&p.node, diacraft_doc::RawNode::Element(e) if is_object_element(&e.name));
    shape.passthrough.iter().any(is_object) || odf.is_some_and(|kept| kept.iter().any(is_object))
}

/// Whether the shape of the page's top level is flattened as a new one: the file does not hold it, or it is a group of the file that the writer writes anew ([`written_anew`])
/// and that no save flattened (`flattened_before`; one a save did is judged by that copy). **An object the file does not hold** is refused unless the drawing holds it whole ([`check_object`]). Only a
/// foreign shape is looked into, so a drawing of plain shapes costs no step more.
fn written_as_new(shape: &Shape, (page, held): (u32, PageBasis<'_>), flattened_before: bool, work: &mut Work) -> Result<bool, String> {
    if held.holds(shape) {
        return Ok(!flattened_before && written_anew(shape, held, work)?);
    }
    check_object(shape, page, work)?;
    Ok(true)
}

/// Whether the writer writes `shape`, a group of the file, anew (`diacraft_odg::write`'s replaced groups): it has members, and the file holds none of them at any depth, as when a
/// command made every one again (the Planting Key showing other parts, `orgchart.change_family`, Change Shape). Its element goes and another is made, so the engine flattens it as a new shape and
/// names it as a new group ([`group_names`]): a `draw:g` with no name has no key to find its data by. **A group of the file as it was read costs no step**: its first member is the file's, and the
/// visit of the group pays for the look. Past it, a step for each member looked at, and a group deeper than the model allows (`MAX_SHAPE_DEPTH`) is no group a command made, so it is left as it is.
/// With no file (`PageBasis::Model`) there is no group of the file to write anew.
fn written_anew(shape: &Shape, held: PageBasis<'_>, work: &mut Work) -> Result<bool, String> {
    if !matches!(held, PageBasis::Index(_)) || shape.children.iter().find(|m| !m.del).is_none_or(|first| held.holds(first)) {
        return Ok(false);
    }
    let mut groups: Vec<(&Shape, usize)> = vec![(shape, 1)];
    while let Some((group, depth)) = groups.pop() {
        if depth > MAX_SHAPE_DEPTH {
            return Ok(false);
        }
        for member in group.children.iter() {
            work.tick(1)?;
            if member.del {
                continue;
            }
            if held.holds(member) {
                return Ok(false);
            }
            if member.has_members() {
                groups.try_reserve(1).map_err(|_| "there is not enough memory to save the new shapes".to_owned())?;
                groups.push((member, depth.saturating_add(1)));
            }
        }
    }
    Ok(true)
}

/// [`flatten`] for a save from the model alone ([`Basis::Model`]): `before` is what an earlier save flattened (none for a drawing no `.odg` has stood on). **`DrawingSizeType` is kept**: the
/// model writer carries a page cell no attribute holds in DiaCraft's own document file, and a drawing that comes back from the file has its preset size.
pub(crate) fn flatten_model(doc: &Document, before: &Flattened, room: u64, look: Look) -> Result<Flat, String> {
    flatten_on(doc, Basis::Model, before, &mut Work::of_a_save(room, look))
}

/// What the save says once of what a copy lost that an earlier save did not (`previous`), by kind, counting the shape at `at`.
fn note_lost(dropped: &mut HashMap<Lost, (u64, (u32, u32))>, previous: Lost, lost: Lost, at: (u32, u32)) {
    let fresh = lost & !previous;
    for (bit, _) in KINDS {
        if fresh & bit != 0 {
            let slot = dropped.entry(bit).or_insert((0, at));
            slot.0 = slot.0.saturating_add(1);
        }
    }
}

/// What a save into the file does with a shape of the top level that the file holds and that no save flattened itself: `Some(false)` flattens it (an earlier save flattened it as a member of a
/// group), `Some(true)` walks it for the members it flattens ([`holds_members_to_flatten`]), and `None` leaves it.
fn held_again(shape: &Shape, held: PageBasis<'_>, before: &Flattened, page: u32) -> Option<bool> {
    if before.inside.contains_key(&(page, shape.id)) {
        return Some(false);
    }
    (matches!(held, PageBasis::Index(_)) && holds_members_to_flatten(shape, held, before, page)).then_some(true)
}

/// Whether the group of the file `shape` holds, at any depth, a member the save flattens: one the file does not hold (a new shape put into it), one an earlier save flattened
/// or a group whose element is another now.
/// One look at each member, no deeper than the model allows.
fn holds_members_to_flatten(shape: &Shape, held: PageBasis<'_>, before: &Flattened, page: u32) -> bool {
    let mut groups: Vec<(&Shape, usize)> = vec![(shape, 1)];
    while let Some((group, depth)) = groups.pop() {
        for member in group.children.iter() {
            // (A deleted-member marker is no shape of the file or of the model.)
            if member.del {
                continue;
            }
            if !held.holds(member) || before.was_flattened(page, member.id) || empty_groups::may_change_its_element(member, held) {
                return true;
            }
            if depth < MAX_SHAPE_DEPTH && !member.children.is_empty() {
                groups.push((member, depth.saturating_add(1)));
            }
        }
    }
    false
}

/// The flattening, for either [`Basis`].
pub(crate) fn flatten_on(doc: &Document, held: Basis<'_>, before: &Flattened, work: &mut Work) -> Result<Flat, String> {
    let (plain, copies) = own_styles::as_own_cells(doc, (held, before), crate::theme::theme_style_id(doc), work)?.unzip();
    let mut flat = flatten_shapes(plain.as_ref().unwrap_or(doc), held, before, work)?;
    flat.made.own_styles = copies.unwrap_or_default();
    flat.doc = flat.doc.or(plain);
    memberless_groups_as_shapes(doc, before, &mut flat);
    Ok(flat)
}

/// **A group with no members that draws something of its own, a figure or words, is written as the plain shape** (Convert to Group of a plain shape makes one): a `draw:g` holds its
/// members and neither, so the copy the writer is given holds it as the shape it draws, and the save says so. A group with no members that draws nothing (an empty `draw:g` of a file) is left as
/// it is. One walk of the shapes, no deeper than the model allows.
fn memberless_groups_as_shapes(doc: &Document, before: &Flattened, flat: &mut Flat) {
    flat.made.memberless = before.memberless.clone();
    let source = flat.doc.as_ref().unwrap_or(doc);
    let resolver = Resolver::new(source);
    let mut found: Vec<(u32, Vec<u32>, u32)> = Vec::new();
    for page in source.pages.iter() {
        let mut stack: Vec<(&ShapeList, Vec<u32>)> = vec![(&page.shapes, Vec::new())];
        while let Some((list, base)) = stack.pop() {
            for (i, shape) in list.iter().enumerate() {
                let Ok(i) = u32::try_from(i) else { break };
                // A part of a master's shape draws what its master gives it.
                let draws =
                    shape.text.is_some() || shape.master_shape.is_some() || shape.sheet.sections.iter().any(|s| s.name.as_str() == "Geometry");
                if crate::draw::is_memberless_group(shape) && draws {
                    let mut path = base.clone();
                    path.push(i);
                    let at = ShapeRef { owner: Owner::Page(page.id), path };
                    // A part whose master gives it members is a group with members.
                    if !crate::draw::has_members(&resolver, &at, shape) {
                        found.push((page.id, at.path, shape.id));
                    }
                } else if !shape.children.is_empty() && base.len() < MAX_SHAPE_DEPTH {
                    let mut path = base.clone();
                    path.push(i);
                    stack.push((&shape.children, path));
                }
            }
        }
    }
    if found.is_empty() {
        return;
    }
    let mut fresh: Vec<(u32, u32)> = Vec::new();
    for (page, _, shape) in &found {
        if flat.made.memberless.insert((*page, *shape)) {
            fresh.push((*page, *shape));
        }
    }
    let mut out = flat.doc.take().unwrap_or_else(|| doc.clone());
    for (page, path, _) in &found {
        if let Some(shape) = crate::draw::shape_mut(&mut out, *page, path) {
            shape.kind = diacraft_doc::ShapeType::Shape;
        }
    }
    flat.doc = Some(out);
    let Some(&(first_page, first)) = fresh.first() else { return };
    let n = fresh.len();
    let first_place = doc.pages.iter().position(|page| page.id == first_page).map_or(1, |at| at.saturating_add(1));
    let pair = counted!(
        "{n} group with no members was written as a plain shape (the first is shape {first} on page {first_place}): an .odg file holds no group without members, so it is a plain shape when the file is opened again",
        "{n} groups with no members were written as plain shapes (the first is shape {first} on page {first_place}): an .odg file holds no group without members, so it is a plain shape when the file is opened again"
    );
    let said = of_count(pair, u64::try_from(n).unwrap_or(u64::MAX));
    flat.notes.push(said.replace("{first}", &first.to_string()).replace("{first_place}", &first_place.to_string()));
}

/// The shapes of the drawing that are flattened ([`flatten_on`]).
fn flatten_shapes(doc: &Document, held: Basis<'_>, before: &Flattened, work: &mut Work) -> Result<Flat, String> {
    let mut flat = Flat::default();
    let context = Context::of(doc);
    let same_context = before.context.as_ref().is_some_and(|c| c.is(doc));
    let masters: HashMap<u32, &Arc<Master>> = doc.masters.iter().map(|m| (m.id, m)).collect();
    let mut picked = shapes::new_picked(before);
    let mut eval = look_eval_ctx();
    // A deleted-member marker is no shape of the drawing and is copied as it is: the writer gives it no element and keeps it in DiaCraft's data.
    let look = LookReader::new(doc, &mut eval);
    let draw = DrawReader::new(doc);
    flat.figures = shapes::figures(doc, (&look, &draw, &masters), work)?;
    picked.shown = shapes::hidden_walk(doc, (&look, &draw, &masters), &mut flat, work)?;
    shapes::shown_bevels(doc, &mut flat, work)?;
    let (theme, from_vsdx) = shapes::theme_and_vsdx(doc);
    let ctx = shapes::Ctx { doc, held, before, look: &look, draw: &draw, masters: &masters, same_context, theme, from_vsdx };
    shapes::pick_pages(&ctx, &mut picked, &mut flat, work)?;
    let named = shapes::name_groups(&ctx, &mut picked, &mut flat, work)?;
    if let Some(out) = shapes::apply_page_cells(&ctx, &mut picked, &mut flat, work) {
        shapes::flatten_picked(&ctx, picked, context, &mut flat, out, work)?;
    }
    shapes::outlines_for_the_file(&ctx, &mut flat, work)?;
    shapes::put_names(&ctx, &named, &mut flat, work)?;
    Ok(flat)
}

/// **The figure each group of `doc` draws itself, as the writer writes it** (`diacraft_odg::WriteOptions::group_figures`): by the `ID` of the page and of the
/// group, a sheet of the group's frame, turn, `DisplayMode` and style cells (the fill, the line and the shadow it shows) and of its `Geometry` sections once its master's are merged in, each cell with the
/// value it works out to for the group ([`Flattener::figure`]). A group's own `Geometry` is most often its master's (a face's disc, a cylinder's body), which the model holds on the master and the
/// writer, which reads the model's cells as they are, does not reach: the engine works it out for it. Groups at every depth of every page are looked at, a step each; one with no `Geometry` gives
/// none. A group's figure that cannot be worked out within a shape's caps (more sections or rows than a save writes) gives none: the group is written as it is, its figure riding in its entry.
/// Each sheet made is charged to the copy's memory ([`Work::charge`]) as a flattened shape is.
fn group_figures<'d, 'c>(
    doc: &'d Document,
    (look, draw, masters): (&LookReader<'d, 'c>, &DrawReader<'d>, &HashMap<u32, &'d Arc<Master>>),
    work: &mut Work,
) -> Result<HashMap<(u32, u32), Arc<Shape>>, String> {
    let mut out = HashMap::new();
    let (glued, names) = (HashMap::new(), HashMap::new());
    for page in &doc.pages {
        if page.shapes.iter().all(|s| s.children.is_empty()) {
            continue;
        }
        let one = Flattener {
            look,
            draw,
            page: page.id,
            pos: 0,
            glued: &glued,
            masters,
            theme: None,
            themed_page: crate::theme::selection_of(doc, page.id).unwrap_or_default().is_themed(),
            group_names: &names,
            page_held: PageBasis::Model,
            from_vsdx: false,
            members: None,
        };
        let mut stack: Vec<(ShapeRef, &Arc<Shape>)> = Vec::new();
        for (pos, shape) in page.shapes.iter().enumerate().rev() {
            stack.push((ShapeRef::top(Owner::Page(page.id), u32::try_from(pos).map_err(|_| "a page has too many shapes".to_owned())?), shape));
        }
        while let Some((at, shape)) = stack.pop() {
            work.tick(1)?;
            if !shape.has_members() || at.path.len() > MAX_SHAPE_DEPTH {
                continue;
            }
            if let Some(figure) = one.figure(shape, &at, work)? {
                // The shape is held beside the drawing for the save: charged as a copy is, by the measure of `hold.rs`, before it is kept.
                let bytes = work.price(&figure);
                work.charge(0, bytes)?;
                let figure = Arc::new(figure);
                out.try_reserve(1).map_err(|_| "there is not enough memory to save the groups' own figures".to_owned())?;
                out.insert((page.id, shape.id), figure);
            }
            for (place, member) in shape.children.iter().enumerate().rev() {
                stack.push((at.child(u32::try_from(place).map_err(|_| "a group has too many members".to_owned())?), member));
            }
        }
    }
    Ok(out)
}

/// The words of the formulas the copy writes as their values ([`Work::formulas_lost`]): none for none.
fn formulas_lost_words(n: u64) -> Option<String> {
    let pair = counted!(
        "{n} formula of the shapes' own cells (the place, size or turn of a member of a group or of a line) is written as the value it gives: the file read again holds the value, not the formula",
        "{n} formulas of the shapes' own cells (the place, size or turn of a member of a group or of a line) are written as the values they give: the file read again holds the values, not the formulas"
    );
    (n > 0).then(|| of_count(pair, n))
}

/// The warnings of what new shapes lost that the writer does not carry, by kind: how many shapes lost it, and the first.
fn lost_notes(dropped: &HashMap<Lost, (u64, (u32, u32))>, doc: &Document) -> Vec<String> {
    let mut notes = Vec::new();
    for (bit, what) in KINDS {
        let Some((count, (page, shape))) = dropped.get(&bit).copied() else { continue };
        let place = doc.pages.iter().position(|held| held.id == page).map_or(1, |at| at.saturating_add(1));
        let pair = counted!(
            "{why} of {n} new shape was not written to the file, which will be missing when it is opened again (the first is shape {shape} on page {place}): the .odg save has no attribute for it yet",
            "{why} of {n} new shapes were not written to the file, which will be missing when it is opened again (the first is shape {shape} on page {place}): the .odg save has no attribute for it yet"
        );
        let said = of_count(pair, count).replace("{shape}", &shape.to_string()).replace("{place}", &place.to_string());
        // What was lost is put in last.
        notes.push(said.replace("{why}", what));
    }
    notes
}

/// A colour cell that holds `RGB(r,g,b)` of the colour it shows, as the constant it stands for. A colour a person chooses is written so by the
/// format commands (`F="RGB(r,g,b)"`, `V="#rrggbb"`), which is the colour and no more: the formula names no cell, and a file holds the colour as the
/// attribute of a style. Any other formula in a style cell is a formula (a theme's, say), which the writer refuses in words.
pub(crate) fn constant_colour(cell: &Cell) -> Option<Cell> {
    let FormulaSlot::Local(formula) = &cell.formula else { return None };
    let source: &str = &formula.source;
    let inside = source.trim().strip_prefix("RGB(")?.strip_suffix(')')?;
    let mut parts = inside.split(',');
    let mut rgb = [0u8; 3];
    for slot in &mut rgb {
        *slot = parts.next()?.trim().parse::<u8>().ok()?;
    }
    if parts.next().is_some() {
        return None;
    }
    let shown = format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]);
    cell.value.as_ref()?.text().eq_ignore_ascii_case(&shown).then(|| Cell { formula: FormulaSlot::Absent, ..cell.clone() })
}

/// The shape with the `RGB(r,g,b)` colours a person chose made constants (see [`constant_colour`]), and its members the same way; `None` when nothing changed, so
/// that a shape the save does not touch is the very shape it was. **A colour cell the file's own markup already says the value of is left as it is**, and so is one
/// that still holds the expression the file gave it or the last save carried: its formula is the file's, beside the attribute, and the writer
/// carries it with its fingerprint. `depth` counts the levels so far, held to the model's own bound.
fn constants(shape: &Arc<Shape>, held: PageBasis<'_>, depth: usize, work: &mut Work) -> Result<Option<Arc<Shape>>, String> {
    constants_with(shape, held, depth, work, &mut |_, member, work| constants(member, held, depth + 1, work))
}

/// [`constants`] of the shape's own cells, with each member copied by `copy_member`.
fn constants_with(
    shape: &Arc<Shape>,
    held: PageBasis<'_>,
    depth: usize,
    work: &mut Work,
    copy_member: &mut MemberCopy<'_>,
) -> Result<Option<Arc<Shape>>, String> {
    work.tick(1)?;
    // A colour cell the file already says the value of holds the file's own formula (a colour DiaCraft wrote with its `RGB(r,g,b)` beside the attribute):
    // it is left as it is, so the formula and its fingerprint stay. A value the file does not say is the person's, and the writer takes a constant for it.
    // **A group's own colours stay as they are**: its cells are written whole in its entry in DiaCraft's document file, the formula beside the
    // value, and its face takes the value; without that, a group read from a file and saved into it would lose the `RGB(r,g,b)` an org chart family gives it, and the save would be an edit of nothing.
    let own_colours: &[&str] = if empty_groups::is_kept_in_an_entry(shape, held) { &[] } else { &COLOUR_CELLS };
    let swapped: Vec<(CellName, Cell)> = own_colours
        .iter()
        .filter_map(|name| {
            let cell = shape.sheet.cell(name)?;
            if matches!(held, PageBasis::Index(page) if page.matches_shape_colour_formula(shape.id, name, cell)) {
                return None;
            }
            let constant = constant_colour(cell)?;
            (!held.native_cell_is(shape.id, name, &constant)).then(|| (CellName::new(name), constant))
        })
        .collect();
    // **The colours of the runs stay as they are**: the writer writes the value and carries the formula in DiaCraft's data, so the formula a person or a master gave a run comes back
    // (without that, an org chart name's colour, read from a file and saved into it, would lose its formula and make the save an edit of nothing).
    let mut members: Option<Vec<Arc<Shape>>> = None;
    if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
        for (at, member) in shape.children.iter().enumerate() {
            // A deleted-member marker is copied as it is.
            if member.del {
                continue;
            }
            let Some(new) = copy_member(at, member, work)? else { continue };
            if members.is_none() {
                let list = (shape.children.len() as u64).saturating_mul(8);
                work.charge(0, list.saturating_add(shape.children.len() as u64 / diacraft_doc::CHUNK as u64 * 8))?;
                let mut all: Vec<Arc<Shape>> = Vec::new();
                all.try_reserve_exact(shape.children.len()).map_err(|_| "there is not enough memory to save the shapes".to_owned())?;
                all.extend(shape.children.iter().cloned());
                members = Some(all);
            }
            if let Some(slot) = members.as_mut().and_then(|all| all.get_mut(at)) {
                *slot = new;
            }
        }
    }
    if swapped.is_empty() && members.is_none() {
        return Ok(None);
    }
    // The copy is charged before it is made: a shape whose sheet changes is a second sheet beside the model's, and a group that holds changed members is a
    // second list of them (charging neither would abort the save of a drawing of 175,000 members whose colours a person had chosen).
    let own = if swapped.is_empty() { 0 } else { work.price(shape) };
    work.charge(own, own.saturating_add(std::mem::size_of::<Shape>() as u64))?;
    let mut copy = Shape::clone(shape);
    if !swapped.is_empty() {
        let counted = copy.counted_sheet();
        // (A colour cell the shape holds is put over by its own name: no cell is made, so no node moves.)
        for (name, cell) in swapped {
            counted.sheet.cells.insert(name, cell);
        }
    }
    if let Some(all) = members {
        copy.children = ShapeList::from_vec(all);
    }
    Ok(Some(Arc::new(copy)))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/flatten/fixtures.rs"]
pub(crate) mod fixtures;

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/flatten/probes.rs"]
pub(crate) mod probes;

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/flatten/tests.rs"]
mod tests;
