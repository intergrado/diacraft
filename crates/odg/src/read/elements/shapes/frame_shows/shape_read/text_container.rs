//! The text box, picture or object container of a shape element, and its text.

use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::ShapeType;

use super::super::super::super::{table, text};
use super::super::super::Kindof;
use super::super::image_words::{are_the_shapes, keep_in_image, says_none, shown_words, with_the_same_words, words_image};
use super::super::shape_state::ShapeRead;
use super::super::{FrameShows, beside_text, empty_text, mark_object, mark_text_object, picture, put, replacement, replacement_image, shows_text};
use super::pictured;
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::values::cells;
use crate::read::values::names::Ns;

/// The picture that a frame shows, and the element of its image that holds the shape's words, when its words are the shape's: with the mark of the namespaces that element is read within.
fn picture_container<'t>(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, 't>, image: &'t El) -> Result<(Option<&'t El>, usize), OdgError> {
    // What DiaCraft's data on the frame says of the words: they are the shape's own, or it has none.
    let data = state.graphic.and_then(|g| state.cx.set.get(g)).filter(|s| !s.common).map(|s| &s.dia.tier2);
    let (ours, none) = (data.is_some_and(|pairs| are_the_shapes(pairs)), data.is_some_and(|pairs| says_none(pairs)));
    let first = state.work.first_image.unwrap_or(image);
    let words_in = if none { None } else { words_image(&mut *state.names, state.el, first) };
    let mut mark = state.names.enter(image);
    if state.work.first_image.is_some() {
        state.work.shown_words = shown_words(&mut *state.names, image, words_in);
    }
    state.shape.kind = ShapeType::Foreign;
    let mut foreign = picture(r, &mut *state.names, &mut *state.cx, image)?;
    // The words in the image are the shape's own where the frame's data says so, a copy's too, and another program's markup elsewhere.
    // Another program's words on a picture that shows something (a picture held, or an address it names) are shown as the shape's own.
    let linked = state.names.attrs(image).peek(Ns::Xlink, "href").is_some_and(|address| !address.is_empty());
    state.work.picture_words = !ours && (foreign.picture.is_some() || linked) && words_in.is_some();
    let own_words = ours || state.work.picture_words;
    if let Some(words) = words_in.filter(|_| own_words) {
        state.work.same_words = with_the_same_words(&mut *state.names, state.el, image, words);
    }
    // (The paragraphs of the image shown by a shape that has no words any more are what is left of its own.)
    keep_in_image(r, &mut *state.names, image, &mut foreign, own_words || none)?;
    replacement(r, &mut *state.names, &mut *state.cx, state.el, image, &foreign)?;
    pictured::put_picture(r, state, foreign)?;
    let container = if own_words {
        match words_in {
            Some(words) if !std::ptr::eq(words, image) => {
                state.names.leave(mark);
                mark = state.names.enter(words);
                Some(words)
            }
            _ => Some(image),
        }
    } else {
        None
    };
    Ok((container, mark))
}

/// The text box, picture or object container and the text.
pub(super) fn text_container(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>) -> Result<(), OdgError> {
    // Text, pictures, and the children kept: a frame's text box or picture is read within its own namespace declarations.
    let mut shown_image = None;
    // What each paragraph of the shape's text named; the text's `.odg` data is made at the end, from the rows as they are then.
    let mut text_paragraphs: Vec<text::ParaOdf> = Vec::new();
    let mut bare_text = false;
    let (container, inner) = match state.shows {
        Some(FrameShows::Text(text_box)) => {
            let mark = state.names.enter(text_box);
            (Some(text_box), mark)
        }
        Some(FrameShows::Image(image)) => picture_container(r, state, image)?,
        // An object frame shows its replacement image, the first `draw:image` it holds, when it has one.
        Some(FrameShows::Object) => {
            state.shape.kind = ShapeType::Foreign;
            let mut mark = 0;
            // A table drawn from its cells is decided before its picture, which stays in the markup.
            let at = (state.sc.index.source, state.id, [state.work.w, state.work.h]);
            if !table::of_frame(r, &mut *state.names, &mut *state.cx, state.el, at)?
                && let Some(image) = replacement_image(&mut *state.names, state.el)
            {
                mark = state.names.enter(image);
                let mut foreign = picture(r, &mut *state.names, &mut *state.cx, image)?;
                keep_in_image(r, &mut *state.names, image, &mut foreign, false)?;
                state.shape.foreign = Some(Arc::new(foreign));
                shown_image = Some(image);
            }
            (None, mark)
        }
        None => (if state.kind == Kindof::Group || state.object.is_some() { None } else { Some(state.el) }, 0),
    };
    if state.object.is_some() && state.shape.kind != ShapeType::Foreign {
        state.shape.kind = ShapeType::Foreign;
    }
    mark_object(r, &mut state.sheet, &state.shape, state.object, state.frame_label)?;
    if let Some(container) = container {
        // A paragraph's own tab stops are kept and counted, but where the shape's data holds the stops of its rows they are the drawing's, and none is left out of it.
        let counted = r.report.kept.get("paragraph_tabs").copied();
        let t = text::read(r, &mut *state.names, &mut *state.cx, container, &state.style.text_layers, state.style.text_size)?;
        if holds_tabs(state) {
            match counted {
                Some(n) => r.report.kept.insert("paragraph_tabs", n),
                None => r.report.kept.remove("paragraph_tabs"),
            };
        }
        let in_image = matches!(state.shows, Some(FrameShows::Image(_)));
        state.work.empty_text = t.text.is_none();
        // An empty paragraph in an image is LibreOffice's, which writes one in each.
        bare_text = !in_image && state.work.empty_text && beside_text::holds_bare_paragraph(&mut *state.names, container);
        if in_image {
            state.work.beside_text = beside_text::keep_lists(r, &mut *state.names, &t)?;
        } else if shows_text(state.shows.as_ref()) {
            state.work.beside_text = beside_text::keep_box(r, &mut *state.names, container, &t, &mut state.odf_kept.kept)?;
        } else {
            (state.work.beside_text, state.work.among_text) = beside_text::keep_among(r, &mut *state.names, &t)?;
        }
        empty_text::put_rows(r, state, &t, in_image)?;
        // Where every word has one highlight, it stands behind the shape's whole text.
        if let Some(colour) = &t.highlight {
            put(r, &mut state.sheet, "TextBkgnd", cells::text(colour))?;
        }
        state.shape.text = t.text.map(Arc::new);
        text_paragraphs = t.odf;
        mark_text_object(r, &mut state.sheet, t.holds_object)?;
    }
    state.names.leave(inner);
    state.work.shown_image = shown_image;
    state.work.text_paragraphs = text_paragraphs;
    state.work.bare_text = bare_text;
    Ok(())
}

/// Whether the data of the shape, on the graphic style that it names, holds tab stops or the distance between the default ones.
fn holds_tabs(state: &ShapeRead<'_, '_, '_, '_>) -> bool {
    let style = state.graphic.filter(|_| !state.copy).and_then(|at| state.cx.set.get(at)).filter(|style| !style.common);
    style.is_some_and(|style| style.dia.tier2.iter().any(|(_, value)| value.contains("Tabs") || value.contains("DefaultTabStop")))
}
