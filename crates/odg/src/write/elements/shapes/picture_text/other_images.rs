//! The pictures that a frame holds beside the one it shows: a program shows the first it can draw, and the others are the same picture in other
//! formats, or another one. **A save into a file writes them with a frame that the file lacks**, one that an undo brought back or a copy, each at its place before or after the picture shown, with its
//! entry in the package.

use std::borrow::Cow;

use diacraft_doc::package::ShapePlace;
use diacraft_doc::standin::Original;
use diacraft_doc::{Media, Owner, RawAttrs, RawElement, RawNode, Shape};

use crate::ext::words_image;
use crate::package::picturetype::INLINE_PART;
use crate::unshown::spellings;
use crate::write::WriteError;
use crate::write::bookkeeping::came_back::copy_without_ids;
use crate::write::changes::compare::NewShape;
use crate::write::elements::frame::Editor;
use crate::write::elements::picture::written_type;
use crate::write::elements::shapes::{KeptMarkup, local_of};
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::ScanPage;
use crate::write::model::element_total;

/// Whether the frame of the picture `shape` holds one beside the picture that it shows.
pub(in crate::write) fn holds_another(shape: &Shape) -> bool {
    shape.foreign.is_some() && images_of(shape).next().is_some()
}

/// The images that the frame `shape` keeps, in order, each with whether it stands after the picture shown.
fn images_of(shape: &Shape) -> impl Iterator<Item = (bool, &RawElement)> {
    shape.ext.get().into_iter().flat_map(|data| data.odf.kept.kept.iter()).filter_map(|placed| match &placed.node {
        RawNode::Element(el) if local_of(&el.name) == "image" => Some((placed.after > 0, el)),
        _ => None,
    })
}

/// Puts the images of the frame of `n` that it does not show into `out`, before and after its own. One that cannot be written, because the drawing holds no picture of it or its namespace is not
/// known, is left for the note, and so is the PNG that stands for an SVG or a WebP picture: the save writes one of its own there, and nothing that the frame said of it.
pub(in crate::write::elements::shapes) fn put(
    ed: &mut Editor<'_, '_>,
    n: &NewShape,
    (page, pfx): (&ScanPage, &Pfx),
    out: &mut KeptMarkup,
) -> Result<(), WriteError> {
    if !holds_another(&n.shape) || !shows_the_files_own(ed, n) {
        return Ok(());
    }
    let anew = match n.at.owner {
        Owner::Page(at) => copy_without_ids(ed.doc, at, &n.shape, ed.work)?,
        Owner::Master(_) => None,
    };
    let shown = n.shape.foreign.as_ref().and_then(|foreign| foreign.picture.as_ref());
    // The first image after an SVG or a WebP picture is the PNG that stands for it, when it is one: the save writes that beside every such picture.
    let mut stand_in = shown.is_some_and(|media| Original::of_media(media).is_some());
    for (is_after, el) in images_of(anew.as_ref().unwrap_or(&n.shape)) {
        ed.work.charge_steps(1)?;
        if is_after && std::mem::take(&mut stand_in) && ed.is_png_image(n, el, page, pfx)? {
            // (The save writes a PNG of its own there, which takes the words that this one held.)
            out.picture_words.stand_in |= words_image::held_same_words(el);
            continue;
        }
        if !is_after {
            ed.note_replacement(out, false, n, el, page, pfx)?;
        }
        let changed = words_image::takes_words(el, n.shape.text.as_deref());
        let Some(text) = written(ed, &words_image::for_file(el, changed), (page, pfx))? else { continue };
        out.push_image(is_after, &text, changed, words_image::words_first(el).filter(|_| changed));
        out.put_back = out.put_back.saturating_add(1);
    }
    Ok(())
}

/// The images of the table's frame `shape`, which has them of its file: the markup of those before its table, and of those after it. One that cannot be written is left out.
pub(in crate::write) fn beside_table(ed: &mut Editor<'_, '_>, shape: &Shape, at: (&ScanPage, &Pfx)) -> Result<(String, String), WriteError> {
    let (mut before, mut after) = (String::new(), String::new());
    for (is_after, el) in images_beside_table(shape) {
        ed.work.charge_steps(1)?;
        if let Some(text) = written(ed, el, at)? {
            if is_after { &mut after } else { &mut before }.push_str(&text);
        }
    }
    Ok((before, after))
}

/// The images that the table's frame `shape` keeps of its file, each with whether it stood after the table.
pub(in crate::write) fn images_beside_table(shape: &Shape) -> impl Iterator<Item = (bool, &RawElement)> {
    let mut table_passed = false;
    shape.ext.get().into_iter().flat_map(|data| data.odf.kept.kept.iter()).filter_map(move |placed| {
        let RawNode::Element(el) = &placed.node else { return None };
        let local = local_of(&el.name);
        table_passed |= local == "table";
        (local == "image").then_some((table_passed, el))
    })
}

/// The markup of the kept image `el`, whose picture has its entry in the package; `None` for one that cannot be written.
fn written(ed: &mut Editor<'_, '_>, el: &RawElement, (page, pfx): (&ScanPage, &Pfx)) -> Result<Option<String>, WriteError> {
    let el = &*words_image::for_file(el, false);
    let Some(total) = element_total(el, usize::try_from(ed.limits.max_write_bytes).unwrap_or(usize::MAX)) else { return Ok(None) };
    ed.work.charge_copy(total, ed.limits)?;
    // (The text first: an image that has none has no entry either.)
    let Some((text, _)) = ed.kept_element(el, page, pfx)? else { return Ok(None) };
    let Some(el) = with_its_entry(ed, el, page, pfx)? else { return Ok(None) };
    match &el {
        Cow::Owned(el) => Ok(ed.kept_element(el, page, pfx)?.map(|(anew, _)| anew)),
        Cow::Borrowed(_) => Ok(Some(text)),
    }
}

/// Whether the frame of `n` shows the picture that its file gave it. One that the session gave another picture keeps the images that stood beside the first, and they are no pictures of the same thing.
fn shows_the_files_own(ed: &Editor<'_, '_>, n: &NewShape) -> bool {
    let Some(media) = n.shape.foreign.as_ref().and_then(|foreign| foreign.picture.as_ref()) else { return true };
    let place = match n.at.owner {
        Owner::Page(sheet) => ShapePlace { on_master: false, sheet, shape: n.shape.id },
        Owner::Master(sheet) => ShapePlace { on_master: true, sheet, shape: n.shape.id },
    };
    let noted = ed.doc.named_leads.entries().and_then(|noted| noted.at(place)).unwrap_or_default();
    *media.part == *INLINE_PART || noted.contains(&media.part) || ed.pictures.as_deref().is_some_and(|book| book.is_of_the_file(media))
}

/// The kept image `el` with a link to the entry that the save writes for it; as it is, when it holds its picture itself or leads out of the package. `None` for one that led to an entry of the file that
/// the drawing does not hold.
fn with_its_entry<'e>(ed: &mut Editor<'_, '_>, el: &'e RawElement, page: &ScanPage, pfx: &Pfx) -> Result<Option<Cow<'e, RawElement>>, WriteError> {
    let as_it_is = Ok(Some(Cow::Borrowed(el)));
    if ed.flat {
        return as_it_is;
    }
    let Some((name, href)) = ed.image_href(el, page, pfx) else { return as_it_is };
    let Some(media) = held(ed, href)? else {
        if was_an_entry(ed, href)? {
            return Ok(None);
        }
        return Ok(Some(ed.link_out_of_the_package(el, page, pfx)?.map_or(Cow::Borrowed(el), Cow::Owned)));
    };
    let Some(book) = ed.pictures.as_deref_mut() else {
        return Err(WriteError::Mismatch("a picture of a frame without the book of the save's pictures"));
    };
    let entry = book.add_beside(&media, written_type(&media), ed.limits, ed.work)?;
    if spellings(href).contains(&entry) {
        return as_it_is;
    }
    let href = format!("{}{}", if href.starts_with("./") { "./" } else { "" }, entry.replace('%', "%25"));
    let attrs = RawAttrs::from_pairs(el.attrs.iter().map(|(key, value)| (key.to_owned(), if key == name { href.clone() } else { value.to_owned() })));
    Ok(Some(Cow::Owned(RawElement { attrs, ..el.clone() })))
}

/// The picture of the drawing that the link `href` leads to: an entry of its own, or one that a shape shows.
fn held(ed: &mut Editor<'_, '_>, href: &str) -> Result<Option<Media>, WriteError> {
    if let Some(part) = ed.part_named(href)?.and_then(|at| ed.doc.parts.get(at)) {
        return Ok(Some(Media { part: part.name.clone(), content_type: part.media_type.clone(), bytes: part.bytes.clone() }));
    }
    Ok(ed.picture_of_the_model(href)?.map(|media| Media::clone(&media)))
}

/// Whether the file that the drawing was read from had an entry that `href` names.
fn was_an_entry(ed: &mut Editor<'_, '_>, href: &str) -> Result<bool, WriteError> {
    let Some(data) = ed.doc.ext.get() else { return Ok(false) };
    ed.work.charge_steps(data.odf.manifest_rows.len())?;
    let names = spellings(href);
    Ok(data.odf.manifest_rows.iter().any(|(row, _)| names.iter().any(|name| **name == **row)))
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/elements/shapes/picture_text/other_images/tests.rs"]
mod tests;
