//! What the picture of a page shows: which part of the page, which of its shapes, and where a click on a shape goes.

use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Owner, Page, Shape, ShapeRef, ShapeType, SheetRef, TextPart};
use diacraft_pdf::prose::{ShapeLink, ShapeLinks};
use diacraft_render::page_paper_size;
use diacraft_render::print::Sheet;
use diacraft_svg::{HtmlLinks, PageLink};
use kurbo::Rect;

use super::content::Telling;
use super::hidden::Hidden;
use super::page_read::PageRead;
use super::pictures::PictureOf;
use super::words::Label;
use crate::draw::{Problem, Reader, drawn_extent, scan_every, shown_parts_with, text_block_in_frame};
use crate::solutions::process::graph::ElementKind;

/// The room round what is drawn, in inches.
const MARGIN: f64 = 0.1;

/// The most background pages behind one page that are looked at.
const MAX_BACKGROUNDS: usize = 16;

/// The most `Connect` rows of a page looked at for the lines that join an annotation, as many as the reader of a process looks at.
const MAX_CONNECTS: usize = 200_000;

/// The size of the picture of a page that says no size of its own, in inches.
const NO_SIZE: (f64, f64) = (8.5, 11.0);

/// The shapes at the top of a page that its picture shows.
struct Tops {
    ids: BTreeSet<u32>,
    /// Whether the picture names them one by one. It then has no background page, for a picture cannot name a part of one.
    is_list: bool,
}

/// The picture of `page`.
pub(super) fn picture_of(telling: &Telling<'_, '_>, page: &PageRead<'_>) -> Result<PictureOf, Problem> {
    let id = page.page.id;
    let tops = tops_of(telling, page);
    let area = area_of(telling.reader, page.page, &tops)?;
    let shapes = tops.is_list.then(|| tops.ids.iter().copied().collect::<Arc<[u32]>>());
    let (links, shape_links) = links_of(page);
    Ok(PictureOf {
        sheet: Sheet::picture(id, area, shapes),
        links: Arc::new(links),
        shape_links,
        title: page.page.name.to_string(),
        description: telling.words.filled(Label::PictureOf, &page.page.name),
    })
}

/// Where a click on a shape of the picture of `page` goes, for the web page and for the PDF. A pool holds what stands in it, so the PDF links it from its name alone.
fn links_of(page: &PageRead<'_>) -> (HtmlLinks, ShapeLinks) {
    let id = page.page.id;
    let pools: HashSet<u32> = page.graph.pools.iter().map(|pool| pool.shape).collect();
    let (mut web, mut pdf) = (HtmlLinks::new(), ShapeLinks::new());
    for (shape, section) in &page.sections {
        let (href, title) = (format!("#{}", section.anchor.as_str()), section.heading.clone());
        pdf.set_link(id, *shape, ShapeLink { href: href.clone(), title: title.clone(), words_alone: pools.contains(shape) });
        web.set_link(id, *shape, PageLink { href, title, new_window: false });
    }
    (web, pdf)
}

/// The shapes the picture of `page` shows. One on no layer that is shown is left out, although a print goes by the layer's `Print` alone; without annotations they and the lines
/// that join them are left out too. An annotation inside a group stays, for the picture takes a group whole.
fn tops_of(telling: &Telling<'_, '_>, page: &PageRead<'_>) -> Tops {
    let every = || page.page.shapes.iter().enumerate().filter(|(_, shape)| !shape.del && shape.kind != ShapeType::Guide);
    let mut left_out: HashSet<u32> = every().map(|(_, shape)| shape.id).filter(|id| page.hidden.is_printed_unseen(*id)).collect();
    if !telling.choices.annotations {
        let elements = page.graph.elements.iter();
        let notes: HashSet<u32> = elements.filter(|of| of.kind == ElementKind::Annotation && !of.is_member).map(|of| of.shape).collect();
        left_out.extend(lines_to(telling.reader, page.page, &notes));
        left_out.extend(notes);
    }
    let is_seen = |(place, shape): &(usize, &Arc<Shape>)| {
        let at = u32::try_from(*place).map(|place| ShapeRef { owner: Owner::Page(page.page.id), path: vec![place] });
        at.is_ok_and(|at| !page.hidden.holds(telling.reader, shape.id, &at))
    };
    let ids = every().filter(|(_, shape)| !left_out.contains(&shape.id)).filter(is_seen).map(|(_, shape)| shape.id).collect();
    Tops { ids, is_list: !telling.choices.annotations || !left_out.is_empty() }
}

/// The lines at the top of the page that are glued to one of `notes`, or to a member of one.
fn lines_to(reader: &Reader<'_>, page: &Page, notes: &HashSet<u32>) -> HashSet<u32> {
    let mut parts: HashSet<u32> = notes.clone();
    let mut left: Vec<&Arc<Shape>> = page.shapes.iter().filter(|shape| notes.contains(&shape.id)).collect();
    while let Some(shape) = left.pop() {
        for member in shape.children.iter() {
            parts.insert(member.id);
            left.push(member);
        }
    }
    let joined: HashSet<u32> =
        page.connects.iter().take(MAX_CONNECTS).filter(|row| parts.contains(&row.to_sheet)).map(|row| row.from_sheet).collect();
    let is_line = |place: usize| {
        let at = u32::try_from(place).map(|place| ShapeRef { owner: Owner::Page(page.id), path: vec![place] });
        at.is_ok_and(|at| reader.is_one_d(&SheetRef::Shape(at)))
    };
    page.shapes.iter().enumerate().filter(|(place, shape)| joined.contains(&shape.id) && is_line(*place)).map(|(_, shape)| shape.id).collect()
}

/// The part of `page` the picture shows, in inches of the page's paper: what is drawn with [`MARGIN`] round it, never farther than that outside the page; the page in full when nothing
/// is drawn on it.
fn area_of(reader: &Reader<'_>, page: &Page, tops: &Tops) -> Result<Rect, Problem> {
    let (width, height) = page_paper_size(reader.doc(), page.id).unwrap_or(NO_SIZE);
    let paper = Rect::new(0.0, 0.0, width, height);
    let mut drawn = extent(reader, page.id, &tops.ids)?;
    if !tops.is_list {
        for behind in backgrounds(reader.doc(), page) {
            let hides = Hidden::on(reader, behind.id);
            let shapes = behind.shapes.iter().enumerate().filter(|(place, shape)| {
                if shape.del || shape.kind == ShapeType::Guide {
                    return false;
                }
                let at = u32::try_from(*place).map(|place| ShapeRef { owner: Owner::Page(behind.id), path: vec![place] });
                at.is_ok_and(|at| !hides.holds(reader, shape.id, &at))
            });
            let more = extent(reader, behind.id, &shapes.map(|(_, shape)| shape.id).collect())?;
            drawn = drawn.into_iter().chain(more).reduce(|all, more| all.union(more));
        }
    }
    let area = drawn.map(|drawn| drawn.inflate(MARGIN, MARGIN).intersect(paper.inflate(MARGIN, MARGIN)));
    Ok(area.filter(|area| area.is_finite() && area.width() > 0.0 && area.height() > 0.0).unwrap_or(paper))
}

/// The background pages behind `page`, the nearest first, each once.
fn backgrounds<'d>(doc: &'d Document, page: &Page) -> Vec<&'d Page> {
    let mut behind: Vec<&Page> = Vec::new();
    let mut next = page.back_page;
    while let Some(back) = next.and_then(|id| doc.page(id)).filter(|back| back.id != page.id && behind.iter().all(|known| known.id != back.id)) {
        behind.push(back);
        next = back.back_page.filter(|_| behind.len() < MAX_BACKGROUNDS);
    }
    behind
}

/// The box round what the shapes `tops` of the page draw and round their texts, in inches of the page's paper: the text of an event stands below its figure.
fn extent(reader: &Reader<'_>, page: u32, tops: &BTreeSet<u32>) -> Result<Option<Rect>, Problem> {
    let k = reader.units_per_inch(page);
    let ids: Vec<u32> = tops.iter().copied().collect();
    let figures = drawn_extent(reader.doc(), page, &ids, k).map(|drawn| Rect::new(drawn.left, drawn.bottom, drawn.right, drawn.top));
    let Some(on) = reader.doc().page(page) else { return Ok(figures) };
    let is_in = |at: &ShapeRef| {
        let top = at.path.first().and_then(|place| on.shapes.get(usize::try_from(*place).ok()?));
        top.is_some_and(|top| tops.contains(&top.id))
    };
    let texts = scan_every(reader.doc(), page)?.into_values().filter(is_in).filter_map(|at| text_box(reader, &at, k));
    Ok(figures.into_iter().chain(texts).reduce(|all, more| all.union(more)))
}

/// The box round the text block of the shape at `at`, at `k` drawing units to an inch; `None` for a shape that shows no text.
fn text_box(reader: &Reader<'_>, at: &ShapeRef, k: f64) -> Option<Rect> {
    let is_text = |part: &TextPart| match part {
        TextPart::Chars(text) | TextPart::Fld { text, .. } => !text.trim().is_empty(),
        _ => false,
    };
    let sheet = SheetRef::Shape(at.clone());
    if !shown_parts_with(reader.worked(), at).iter().any(is_text) || reader.number(&sheet, "HideText") != 0.0 {
        return None;
    }
    let corners = text_block_in_frame(reader.resolver(), reader.worked(), &sheet, &reader.pose(&sheet), reader.group_flips(at));
    let points = corners.map(|corner| reader.to_page(at, corner)).map(|(x, y)| Rect::new(x / k, y / k, x / k, y / k));
    points.into_iter().reduce(|all, more| all.union(more)).filter(Rect::is_finite)
}
