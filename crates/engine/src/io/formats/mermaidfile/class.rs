//! A Mermaid class diagram as a drawing of UML classes: each class an instance of its master with its members as the items of its list (`boxes`), the
//! classes laid out by their relations (`places`), each relation a connector of the class stencil (`lines`), and each multiplicity a text tied to its route (`counts`). Namespaces,
//! notes and styles are counted, and a lollipop is drawn as an interface.
//!
//! The shapes stand from back to front them: each class followed by its items, then each relation followed by its multiplicities.

mod boxes;
mod counts;
mod kinds;
mod lines;
mod places;
mod sizes;

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Connects, Document, Shape, ShapeList};
use diacraft_mermaid::notes::class;
use diacraft_mermaid::{ClassDiagram, Notes, Style};

use lines::Planned;

use super::words::{CLASS_FIT, CLASS_ROWS};
use crate::draw::{TextExtent, page_mut};
use crate::graphpage::arrange::{Drawn, MARGIN, fit, part, route, to_margins, within, work_out};
use crate::graphpage::instances::{Instances, Unmade};
use crate::graphpage::lettering::Ruler;
use crate::graphpage::{LABEL_SPACE, Meter, NoMemory, blank};
use crate::import::Imported;

/// What the shapes are made with.
struct Tools {
    given: Instances,
    ruler: Ruler,
    meter: Meter,
}

/// What of the page was not done, for the card.
#[derive(Default)]
struct Left {
    /// Why the classes were not laid out or the page not fitted, after the word that says which.
    why: Option<String>,
    /// The connectors that keep a straight first guess.
    unrouted: u64,
    /// The multiplicities that do not follow their lines.
    untied: u64,
}

/// The drawing of `diagram`, read from the file called `file_name`, within `room` bytes.
pub(super) fn drawing(diagram: ClassDiagram, file_name: &str, room: u64) -> Result<(Document, Imported), Unmade> {
    let doc = blank(diagram.classes.is_empty())?;
    draw_on(doc, diagram, file_name, room)
}

/// [`drawing`] on the new drawing `doc`, in the units of its page.
fn draw_on(mut doc: Document, mut diagram: ClassDiagram, file_name: &str, room: u64) -> Result<(Document, Imported), Unmade> {
    let mut notes = std::mem::take(&mut diagram.notes);
    count_undrawn(&diagram, &mut notes);
    let page = doc.pages.get(0).map(|page| page.id).ok_or(NoMemory)?;
    super::describe(&mut doc, page, diagram.title.as_deref(), diagram.description.as_deref())?;
    let left = draw(&mut doc, page, &diagram, room)?;
    drop(diagram);
    notes.count(class::LABEL_NOT_TIED, left.untied);
    let mut imported = Imported::of_notes(file_name, &notes, left.why.as_deref().map(|why| (class::LAYOUT_REFUSED, why)));
    imported.left_unrouted = left.unrouted;
    Ok((doc, imported))
}

/// Counts what the drawing does not show yet: namespaces, notes and styles, and the lollipops drawn as interfaces.
fn count_undrawn(diagram: &ClassDiagram, notes: &mut Notes) {
    for namespace in &diagram.namespaces {
        notes.add(class::NAMESPACES_UNFRAMED, &namespace.label);
    }
    for remark in &diagram.remarks {
        let about = remark.class.and_then(|at| diagram.classes.get(at)).map_or("", |drawn| drawn.name.as_str());
        notes.add(class::NOTE_IGNORED, about);
    }
    for drawn in &diagram.classes {
        if drawn.is_lollipop {
            notes.add(class::LOLLIPOP_APPROXIMATED, &drawn.name);
        }
        for style in drawn.styles.iter().filter_map(|at| diagram.styles.get(*at)) {
            for property in asked(style) {
                notes.add(class::STYLE_UNSUPPORTED, property);
            }
        }
    }
}

/// The properties that `style` asks for.
fn asked(style: &Style) -> impl Iterator<Item = &'static str> {
    let properties = [
        ("fill", style.fill.is_some()),
        ("stroke", style.stroke.is_some()),
        ("stroke-width", style.stroke_width.is_some()),
        ("stroke-dasharray", style.is_dashed.is_some()),
        ("color", style.colour.is_some()),
        ("font-weight", style.is_bold.is_some()),
        ("font-style", style.is_italic.is_some()),
        ("font-size", style.letters.is_some()),
    ];
    properties.into_iter().filter_map(|(name, is_asked)| is_asked.then_some(name))
}

/// Makes the classes and the relations of `diagram` on the page `page` of `doc`, lays them out and routes them.
fn draw(doc: &mut Document, page: u32, diagram: &ClassDiagram, room: u64) -> Result<Left, Unmade> {
    let mut tools = Tools { given: Instances::of(doc, page)?, ruler: Ruler::new(), meter: Meter { left: room } };
    let boxes = boxes::make(doc, page, diagram, &mut tools.given, &mut tools.ruler, &mut tools.meter)?;
    let (planned, drawn) = lines::plan(diagram, &boxes, &mut tools.given, &mut tools.ruler, &mut tools.meter)?;
    let sizes: Vec<(f64, f64)> = boxes.classes.iter().map(|made| made.size).collect();
    let places = places::of(diagram, &sizes, &drawn);
    boxes.stand(doc, page, &places.corners)?;
    let at = boxes.places(&places.corners);
    let (connectors, glue) = lines::make(doc, diagram, &boxes, &at, &planned, &mut tools.given, &mut tools.meter)?;
    let held = page_mut(doc, page).ok_or(NoMemory)?;
    let first = held.shapes.len();
    connectors.into_iter().for_each(|shape| held.push_shape(Arc::new(shape)));
    held.connects = Connects::from_vec(glue);
    crate::draw::give_letter_languages(doc, |_, _| true);
    let mut left = arrange(doc, page, diagram, (&planned, first), drawn, &mut tools, room)?;
    let unfit = left.why.take().map(|why| format!("{CLASS_FIT}{why}"));
    left.why = places.refused.map(|why| format!("{CLASS_ROWS}{why}")).or(unfit);
    Ok(left)
}

/// Works every value of the page out, routes its connectors, puts the multiplicities beside their routes, and fits the page. → what was not done, `why` being the fit's words.
fn arrange(
    doc: &mut Document,
    page: u32,
    diagram: &ClassDiagram,
    (planned, first): (&[Planned], usize),
    mut drawn: Drawn,
    tools: &mut Tools,
    room: u64,
) -> Result<Left, NoMemory> {
    if doc.page(page).is_none_or(|page| page.shapes.is_empty()) {
        return Ok(Left::default());
    }
    within(doc, room, |doc| {
        work_out(doc, page)?;
        let unrouted = route(doc, page, &drawn.unrouted);
        part(doc, page, &drawn.bundles);
        let counts = counts::make(doc, page, diagram, (planned, first), &mut tools.given, &mut tools.ruler, &mut tools.meter).ok()?;
        let count_ids: HashSet<u32> = counts.made.iter().map(|(_, shape)| shape.id).collect();
        drawn.texts = interleave(doc, page, (planned, first), counts.made)?;
        if !count_ids.is_empty() {
            crate::draw::give_letter_languages(doc, |of_page, id| of_page == page && count_ids.contains(&id));
        }
        to_margins(doc, page, &drawn, MARGIN);
        Some(Left { why: fit(doc, page, &drawn, MARGIN).err(), unrouted, untied: counts.untied })
    })
}

/// Puts each multiplicity of `counts` right after its connector. → the labels of the connectors, by where they stand on the page now.
fn interleave(doc: &mut Document, page: u32, (planned, first): (&[Planned], usize), counts: Vec<(usize, Shape)>) -> Option<Vec<TextExtent>> {
    let held = page_mut(doc, page)?;
    let mut all: Vec<Arc<Shape>> = held.shapes.iter().cloned().collect();
    let connectors = all.split_off(first.min(all.len()));
    let mut counts = counts.into_iter().peekable();
    let mut texts = Vec::new();
    for (nth, (connector, link)) in connectors.into_iter().zip(planned).enumerate() {
        if link.label.0 > 0.0 {
            let size = (link.label.0 + 2.0 * LABEL_SPACE.0, link.label.1 + 2.0 * LABEL_SPACE.1);
            texts.push(TextExtent { place: all.len(), size });
        }
        all.push(connector);
        while let Some((_, shape)) = counts.next_if(|(of, _)| *of == nth) {
            all.push(Arc::new(shape));
        }
    }
    held.shapes = ShapeList::from_vec(all);
    Some(texts)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/mermaidfile/class/tests.rs"]
mod tests;
