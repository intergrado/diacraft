//! Opens a BPMN 2.0 model, and an XPDL package ([`xpdl`]), as a new drawing made of the BPMN masters DiaCraft ships.
//!
//! The reader ([`diacraft_bpmn`]) says what each page shows, in plain values; here that becomes a drawing. Each element is an instance of its master with the Shape Data that says its kind
//! (`rows`), each pool the structure a Pool's drop makes (`pools`), what an expanded sub-process holds its members (`scopes`), each flow a connector glued to its two ends (`links`), and the envelope of a message flow a Message on it (`envelopes`). The colors and label places of the file go onto the shapes (`look`), and its resources and roles into the drawing's list and the activities' rows (`roles`). A
//! page with positions is drawn where the file says, and one without is laid out (`grid`, `arrange`). The Shape Data that DiaCraft itself wrote into a file goes back on (`own`), and what a
//! later save as BPMN has to say again is kept in `User` rows (`user_rows`). The settings that other programs have in the file go into DiaCraft's data, each named by a row of what holds it (`settings`).
//! The scenarios of a simulation go there too, with each value under the key of its shape (`simulation`). A collapsed sub-process or a call activity that another diagram shows leads to its page
//! (`subprocess_links`). What could not be kept is told on the card (`words`).
//!
//! An import is a new drawing, as a draw.io file's is: the session keeps no file and no bytes, and the drawing opens clean with nothing to undo. A file is read as BPMN when its name ends in
//! `.bpmn` and no other reader has claimed its bytes. [`write`] makes a BPMN file of a drawing, [`written`] says what it could not hold, and `replaced` what a save over an earlier form of the
//! model would remove. DiaCraft writes no XPDL file.
//!
//! **One reader, two fronts.** Both readers give the same plain lists, so all that follows them is here: the drawing, its name, the open and the refusals' kinds. What differs is the names
//! a file is taken by and the words it is refused in.

pub mod write;
pub mod written;
pub mod xpdl;

mod arrange;
mod envelopes;
mod flow_points;
mod grid;
mod links;
mod look;
mod name_box;
mod nodes;
mod own;
mod placeless;
mod pools;
pub(crate) mod replaced;
mod roles;
mod rows;
mod scopes;
mod settings;
mod simulation;
mod simulation_out;
mod subprocess_links;
mod upright;
mod user_rows;
pub(crate) mod words;

use std::path::Path;
use std::sync::Arc;

use diacraft_bpmn::model::Page;
use diacraft_bpmn::notes::class;
use diacraft_bpmn::{Drawing, ErrorKind, Notes};
use diacraft_doc::Document;

use crate::draw::Problem;
use crate::drawiofile::{Done, keep_to_open_again};
use crate::error::{ImportRefusal, OpenProblem, Result, cannot_import};
use crate::graphpage::arrange::{within, work_out_written};
use crate::graphpage::cells::put;
use crate::graphpage::instances::{Instances, Unmade};
use crate::graphpage::paper::paper_of;
use crate::graphpage::{Meter, NoMemory, blank};
use crate::import::Imported;
use crate::memory::Reservation;
use crate::said;
use crate::stencil::{length, plain};
use crate::{HeldMemory, Session};

/// The longest the drawing's name is, in characters.
const NAME_CHARS: usize = 128;

/// The longest the file's name is, in characters, in a refusal.
const SHOWN_CHARS: usize = 64;

/// The units in an inch of a diagram that does not say.
const USUAL_UNITS: f64 = 96.0;

/// `DrawingSizeType` of a page whose size is its own and no paper's.
const CUSTOM_SIZE: f64 = 3.0;

/// Why the file called `name` is refused.
#[derive(Debug)]
struct Refusal {
    name: String,
    why: Why,
}

#[derive(Debug)]
enum Why {
    /// The file itself: the kind of trouble and the reason.
    File(ErrorKind, String),
    /// The stencil the shapes come from could not be had, or has not come yet.
    Master(Problem),
}

/// A reader of a file of a process model, BPMN's or XPDL's: the file's bytes and the memory the reading may hold.
type Reader = fn(&[u8], usize) -> std::result::Result<Drawing, diacraft_bpmn::Error>;

/// A front's read of a file, from its bytes, its name and the memory reserved, to the drawing.
type Read = fn(&[u8], &str, u64) -> std::result::Result<(Document, Imported), Refusal>;

/// The words a front refuses in.
type Said = fn(&Refusal, &HeldMemory, u64) -> String;

impl Refusal {
    /// The kind of trouble for a read made beside what `held` says: a refusal for memory when something is held is that there is not enough beside it.
    fn problem(&self, held: &HeldMemory) -> OpenProblem {
        match self.why {
            Why::File(ErrorKind::NotAModel, _) => OpenProblem::NotAPackage,
            Why::File(ErrorKind::NotXml | ErrorKind::DocumentType, _) => OpenProblem::Damaged,
            Why::File(ErrorKind::OutOfMemory, _) if held.total() > 0 => OpenProblem::OutOfMemory,
            Why::File(ErrorKind::OutOfMemory | ErrorKind::TooLarge, _) => OpenProblem::TooBig,
            Why::Master(_) => OpenProblem::Unreadable,
        }
    }

    /// Why the file is not taken, for a read made beside what `held` says: `None` where the words are not the reader's of the model.
    fn refusal(&self, held: &HeldMemory) -> Option<ImportRefusal> {
        match self.why {
            Why::File(ErrorKind::NotXml, _) => Some(ImportRefusal::Damaged),
            Why::File(ErrorKind::OutOfMemory, _) if held.total() > 0 => None,
            Why::File(ErrorKind::DocumentType | ErrorKind::NotAModel | ErrorKind::OutOfMemory | ErrorKind::TooLarge, _) => {
                Some(ImportRefusal::Refused)
            }
            Why::Master(_) => None,
        }
    }

    /// What the person is told.
    fn said(&self, held: &HeldMemory, reads: u64) -> String {
        let Refusal { name, why } = self;
        let (kind, reason) = match why {
            Why::File(kind, reason) => (kind, reason),
            Why::Master(problem) => return format!(said!("{name} was not opened. {why}"), name = name, why = problem.message),
        };
        match kind {
            ErrorKind::NotXml => format!(said!("{name} is not a BPMN file DiaCraft can read: {why}."), name = name, why = reason),
            ErrorKind::DocumentType => {
                format!(
                    said!("{name} holds a document type or an entity declaration, which DiaCraft never reads, so it was not opened."),
                    name = name
                )
            }
            ErrorKind::NotAModel => format!(said!("{name} is not a BPMN 2.0 model: its root is not a BPMN definitions element."), name = name),
            ErrorKind::OutOfMemory if held.total() > 0 => beside(reason, held, reads),
            ErrorKind::OutOfMemory | ErrorKind::TooLarge => {
                format!(said!("{name} is a BPMN model DiaCraft cannot read: {why}."), name = name, why = reason)
            }
        }
    }
}

/// What is said of a process model, BPMN's or XPDL's, that the memory left beside what `held` says cannot take.
fn beside(reason: &str, held: &HeldMemory, reads: u64) -> String {
    crate::nativefile::open::memory_beside("bpmn_out_of_memory", reason, held, reads)
}

/// Whether `name` is a BPMN model's.
pub(crate) fn is_named(name: &str) -> bool {
    Path::new(name).extension().and_then(|end| end.to_str()).is_some_and(|end| end.eq_ignore_ascii_case("bpmn"))
}

/// Whether `bytes`, the file called `name`, are for this reader once every reader that knows its files by their bytes has passed on them. A package is left to the VSDX reader.
pub(crate) fn is_ours(name: &str, bytes: &[u8]) -> bool {
    is_named(name) && !crate::import::is_package(bytes)
}

/// Reads `bytes`, the BPMN model called `name`, within `reserved` bytes for the file, what is read of it and the drawing.
fn read(bytes: &[u8], name: &str, reserved: u64) -> std::result::Result<(Document, Imported), Refusal> {
    read_by(diacraft_bpmn::read, bytes, name, reserved)
}

/// Reads `bytes`, the file called `name`, by `reader`, and makes its drawing, within `reserved` bytes.
fn read_by(reader: Reader, bytes: &[u8], name: &str, reserved: u64) -> std::result::Result<(Document, Imported), Refusal> {
    let file_name = Path::new(name).file_name().and_then(|name| name.to_str()).unwrap_or_default();
    let refusal = |why| Refusal { name: crate::shown(file_name, SHOWN_CHARS), why };
    let allowance = usize::try_from(reserved).unwrap_or(usize::MAX);
    let read = reader(bytes, allowance).map_err(|error| refusal(Why::File(error.kind, crate::shown(&error.to_string(), 300))))?;
    let room = reserved.saturating_sub(u64::try_from(bytes.len()).unwrap_or(u64::MAX));
    drawing(read, file_name, room).map_err(|unmade| match unmade {
        Unmade::NoMemory => refusal(Why::File(ErrorKind::OutOfMemory, said!("the drawing needs more memory than is left").to_owned())),
        Unmade::Master(problem) => refusal(Why::Master(problem)),
    })
}

/// The drawing of what the reader read.
fn drawing(read: Drawing, file_name: &str, room: u64) -> std::result::Result<(Document, Imported), Unmade> {
    // What the reader passed over, and the ids of the model, are for the question before a file is replaced, and never told at an open.
    let Drawing { mut pages, definitions_id, target_namespace, resources, settings: mut root, roots, mut notes, simulation, .. } = read;
    own::settle(&mut pages);
    let mut incoming = simulation::Incoming::of(simulation, &resources);
    let listed = roles::list(&resources, |place| incoming.names_resource(place), &mut notes);
    let is_blank = pages.iter().all(|page| page.nodes.is_empty() && page.pools.is_empty() && page.links.is_empty());
    // A drawing too large is refused before one of its shapes is made.
    let mut meter = Meter { left: room };
    pages.iter().try_for_each(|page| charge(page, &grid::frames(page), &mut meter).and_then(|()| roles::charge(page, &listed, &mut meter)))?;
    let kept = std::iter::once(&root).chain(resources.iter().map(|resource| &resource.settings)).chain(roots.iter().map(|one| &one.settings));
    kept.into_iter().try_for_each(|held| settings::charge_one(held, &mut meter))?;
    let mut doc = blank(is_blank)?;
    let stem = Path::new(file_name).file_stem().and_then(|stem| stem.to_str()).unwrap_or_default();
    if !stem.is_empty() {
        doc.title = Arc::from(crate::shown(stem, NAME_CHARS));
    }
    user_rows::of_drawing(Arc::make_mut(&mut doc.sheet), &definitions_id, &target_namespace);
    roles::of_drawing(Arc::make_mut(&mut doc.sheet), &listed);
    let ids = name_pages(&mut doc, &pages);
    let mut meter = Meter { left: room };
    let kept = std::iter::once(&root).chain(resources.iter().map(|resource| &resource.settings)).chain(roots.iter().map(|one| &one.settings));
    kept.into_iter().try_for_each(|held| settings::charge_one(held, &mut meter))?;
    let mut built = Vec::with_capacity(pages.len());
    let mut found = settings::Found::default();
    settings::beside_title(&mut root, &doc.title, &mut notes);
    found.take_document(root);
    found.take_resources(resources.into_iter().map(|resource| resource.settings), &listed);
    found.take_roots(roots);
    for (id, page) in ids.iter().zip(&mut pages) {
        if let Some(named) = doc.page(*id) {
            settings::beside_page(&mut page.settings, &named.name);
        }
        built.push(build(&mut doc, *id, page, &mut meter, (&mut notes, &mut found, &mut incoming))?);
    }
    // Every page has its name and its `ID` now, so a link can name any of them.
    let leading = subprocess_links::find(&pages, &built.iter().map(arrange::Built::shapes).collect::<Vec<_>>());
    let has_envelopes = pages.iter().flat_map(|page| &page.links).any(|link| link.envelope.is_some());
    drop(pages);
    crate::draw::give_letter_languages(&mut doc, |_, _| true);
    let arranged = within(&mut doc, room, |doc| {
        let mut all = arrange::Arranged::default();
        for page in &built {
            all.add(arrange::arrange(doc, page)?);
            finish(doc, page, &listed, &mut notes)?;
        }
        Some(all)
    })?;
    subprocess_links::make(&mut doc, &leading, &mut meter)?;
    found.put(&mut doc);
    // The last that is charged for, so that a drawing never goes without a shape for its simulation.
    incoming.put(&mut doc, &listed, &mut meter, &mut notes);
    if has_envelopes {
        // The glue of an envelope is in its formulas alone, and is recorded for the checks and the moves as at the open of a drawing that holds such glue.
        diacraft_doc::formula_glue::derive_document(&mut doc);
    }
    let mut imported = Imported::of_notes(file_name, &notes, arranged.refused.as_deref().map(|why| (class::LAYOUT_REFUSED, why)));
    imported.left_unrouted = arranged.left_unrouted;
    Ok((doc, imported))
}

/// Puts on the page `built` what waits for its values: the attachment of its boundary events, the containers of the flows, which go by those of the events too, the looks of the shapes and the roles of
/// the activities. What the looks and the roles wrote, and what reads it, is then worked out, and no other cell of the page. `None` when the memory ran out.
fn finish(doc: &mut Document, built: &arrange::Built, listed: &roles::Listed, notes: &mut Notes) -> Option<()> {
    let (page, _) = built.shapes();
    // Before the looks: the name of an event hangs at the handle that the attachment moves, and a box the file gives it wins.
    crate::draw::attached::attach_in_place(doc, page, &built.ties).ok()?;
    scopes::join_flows(doc, page, notes);
    let mut written = look::apply(doc, page, &built.dresses, built.unit);
    written.extend(roles::put(doc, page, &built.activities, listed));
    if !written.is_empty() {
        work_out_written(doc, page, written)?;
    }
    // A model has no setting that says how a sub-process follows its content: one that a shape stands out of keeps its size. A page that takes too much work is left as it is.
    crate::draw::container::keep_sizes(doc, page).ok();
    Some(())
}

/// Gives the drawing a page for each of `pages`, called after its diagram when no earlier page has that name. → their `ID`s.
fn name_pages(doc: &mut Document, pages: &[Page]) -> Vec<u32> {
    let mut ids = Vec::with_capacity(pages.len());
    for (at, page) in pages.iter().enumerate() {
        let held = if at == 0 { doc.pages.get(0).map(|first| first.id) } else { doc.add_page(None).ok() };
        let Some(id) = held else { break };
        if !page.name.is_empty() && doc.page_named(&page.name, Some(id)).is_none() {
            // A name a drawing cannot hold leaves the page the one it has.
            doc.rename_page(id, &page.name).ok();
        }
        ids.push(id);
    }
    ids
}

/// Charges `meter` for all that [`build`] makes of `page` but the masters, which a drawing has once.
fn charge(page: &Page, frames: &grid::Frames, meter: &mut Meter) -> std::result::Result<(), NoMemory> {
    own::charge(page, meter)?;
    pools::charge(page, meter)?;
    nodes::charge(page, frames, meter)?;
    links::charge(page, meter)?;
    envelopes::charge(page, meter)?;
    settings::charge(page, meter)
}

/// Puts what `page` holds on the page `id` of `doc`, but the settings of other programs, which it moves to `found`. `incoming` learns which shape is what of the file.
fn build(
    doc: &mut Document,
    id: u32,
    page: &mut Page,
    meter: &mut Meter,
    (notes, found, incoming): (&mut Notes, &mut settings::Found, &mut simulation::Incoming),
) -> std::result::Result<arrange::Built, Unmade> {
    let frames = grid::frames(page);
    if let Some(held) = crate::draw::page_mut(doc, id) {
        let sheet = Arc::make_mut(&mut held.sheet);
        // As on a page that a person starts with: a shape dropped on a flow splits it.
        put(sheet, "PageShapeSplit", plain(1.0));
        // The program of the file drew no line jumps, and a flow that is routed again takes none.
        put(sheet, "LineJumpCode", plain(0.0));
        if let Some((width, height)) = page.size {
            put(sheet, "PageWidth", length(width));
            put(sheet, "PageHeight", length(height));
            put(sheet, "DrawingSizeType", plain(CUSTOM_SIZE));
            let (kind, way) = paper_of(width, height);
            if let Some(kind) = kind {
                put(sheet, "PaperKind", plain(f64::from(kind)));
            }
            put(sheet, "PrintPageOrientation", plain(way.print_code()));
        }
        user_rows::of_page(sheet, page);
    }
    charge(page, &frames, meter)?;
    let pools = pools::make(doc, id, page, &frames)?;
    let mut given = Instances::of(doc, id)?;
    let nodes = nodes::make(doc, id, page, &frames, &mut given, (meter, notes))?;
    let links = links::make(doc, id, page, &links::Ends { frames: &frames, pools: &pools, nodes: &nodes }, &mut given, meter)?;
    let envelopes = envelopes::make(doc, id, page, &links.points, &mut given, meter)?;
    pools::join(doc, id, page, &frames, &pools, &nodes, notes);
    scopes::join(doc, id, page, &nodes, notes);
    own::put(doc, id, page);
    let mut dresses = Vec::new();
    for (pool, made) in page.pools.iter().zip(&pools) {
        look::of_pool(pool, made.frame, &made.lanes, &mut dresses);
    }
    let mut activities = Vec::new();
    for (node, shape) in page.nodes.iter().zip(&nodes) {
        look::of_node(node, *shape, &mut dresses);
        if !node.roles.is_empty() {
            activities.push((*shape, node.roles.clone()));
        }
    }
    for (link, shape) in page.links.iter().zip(&links.ids) {
        look::of_link(link, *shape, &mut dresses);
    }
    let made = settings::Made { page: id, pools: &pools, nodes: &nodes, links: &links.ids, envelopes: &envelopes };
    incoming.take_page(page, &made);
    found.take_page(page, &made);
    let mut built = arrange::Built::new(id, page, &pools, nodes, links);
    built.unit = 1.0 / page.resolution.unwrap_or(USUAL_UNITS);
    built.dresses = dresses;
    built.activities = activities;
    Ok(built)
}

/// Reads `bytes`, the BPMN model at `path`, and makes its drawing the session's. Any refusal is an error in words, and the session is as it was.
pub(crate) fn open(s: &mut Session, cmd: &str, path: &str, bytes: Vec<u8>, reservation: &Reservation) -> Result<Done> {
    open_by(s, cmd, path, bytes, reservation, (read, Refusal::said))
}

/// The open of either front: `read` makes the drawing of the file, and `said` words a refusal.
fn open_by(s: &mut Session, cmd: &str, path: &str, bytes: Vec<u8>, reservation: &Reservation, (read, said): (Read, Said)) -> Result<Done> {
    let size = bytes.len();
    let held = crate::nativefile::open::held_by(s, reservation);
    let (doc, imported) = match read(&bytes, path, reservation.bytes()) {
        Ok(made) => made,
        // In the browser the file waits for the stencil its shapes come from, and is opened again when that has come.
        Err(Refusal { why: Why::Master(problem), .. }) if problem.not_loaded.is_some() && keep_to_open_again(path, &bytes) => {
            return Err(problem.into_engine(cmd));
        }
        Err(refusal) => {
            let words = said(&refusal, &held, reservation.beside_reads());
            return Err(cannot_import(cmd, refusal.problem(&held), refusal.refusal(&held), words));
        }
    };
    drop(bytes);
    let pages = doc.pages.len();
    s.replace_document(cmd, doc)?;
    Ok(Done { imported, form: "xml", pages, bytes: size, diagram: None })
}

/// A BPMN model read with no session, for the command line's `export`: `Ok(None)` for a file with another name and for a package, which the caller gives to the next reader.
///
/// # Errors
/// The words of the refusal.
pub fn read_unattended(bytes: &[u8], name: &str) -> std::result::Result<Option<(Document, Imported)>, String> {
    super::read_unattended(|| is_ours(name, bytes), |room| read(bytes, name, room), |refusal, held, reads| refusal.said(held, reads))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/tests.rs"]
mod tests;
