//! The drawing as a file is to hold it: without the embedded objects, controls and pictures that a person deleted.
//!
//! The session's drawing keeps every part, so that an undo and a paste find the document of a deleted shape. A save is given the drawing [`let_go`] makes of it. **It goes by what named a
//! relationship when the drawing was read** ([`diacraft_doc::package::NamedLeads`]), and by nothing of the part: a relationship that a shape named then and none names now was let go, and one that
//! no shape named is the file's own. With the relationship goes each part that only it led to, and what only those lead to. In doubt a part stays.

mod unshown;

pub use unshown::{Unshown, UnshownKind, UnshownRow, unshown, without_unshown};

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::package::{Care, LeadNames, is_lead};
use diacraft_doc::{ContentTypeRow, Document, Format, Part, Rel, SharedVec, VsdxHeld, is_macro_part};
use diacraft_opc::name::{fold, is_rels_part, lenient_decode, rels_source, resolve};

use crate::parts::macro_type::is_macro_type;
use crate::write::parts_led_to;

/// The end of the key under which the model writer holds the rows of a part that only shapes elsewhere name ([`by_source`]). No name of a part has a backslash.
const AWAY: &str = "\\away";

/// The parts of a drawing's package and what leads from one to another, each part by its place in the list.
struct Graph<'d> {
    parts: Vec<&'d Arc<Part>>,
    by_name: HashMap<String, usize>,
}

impl<'d> Graph<'d> {
    fn of(doc: &'d Document) -> Graph<'d> {
        let parts: Vec<&Arc<Part>> = doc.parts.iter().filter(|part| part.format == Format::Vsdx).collect();
        let by_name = parts.iter().enumerate().rev().map(|(at, part)| (fold(&part.name), at)).collect();
        crate::work::let_go_steps(parts.len());
        Graph { parts, by_name }
    }

    /// The part a relationship leads to, when the drawing holds it.
    fn target(&self, row: &Rel) -> Option<usize> {
        crate::work::let_go_steps(1);
        if row.external { None } else { resolve(&row.source, &row.target).and_then(|name| self.by_name.get(&fold(&name)).copied()) }
    }

    /// The parts that `from` lead to, and those that these lead to, and so on, `from` with them, of those that `within` takes. Each part is looked at once, so a ring of parts ends the walk.
    fn reached(&self, from: impl IntoIterator<Item = usize>, within: impl Fn(usize) -> bool) -> HashSet<usize> {
        let mut found = HashSet::new();
        let mut open: Vec<usize> = from.into_iter().collect();
        while let Some(at) = open.pop() {
            if !within(at) || !found.insert(at) {
                continue;
            }
            if let Some(part) = self.parts.get(at) {
                open.extend(part.rels.iter().filter_map(|row| self.target(row)));
            }
        }
        found
    }

    /// The parts that the relationships part `rels`, held as the bytes it is, leads to; `None` when it does not read.
    fn held_targets(&self, rels: &Part) -> Option<Vec<usize>> {
        let targets = parts_led_to(&fold(&rels.name), &rels.bytes)?;
        crate::work::let_go_steps(targets.len());
        Some(targets.iter().filter_map(|target| self.by_name.get(target).copied()).collect())
    }

    /// The parts of `candidates` that `roots` lead to, those that these lead to, and so on. `as_bytes` are the relationships parts of candidates that are held as bytes: those of a part that stays count
    /// too, and one of them that does not read may lead to any part (`None`). Each part is looked at once.
    fn kept(&self, roots: Vec<usize>, candidates: &HashSet<usize>, as_bytes: &HashMap<usize, Vec<&Part>>) -> Option<HashSet<usize>> {
        let mut kept: HashSet<usize> = HashSet::new();
        let mut open = roots;
        while !open.is_empty() {
            let more = self.reached(std::mem::take(&mut open), |at| candidates.contains(&at) && !kept.contains(&at));
            for rels in more.iter().filter_map(|at| as_bytes.get(at)).flatten() {
                open.extend(self.held_targets(rels)?);
            }
            kept.extend(more);
        }
        Some(kept)
    }
}

/// `doc` as a file is to hold it, or `None` when nothing of it was let go. Every list that does not change is shared with `doc`.
///
/// What goes, in this order: the relationship of a page or master that a shape named when the drawing was read and that nothing names now, and each one of a page or master that is gone; the parts
/// that no relationship left leads to, with their own relationships and their content types. A macro project is never among them, nor is anything it leads to.
pub fn let_go(doc: &Document) -> Option<Document> {
    let held = doc.vsdx.as_deref()?;
    let rows = rows_let_go(doc, held)?;
    let parts = parts_let_go(doc, held, &rows);
    Some(removed(doc, held, &rows, &parts))
}

/// `doc` without the relationships at the places `rows` and the parts with the folded names `parts`, with their content types.
fn removed(doc: &Document, held: &VsdxHeld, rows: &HashSet<usize>, parts: &HashSet<String>) -> Document {
    let mut out = doc.clone();
    let rels = held.rels.iter().enumerate().filter(|(at, _)| !rows.contains(at)).map(|(_, row)| row.clone()).collect();
    let goes = |row: &ContentTypeRow| matches!(row, ContentTypeRow::Override { part, .. } if parts.contains(&fold(&lenient_decode(part))));
    let content_types = held.content_types.iter().filter(|row| !goes(row)).cloned().collect();
    out.vsdx = held.left_with(rels, content_types);
    let left_without = pictures_lost(doc, held, rows, parts);
    if !parts.is_empty() || !left_without.is_empty() {
        let stays = |part: &Part| part.format != Format::Vsdx || !parts.contains(&fold(&part.name));
        let given = |part: &Arc<Part>| {
            let less = left_without.get(&fold(&part.name)).filter(|_| part.format == Format::Vsdx);
            Arc::clone(less.unwrap_or(part))
        };
        out.parts = SharedVec::from_vec(doc.parts.iter().filter(|part| stays(part)).map(given).collect());
    }
    out
}

/// The held parts that the relationships `rows` lead to, and those that these lead to, and so on, in the order `doc` holds them: what a copy of a shape needs of its object. Nothing of a macro
/// project is among them.
pub fn held_with(doc: &Document, rows: &[Rel]) -> Vec<Arc<Part>> {
    let (graph, macros) = (Graph::of(doc), macro_names(doc));
    let is_macro = |at: usize| graph.parts.get(at).is_some_and(|part| macros.contains(&fold(&part.name)));
    let found = graph.reached(rows.iter().filter_map(|row| graph.target(row)), |at| !is_macro(at));
    graph.parts.iter().enumerate().filter(|(at, _)| found.contains(at)).map(|(_, part)| Arc::clone(part)).collect()
}

/// The parts that a relationship of `rows` led to and that stay, for something else leads to them, each without its rows to a picture that the drawing has no more: the picture that stood for the
/// object was held by the shape alone, and went with it. By their folded names; those that lose no row are not among them.
fn pictures_lost(doc: &Document, held: &VsdxHeld, rows: &HashSet<usize>, parts: &HashSet<String>) -> HashMap<String, Arc<Part>> {
    let gone = rows.iter().filter_map(|at| held.rels.get(*at)).filter(|row| !row.external);
    let targets = gone.filter_map(|row| resolve(&row.source, &row.target)).map(|name| fold(&name));
    let stay: HashSet<String> = targets.filter(|name| !parts.contains(name)).collect();
    if stay.is_empty() {
        return HashMap::new();
    }
    let lists = doc.pages.iter().map(|page| &page.shapes).chain(doc.masters.iter().map(|master| &master.shapes));
    let pictures = lists.flat_map(|shapes| shapes.walk()).filter_map(|(shape, _)| shape.foreign.as_ref()?.picture.as_ref());
    let held_parts = || doc.parts.iter().filter(|part| part.format == Format::Vsdx);
    let there: HashSet<String> = pictures.map(|media| fold(&media.part)).chain(held_parts().map(|part| fold(&part.name))).collect();
    let leads = |row: &Rel| {
        let leads_to = || resolve(&row.source, &row.target).is_none_or(|name| there.contains(&fold(&name)));
        row.external || !row.kind.ends_with("/image") || leads_to()
    };
    let mut lost = HashMap::new();
    for part in held_parts().filter(|part| stay.contains(&fold(&part.name)) && !part.rels.iter().all(leads)) {
        let rels = part.rels.iter().filter(|row| leads(row)).cloned().collect();
        lost.insert(fold(&part.name), Arc::new(Part { rels: Arc::new(rels), ..Part::clone(part) }));
    }
    lost
}

/// The places of the relationships that were let go; `None` when there are none, or when the drawing is past the limits of the walk. No shape is looked at when no relationship may go.
fn rows_let_go(doc: &Document, held: &VsdxHeld) -> Option<HashSet<usize>> {
    let note = &doc.named_leads;
    if note.is_empty() {
        return None;
    }
    crate::work::let_go_steps(held.rels.len());
    // What the package itself leads to, the document part above all, is no page's.
    let of_the_package: HashSet<String> = held
        .rels
        .iter()
        .filter(|row| &*row.source == "/" && !row.external)
        .filter_map(|row| resolve("/", &row.target))
        .map(|name| fold(&name))
        .collect();
    let may_go = |row: &Rel| {
        is_lead(&row.kind)
            && (note.holds(&row.source, &row.id) || note.had_part(&row.source))
            && &*row.source != "/"
            && !of_the_package.contains(&fold(&row.source))
            // One that leads nowhere that can be told is not judged.
            && (row.external || resolve(&row.source, &row.target).is_some())
    };
    let leads: Vec<(usize, &Rel)> = held.rels.iter().enumerate().filter(|(_, row)| may_go(row)).collect();
    if leads.is_empty() {
        return None;
    }
    let ids = leads.iter().map(|(_, row)| row.id.to_string()).collect();
    let names = LeadNames::of(doc, &ids, Care::MayBe)?;
    // An `Id` names the first relationship that has it, as the reader takes it: another one of the `Id` is the file's own.
    let mut seen: HashSet<(String, String)> = HashSet::new();
    let mut gone = |row: &Rel| {
        let first = seen.insert((fold(&row.source), row.id.to_string()));
        was_let_go(names.has(&row.source, &row.id), first && note.holds(&row.source, &row.id), names.has_part(&row.source))
    };
    let rows: HashSet<usize> = leads.into_iter().filter(|(_, row)| gone(row)).map(|(at, _)| at).collect();
    (!rows.is_empty()).then_some(rows)
}

/// Whether a relationship of a page or master was let go by the person: nothing names it now (`named`), and a shape did when the drawing was read
/// (`noted`) or its page or master is gone (`page_there`).
fn was_let_go(named: bool, noted: bool, page_there: bool) -> bool {
    !named && (noted || !page_there)
}

/// The folded names of the parts that go with the relationships `rows`: those that only these led to, and what only those lead to. None goes when the relationships of a part that stays do not read, for
/// they may lead to any. The parts are walked twice, however they lead to one another.
fn parts_let_go(doc: &Document, held: &VsdxHeld, rows: &HashSet<usize>) -> HashSet<String> {
    let graph = Graph::of(doc);
    let (gone, stay): (Vec<_>, Vec<_>) = held.rels.iter().enumerate().partition(|(at, _)| rows.contains(at));
    let candidates = graph.reached(gone.iter().filter_map(|(_, row)| graph.target(row)), |_| true);
    if candidates.is_empty() {
        return HashSet::new();
    }
    let macros = macro_names(doc);
    let mut roots: Vec<usize> = stay.iter().filter_map(|(_, row)| graph.target(row)).collect();
    // The relationships of a part that could not be read are held as the bytes they are. Those of a candidate count when it stays.
    let mut of_candidates: HashMap<usize, Vec<&Part>> = HashMap::new();
    for (at, part) in graph.parts.iter().enumerate() {
        let name = fold(&part.name);
        if !candidates.contains(&at) {
            if is_rels_part(&name) {
                let source = rels_source(&name).and_then(|source| graph.by_name.get(&fold(&source)).copied());
                if let Some(source) = source.filter(|source| candidates.contains(source)) {
                    of_candidates.entry(source).or_default().push(part);
                    continue;
                }
                let Some(targets) = graph.held_targets(part) else { return HashSet::new() };
                roots.extend(targets);
            }
            roots.extend(part.rels.iter().filter_map(|row| graph.target(row)));
        } else if macros.contains(&name) {
            roots.push(at);
        }
    }
    let Some(kept) = graph.kept(roots, &candidates, &of_candidates) else { return HashSet::new() };
    let mut names: HashSet<String> = candidates.difference(&kept).filter_map(|at| graph.parts.get(*at)).map(|part| fold(&part.name)).collect();
    // The relationships of a part that goes, held as bytes, go with it.
    let theirs: Vec<String> = graph
        .by_name
        .keys()
        .filter(|name| is_rels_part(name) && rels_source(name).is_some_and(|source| names.contains(&fold(&source))))
        .cloned()
        .collect();
    names.extend(theirs);
    names
}

/// The folded names of the parts that are a macro project or a signature of one, by their role, name or type, or by a row that says so. A page can name such a part as its object: it is macro content
/// all the same, and only the person's choice about macros says whether a file holds it.
pub(crate) fn macro_names(doc: &Document) -> HashSet<String> {
    let typed = |part: &Part| is_macro_part(part) || is_macro_type(&part.media_type);
    let mut names: HashSet<String> = doc.parts.iter().filter(|part| typed(part)).map(|part| fold(&part.name)).collect();
    let rows = doc.vsdx.iter().flat_map(|held| held.rels.iter()).chain(doc.parts.iter().flat_map(|part| part.rels.iter()));
    for row in rows.filter(|row| !row.external && (row.kind.ends_with("/vbaProject") || row.kind.contains("/vbaProjectSignature"))) {
        names.extend(resolve(&row.source, &row.target).map(|name| fold(&name)));
    }
    names
}

/// The rows of `rels` with the folded part each is of, for the writer of a file from the model. **A row that only the copy of a page names is not its page's any more** ([`away_from`]): the shape
/// it was of was deleted from that page, and the part of the page is written without it, while the copy finds it to have one of its own.
pub(crate) fn by_source<'d>(doc: &Document, rels: &'d [Rel]) -> impl Iterator<Item = (&'d Rel, String)> + use<'d> {
    let noted = |row: &&Rel| is_lead(&row.kind) && doc.named_leads.holds(&row.source, &row.id);
    let ids: HashSet<String> = rels.iter().filter(noted).map(|row| row.id.to_string()).collect();
    let names = if ids.is_empty() { None } else { LeadNames::of(doc, &ids, Care::MayBe) };
    let away: HashSet<usize> = match names {
        Some(names) => rels.iter().enumerate().filter(|(_, row)| noted(row) && names.only_said(&row.source, &row.id)).map(|(at, _)| at).collect(),
        None => HashSet::new(),
    };
    rels.iter().enumerate().map(move |(at, row)| {
        let source = fold(&row.source);
        (row, if away.contains(&at) { away_from(&source) } else { source })
    })
}

/// The key of the rows that shapes elsewhere name of the part `source`, which is folded, and that its own page names no more.
pub(crate) fn away_from(source: &str) -> String {
    format!("{source}{AWAY}")
}

#[cfg(kani)]
#[path = "../../../kani-tests/crates/vsdx/src/let_go/kani_proofs.rs"]
mod kani_proofs;
