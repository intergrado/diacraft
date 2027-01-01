//! The save of a drawing that came from an `.odg`: the copy the writer is given, the thumbnail, the writer, and the words.
//!
//! The file that is written, the check of the path, the comparison of the file with what it was and the swap of a temporary file are
//! `cmd/file.rs`'s, as for a VSDX file; this makes the bytes. It writes no file and changes no session.

mod pattern_tiles;
mod refused;
mod steps;
mod without_look;

use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_doc::Document;
use diacraft_odg::table::fold::TableObjects;
use diacraft_odg::{OriginalPackage, Variant, WriteOptions, write_with};
use diacraft_render::export::{encode_png, unpremultiply};
use diacraft_render::{Clock, Limits, Parallel, Renderer, View, default_threads, page_paper_size};

use super::OdgState;
use super::fit_pages::fit_pages;
use super::flatten::{Flat, Flattened, Look, flatten, flatten_model, give_copies};
use super::hold::held_beside;
use super::note;
use super::route_ends::route_ends;
use super::tables;
use crate::across::{self, Carried, Options};
use crate::error::{NotMade, failed};
use crate::file::OpenFile;
use crate::history::History;
use crate::said;
use crate::session::saving::SaveInputs;
pub(crate) use pattern_tiles::pattern_tiles;
pub(crate) use refused::MEMORY_WAY_OUT;
use refused::{is_of_a_size, model_refusal, model_refusal_of, refusal, size_words, splice_refusal};
use steps::{
    ModelBase, SaveBase, effects_before, model_base, model_checked, model_notes, model_thumbnail, save_base, save_checked, save_thumbnail,
    what_the_model_save_said,
};

/// The most pixels the thumbnail has on its long side (`WriteOptions::thumbnail`: a PNG of at most 256 pixels on its long side).
const THUMBNAIL_PIXELS: f64 = 256.0;

/// What part of the memory a save from the model alone may hold the flattened copies of the engine's shapes may take: a third (see [`save_model`]).
const COPY_SHARE: u64 = 3;

/// The classes a route the save kept or wrote no path for leaves alone: the connector's geometry, its connection points and the formulas that follow from them.
const ROUTE: u32 = crate::check::Class::Geometry.bit() | crate::check::Class::Connections.bit() | crate::check::Class::Formulas.bit();

/// What the engine holds beside the drawing a save is given: the undo history, whose earlier versions of the drawing the writer's gate cannot see, the drawing as the file was last read or saved
/// (the check after the save asks it which shapes the save rewrote), and the time of the save, which an edited save and every Save As (`save_as`) write as the drawing's modified time
/// (`None` writes none).
#[derive(Clone, Copy, Default)]
pub(crate) struct Beside<'a> {
    pub history: Option<&'a History>,
    pub baseline: Option<&'a Document>,
    pub modified: Option<&'a Arc<str>>,
    pub save_as: bool,
}

/// What a save made.
pub(crate) struct Saved {
    /// The package.
    pub bytes: Vec<u8>,
    /// Where each shape of the model is in `bytes`: what the next save maps the model by.
    pub state: OdgState,
    /// What the save said, in words: what a new shape had that is not written, what the writer noted.
    pub warnings: Vec<String>,
    /// The notes of the save, each `{class, words, ..}` (`note.rs`): what a LibreOffice save would drop of what the drawing holds. Empty when
    /// there is none. They are not warnings.
    pub notes: Vec<serde_json::Value>,
    /// Whether the model had changed since the file was read or saved. An unchanged one is the original, copied.
    pub edited: bool,
    /// What the file carries of the other format's data, and the digital signatures that do not match it: a structured field, never a warning. Empty for a save into
    /// a file the drawing stands on, whose notes are unchanged.
    pub carried: Carried,
    /// How many parts of the macro project the caller chose to leave out (`drop_macros`): none for a save into a file.
    pub macros_dropped: usize,
    /// What the check after the save found: the file read back and compared with the drawing, for a save from the model and for a save into the file the drawing
    /// stands on. `None` for no save that is made here.
    pub checked: Option<crate::check::Outcome>,
}

/// The memory a save may hold: the writer's.
fn save_memory(options: &WriteOptions) -> u64 {
    if let Some(less) = crate::tally::io::memory_override() {
        return less;
    }
    options.limits.max_write_memory
}

/// The bytes of `doc` as an `.odg`, spliced into `source`'s. `dirty` says whether the drawing has changes that are not saved: only then is a
/// thumbnail rendered, since an unedited save keeps the package's own. `history` is the session's, whose earlier versions of the drawing the writer's gate
/// cannot see: what the engine holds beside `doc` (those versions, the pages held with the file's index and the shapes the last save flattened) is measured and taken
/// from the memory the save may hold (`hold.rs`). A change the writer cannot write is `Err` with its words, and nothing is made.
///
/// `beside` is what the engine holds beside the drawing. `ask` is the kind of document the save is to write when it is not the kind the package says
/// it is (an `.otg` saved as a drawing is `Some(Variant::Drawing)`, and a drawing saved as a template is `Some(Variant::Template)`): the writer
/// changes the media type in the two places it is stated, and nothing else of the package. `None` keeps the kind the package has.
pub(crate) fn save(
    cmd: &str,
    doc: &Arc<Document>,
    source: &OpenFile,
    dirty: bool,
    beside: Beside<'_>,
    ask: Option<Variant>,
    choice: Options,
) -> Result<Saved, NotMade> {
    // The comments as a file is written with them, and so the rows of a VSDX package that this file carries: none names a comments part that is gone. And what a person deleted does not ride.
    let doc = &across::let_go::without_shared(&crate::draw::comments::as_written_shared(doc));
    without_look::where_refused(doc, |look| save_with(cmd, doc, source, dirty, beside, (ask, choice), look))
}

/// [`save`] with the look of the theme or without it.
fn save_with(
    cmd: &str,
    doc: &Arc<Document>,
    source: &OpenFile,
    dirty: bool,
    beside: Beside<'_>,
    (ask, choice): (Option<Variant>, Options),
    look: Look,
) -> Result<Saved, NotMade> {
    let Beside { history, baseline, modified, save_as } = beside;
    // A drawing that came from a flat file is saved as one: the writer keeps the form of the original (`WriteOptions::form: None`), a flat
    // file has no thumbnail to write, and a refusal says the way out of a flat file.
    let flat_file = source.is_flat();
    let state = source
        .odg()
        .ok_or_else(|| failed(cmd, "this drawing was not opened from an .odg, and an .odg is written from the file it was opened from"))?;
    // What the engine holds beside the drawing is memory the save may not use: the writer's gate counts the model and the file, and not that.
    let max = save_memory(&WriteOptions::default());
    let changed = has_a_change(history);
    // Each table is written as the object shape of its frame, which the writer knows: of the drawing and of what it was.
    let (written_as, planned) = tables::for_save(doc, baseline, state);
    let words = Arc::new(planned.words);
    let shaped: &Document = written_as.doc.as_ref().unwrap_or(doc);
    let baseline = written_as.baseline.as_ref().or(baseline);
    let sources = state.flattened().sources();
    // Before the copy is made: what the engine holds beside the model, which bounds what the copy may take (it does not know yet which of the shapes the last save
    // flattened the copy will give again, so it counts them all: a bound, and not the figure the writer's gate is lowered by).
    let before = memory_gate(cmd, doc, history, state.held_pages(), &sources, max)?;
    // What a save of this file costs on its own, which the copies must leave room for.
    let room = max.saturating_sub(before).saturating_sub(state.index().read_cost().save_bytes());
    let left_out = super::LeftOut { asked: state.left_out().asked.union(choice), ..state.left_out() };
    let fit = fit_pages(shaped);
    let paged: &Document = fit.as_ref().map_or(shaped, |fit| &fit.doc);
    let SaveBase { numbers, bare, without, carried } = save_base(cmd, paged, left_out, flat_file, (state, baseline))?;
    let base: &Document = carried.as_ref().or(without.as_ref()).or(bare.as_ref()).or(numbers.as_ref()).unwrap_or(paged);
    let copied = written_as.doc.is_some() || fit.is_some() || numbers.is_some() || bare.is_some() || without.is_some() || carried.is_some();
    // The flattening goes through the index by the place of each page of the model: after pages were added, taken away or put in another order, the entry of a page is
    // found by the page's `ID`, and a page the file lacks has an entry that holds no shape (every shape of it is new).
    let page_ids: Vec<u32> = base.pages.iter().map(|p| p.id).collect();
    let aligned = state.index().aligned_to(&page_ids);
    let mut flat = flatten(base, aligned.as_ref().unwrap_or(state.index()), (state.flattened(), baseline), room, flat_file, look)
        .map_err(|why| splice_refusal(cmd, &why, flat_file, is_of_a_size(&why), changed))?;
    // After it: what the engine holds beside the drawing the writer is given, which the writer's gate does not see: the shapes of the model that the copy replaced,
    // the versions undo keeps, the pages held with the index and the shapes the last save flattened, **each shape counted once** wherever it is held (the writer counts the copy).
    let to_write = flat.doc.as_ref().unwrap_or(base);
    // The PNG that stands for each SVG and WebP picture, which the writer writes beside it.
    let drawn = crate::picture_standin::for_writer(to_write);
    let to_write = drawn.as_ref().map_or(to_write, |(drawn, _)| drawn);
    // (When no shape needed flattening and nothing was left out, the drawing given is the model, and what was counted before is what is held.)
    let mut walked = 0;
    let held =
        if flat.doc.is_none() && !copied { before } else { held_beside(to_write, doc, history, state.held_pages(), &sources, max, &mut walked) };
    // And what the shapes show of the effect cells, which the writer is given beside the drawing.
    let held = held.saturating_add(flat.shown_effects_held);
    if held >= max {
        return Err(NotMade::TooLarge(failed(cmd, size_words(changed))));
    }
    // The tiles are drawn once the save has room to hold what it must: a save refused for memory draws none.
    let tiles = pattern_tiles(doc, baseline);
    let mut warnings = fit.as_ref().map(|fit| fit.words.clone()).unwrap_or_default();
    warnings.append(&mut flat.notes);
    warnings.extend(written_as.note.clone());
    warnings.extend(drawn.iter().flat_map(|(_, failed)| crate::picture_standin::odg_words(failed)));
    let first_save = !source.is_named();
    // The thumbnail shows the tables as the window does, not as the objects the file keeps them in.
    let unfolded = written_as.doc.as_ref().and_then(|_| fit_pages(doc));
    let pictured: &Document = match &written_as.doc {
        Some(_) => unfolded.as_ref().map_or(&**doc, |fit| &fit.doc),
        None => paged,
    };
    let thumbnail = save_thumbnail(pictured, dirty, first_save, flat_file, &mut warnings);
    let (shown_before, bytes) =
        effects_before(baseline, held, max).map_err(|why| splice_refusal(cmd, &why, flat_file, is_of_a_size(&why), changed))?;
    let held = held.saturating_add(bytes);
    let original = OriginalPackage { bytes: source.bytes(), index: state.index() };
    let mut options = writer_options(tiles, thumbnail, ask, left_out.asked.drop_macros, &flat, shown_before, max.saturating_sub(held));
    options.route_ends = route_ends(to_write, aligned.as_ref().or(Some(state.index())), &flat);
    options.tables = words;
    if !flat_file {
        give_copies(&mut options, base, (aligned.as_ref().unwrap_or(state.index()), state.flattened()), max.saturating_sub(held) / COPY_SHARE, look);
    }
    (options.first_save, options.save_as, options.modified) = (first_save, save_as, modified.cloned());
    let mut written = write_with(to_write, Some(&original), &options).map_err(|e| refusal(cmd, &e, flat_file, changed))?;
    crate::test_support::odg_saves::written(flat.steps, &written);
    // The drawing as it was last read or saved is looked at with the pages its file holds, as this one is.
    let fit_baseline = baseline.and_then(fit_pages);
    let baseline = fit_baseline.as_ref().map(|fit| &fit.doc).or(baseline);
    let (checked, rewritten) = save_checked(base, baseline, state, left_out, to_write, &written, &options);
    let checked = Some(checked);
    let lacks_data = note::add_warnings(&mut warnings, &written.notes);
    written.index.hold_shapes(|page, shape| flat.looks.plain_of(page, shape));
    let pages: Vec<Arc<diacraft_doc::Page>> = to_write.pages.iter().cloned().collect();
    // What a LibreOffice save would drop of the drawing as the file holds it (the copy the writer was given), which a person is told once and a program is told always.
    let notes: Vec<serde_json::Value> = note::note(&note::find(to_write)).into_iter().collect();
    Ok(Saved {
        bytes: written.bytes,
        state: OdgState::saved(written.index, flat.made, pages, left_out, rewritten)
            .with_read_whole(state.read_whole())
            .with_lacks_data(lacks_data)
            .with_tables(Arc::new(tables::Opened { files: planned.files, ..(**state.tables()).clone() })),
        warnings,
        notes,
        edited: written.edited,
        carried: Carried::none(),
        macros_dropped: 0,
        checked,
    })
}

/// The bytes of `doc` as an `.odg` (`Variant::Drawing`) or `.otg` (`Variant::Template`) **written from the model alone**: the drawing's working file is a
/// `.diacraft` file or none (a new drawing), so there is no package to splice into, and `diacraft_odg::write_with(doc, None, ..)` makes one from the model, with what it holds of the file
/// the drawing came from in its place. **The kind is asked for always**: a drawing made from a template file is a drawing, and one saved as `.otg` is a template.
///
/// **The bookkeeping follows the content stamp, and never the dirty flag** (a reopen does not keep the flag): while the model is what it was when it was read from a foreign
/// file (`Session::content_unchanged`) the writer writes the generator and the thumbnail as the model holds them and no picture is rendered; otherwise, and for a drawing that was never read
/// from a file (it has no stamp), the generator is DiaCraft's and the first page is rendered for the thumbnail.
///
/// **The shapes are handed to the writer as a save into a file hands its new ones**: the engine's own shapes flattened to what a shape of an `.odg` is (`flatten_model`: a shape that holds
/// ODF data is in the file's form already, and is left as it is), which the writer's gate and this one count beside what the engine holds. Nothing the engine changes is the model's.
pub(crate) fn save_model(cmd: &str, s: &SaveInputs, doc: &Arc<Document>, variant: Variant, choice: Options) -> Result<Saved, NotMade> {
    // As for a save into a file.
    let doc = &across::let_go::without_shared(&crate::draw::comments::as_written_shared(doc));
    // A drawing of an `.odg` that went through a VSDX file: its plain words are on the row of their paragraph's style again.
    let on_first_rows = diacraft_vsdx::on_first_rows_again(doc).map(Arc::new);
    let doc = on_first_rows.as_ref().unwrap_or(doc);
    without_look::where_refused(doc, |look| save_model_with(cmd, s, doc, variant, choice, look))
}

/// [`save_model`] with the look of the theme or without it.
fn save_model_with(cmd: &str, s: &SaveInputs, doc: &Arc<Document>, variant: Variant, choice: Options, look: Look) -> Result<Saved, NotMade> {
    let content_unchanged = s.content_unchanged() == Some(true);
    let max = save_memory(&WriteOptions::default());
    let history = Some(s.history());
    let changed = has_a_change(history);
    // What the engine holds beside the drawing (the undo and redo steps): memory the save may not use. No earlier save as an `.odg` gave a writer a page or flattened a shape.
    let before = memory_gate(cmd, doc, history, &[], &[], max)?;
    // Each table is written as the object shape of its frame, from the markup it keeps.
    let objects = TableObjects::new();
    let mut written_as = tables::as_written_anew(doc, s.baseline.as_deref(), &objects);
    let planned = tables::edits(doc, None, &Default::default());
    tables::set_frames(&mut written_as, &planned.frames, &[]);
    let words = Arc::new(planned.words);
    let shaped: &Document = written_as.doc.as_ref().unwrap_or(doc);
    let fit = fit_pages(shaped);
    let paged: &Document = fit.as_ref().map_or(shaped, |fit| &fit.doc);
    let ModelBase { bare, without, given, carried_objects } = model_base(cmd, paged, choice)?;
    let base: &Document = without.as_ref().or(bare.as_ref()).unwrap_or(paged);
    // The copies are held beside the shapes of the model they replace, and the writer holds its package and the file read again beside both (its gate counts the model more than once): so the
    // copies may take a third of what a save may hold, and a drawing whose shapes would pass that is refused in words with nothing made past it (a drawing that shares what its shapes hold, as
    // a pasted freeform of a thousand rows ten thousand times does, is a model of a few megabytes and copies to gigabytes).
    let room = max.saturating_sub(before) / COPY_SHARE;
    let mut flat = flatten_model(base, &Flattened::default(), room, look).map_err(|why| model_refusal_of(cmd, &why, is_of_a_size(&why), changed))?;
    let to_write = flat.doc.as_ref().unwrap_or(base);
    // The PNG that stands for each SVG and WebP picture, which the writer writes beside it.
    let drawn = crate::picture_standin::for_writer(to_write);
    let to_write = drawn.as_ref().map_or(to_write, |(drawn, _)| drawn);
    let mut walked = 0;
    let held = if flat.doc.is_none() && written_as.doc.is_none() && fit.is_none() && bare.is_none() && without.is_none() {
        before
    } else {
        held_beside(to_write, doc, history, &[], &[], max, &mut walked)
    };
    // And what the shapes show of the effect cells, as for a save into a file.
    let held = held.saturating_add(flat.shown_effects_held);
    if held >= max {
        return Err(NotMade::TooLarge(failed(cmd, size_words(changed))));
    }
    let tiles = pattern_tiles(doc, None);
    let mut warnings = fit.as_ref().map(|fit| fit.words.clone()).unwrap_or_default();
    warnings.append(&mut flat.notes);
    warnings.extend(written_as.note.clone());
    warnings.extend(drawn.iter().flat_map(|(_, failed)| crate::picture_standin::odg_words(failed)));
    warnings.extend(across::onto::left_out_words(&given));
    warnings.extend(across::style_link_words(base).map_err(|why| failed(cmd, why))?);
    let unfolded = written_as.doc.as_ref().and_then(|_| fit_pages(doc));
    let pictured: &Document = match &written_as.doc {
        Some(_) => unfolded.as_ref().map_or(&**doc, |fit| &fit.doc),
        None => paged,
    };
    let thumbnail = model_thumbnail(pictured, content_unchanged, s.picture_clock, &mut warnings);
    let baseline = written_as.baseline.as_ref().or(s.baseline.as_deref());
    let (shown_before, bytes) = effects_before(baseline, held, max).map_err(|why| model_refusal_of(cmd, &why, is_of_a_size(&why), changed))?;
    let held = held.saturating_add(bytes);
    let mut options = writer_options(tiles, thumbnail, Some(variant), choice.drop_macros, &flat, shown_before, max.saturating_sub(held));
    options.content_unchanged = content_unchanged;
    options.route_ends = route_ends(to_write, None, &flat);
    options.tables = words;
    let mut written = write_with(to_write, None, &options).map_err(|e| model_refusal(cmd, &e, changed))?;
    crate::test_support::odg_saves::written(flat.steps, &written);
    let (words, carried, macros_dropped) = model_notes(to_write, &written.notes);
    warnings.extend(words);
    let checked = Some(model_checked(base, to_write, &written, choice.drop_macros, &options));
    // (What this save says of its file, the saves into the file do not say again.)
    let mut said = what_the_model_save_said(&written, to_write);
    said.of_tables(base, &options.tables);
    written.index.hold_shapes(|page, shape| flat.looks.plain_of(page, shape));
    let pages: Vec<Arc<diacraft_doc::Page>> = to_write.pages.iter().cloned().collect();
    let notes: Vec<serde_json::Value> = note::note(&note::find(to_write)).into_iter().collect();
    Ok(Saved {
        bytes: written.bytes,
        // What the file was written without, which every save into it leaves out too (`save`): DiaCraft's own skeleton when the drawing held it, and what the Save As was asked to leave out.
        state: OdgState::saved(
            written.index,
            flat.made,
            pages,
            super::LeftOut { skeleton: bare.is_some(), asked: choice, carried_objects, from_model: true },
            crate::check::after_the_model(said),
        )
        // What the file says of its tables' rows, for the saves into it.
        .with_tables(Arc::new(tables::Opened { files: planned.files, ..Default::default() })),
        warnings,
        notes,
        edited: !content_unchanged,
        carried,
        macros_dropped,
        checked,
    })
}

/// The memory gate before a save tells the writer anything: what the engine holds beside the drawing, refused when it is the whole of what a save may hold.
fn memory_gate(
    cmd: &str,
    doc: &Arc<Document>,
    history: Option<&History>,
    pages: &[Arc<diacraft_doc::Page>],
    kept: &[Arc<diacraft_doc::Shape>],
    max: u64,
) -> Result<u64, NotMade> {
    let mut walked = 0;
    let held = held_beside(doc, doc, history, pages, kept, max, &mut walked);
    if held >= max {
        return Err(NotMade::TooLarge(failed(cmd, size_words(has_a_change(history)))));
    }
    Ok(held)
}

/// The limits both saves give the writer: its own, with the memory the save may still hold.
fn writer_limits(max_write_memory: u64) -> diacraft_odg::Limits {
    let own = diacraft_odg::Limits::default();
    let max_items = crate::tally::io::items_override().unwrap_or(own.max_items);
    diacraft_odg::Limits { max_write_memory, max_items, ..own }
}

/// The options both saves give the writer, in the order they set them: the pattern tiles, the thumbnail, the kind, the macros and the drawing's group
/// figures, hidden text, group sides and shown effects, the effects the file's shapes showed before, and the memory left.
fn writer_options(
    pattern_tiles: pattern_tiles::Tiles,
    thumbnail: Option<Vec<u8>>,
    variant: Option<Variant>,
    drop_macros: bool,
    flat: &Flat,
    shown_before: diacraft_odg::ShownEffects,
    max_write_memory: u64,
) -> WriteOptions {
    WriteOptions {
        pattern_tiles: pattern_tiles.tiles,
        pattern_worn: pattern_tiles.worn,
        thumbnail,
        variant,
        drop_macros,
        group_figures: Arc::clone(&flat.figures),
        hidden_text: Arc::clone(&flat.hidden_text),
        text_faces: Arc::clone(&flat.text_faces),
        style_looks: flat.looks.said(),
        group_sides: Arc::clone(&flat.group_sides),
        group_points: Arc::clone(&flat.group_points),
        group_drawn: Arc::clone(&flat.group_drawn),
        from_master: Arc::clone(&flat.from_master),
        left_sections: Arc::clone(&flat.left_sections),
        shown_effects: Arc::clone(&flat.shown_effects),
        shown_effects_before: shown_before,
        limits: writer_limits(max_write_memory),
        ..WriteOptions::default()
    }
}

/// What the save said of its file that the check after it does not name again (`check::Said`): the connectors whose route it kept as the file has it (the index holds them, said by the save that kept them
/// or an earlier one) or wrote no path for, the groups whose frame it did not keep, the shapes whose outline it approximated, whose shear it dropped, whose fields and text elements it wrote as plain text
/// and whose line pattern it wrote solid, and the new shapes whose markup it did not write: each with the classes its words leave alone (`SaveNote`).
fn what_the_save_said(written: &diacraft_odg::Written, given: &Document) -> crate::check::Said {
    use crate::check::Class;
    use diacraft_odg::SaveNote;
    let mut said = crate::check::Said::default();
    let page_id = |at: usize| given.pages.get(at).map(|page| page.id);
    for at in 0..written.index.pages() {
        if let (Some(id), Some(page)) = (page_id(at), written.index.page(at)) {
            for shape in page.kept_route_ids() {
                *said.muted.entry((id, shape)).or_default() |= ROUTE;
            }
        }
    }
    let mute = |said: &mut crate::check::Said, page: usize, shape: u32, bits: u32| {
        if let Some(id) = page_id(page) {
            *said.muted.entry((id, shape)).or_default() |= bits;
        }
    };
    for note in &written.notes {
        match note {
            SaveNote::RouteNotWritten { page, shape }
            | SaveNote::RouteNotWrittenNoPath { page, shape }
            | SaveNote::RouteDroppedForVersion { page, shape } => mute(&mut said, *page, *shape, ROUTE),
            SaveNote::GroupFrameNotKept { page, shape, .. } => mute(&mut said, *page, *shape, Class::Connections.bit() | Class::Geometry.bit()),
            SaveNote::OutlineApproximated { page, shape } | SaveNote::ShearDropped { page, shape } => {
                mute(&mut said, *page, *shape, Class::Geometry.bit())
            }
            SaveNote::LinePatternSolid { page, shape } => mute(&mut said, *page, *shape, Class::StyleContent.bit()),
            SaveNote::LongText { page, shape } => mute(&mut said, *page, *shape, steps::LONG_TEXT),
            SaveNote::FieldWritten { page, shape, .. }
            | SaveNote::FieldAsText { page, shape, .. }
            | SaveNote::TextElementsNotWritten { page, shape, .. }
            | SaveNote::TextMarkupUnbound { page, shape, .. } => {
                mute(&mut said, *page, *shape, Class::Fields.bit() | Class::Pictures.bit() | Class::KeptData.bit() | Class::Hyperlinks.bit());
            }
            SaveNote::NewShapeUnwritten { page, shape, .. } => {
                said.unwritten.extend(page_id(*page).map(|id| (id, *shape)));
            }
            _ => {}
        }
    }
    said
}

/// Whether a save renders the picture of the first page: an edited save does, and the first save of a drawing with no file yet does, and **a flat file has no
/// thumbnail to write**, so none is rendered for it, whatever else is true.
fn wants_thumbnail(dirty: bool, first_save: bool, flat_file: bool) -> bool {
    (dirty || first_save) && !flat_file
}

/// What the save says when the picture of the first page cannot be made. A first save has nothing of its own to renew (the package may have a thumbnail of its
/// own, which it keeps, or none): what is true of it is that none was written. Any other save keeps the picture the file has.
fn thumbnail_words(first_save: bool, why: &str) -> String {
    if first_save {
        format!(said!("the picture of the first page could not be made, so no thumbnail was written: {why}"), why = why)
    } else {
        format!(said!("the picture of the first page in the file was not renewed: {why}"), why = why)
    }
}

/// Whether the drawing has a change to take back: one made since it was opened, as the undo steps say.
fn has_a_change(history: Option<&History>) -> bool {
    history.is_some_and(|history| history.undo_len() > 0)
}

/// The first page as a PNG of at most [`THUMBNAIL_PIXELS`] pixels on its long side, on white paper, as the window draws it, **within the limits of a picture that goes into a
/// file** (`Limits::preview`): counts of work and no time, so that the same drawing gives the same bytes however loaded the machine is. A drawing past them has a
/// picture of what the counts drew, cut at a point the drawing sets. `clock` is where a frame would read the time, which these limits hold none of (`Session::picture_clock`).
pub(crate) fn thumbnail(doc: &Document, clock: Clock) -> Result<Vec<u8>, String> {
    thumbnail_with(doc, Limits::preview(), clock)
}

/// [`thumbnail`] drawn within `limits`, reading the time from `clock`.
fn thumbnail_with(doc: &Document, limits: Limits, clock: Clock) -> Result<Vec<u8>, String> {
    let (rendered, _) = render_thumbnail(doc, limits, clock)?;
    encode_png(rendered.width, rendered.height, &unpremultiply(&rendered.rgba_premul), None).map_err(|e| e.to_string())
}

/// The frame of [`thumbnail_with`], and the work it was charged (`Renderer::work_done`).
pub(super) fn render_thumbnail(doc: &Document, limits: Limits, clock: Clock) -> Result<(diacraft_render::Rendered, u64), String> {
    let page = doc.first_foreground_page().ok_or("the drawing has no page")?;
    let (w, h) = page_paper_size(doc, page.id).ok_or("the page has no size")?;
    // A little under the bound, so that rounding the page's size up never passes it.
    let ppi = (THUMBNAIL_PIXELS - 1.0) / w.max(h);
    let view = View::fit_page(doc, page.id, ppi).ok_or("the page cannot be drawn at that size")?;
    let mut renderer = Renderer::with_shared_fonts(crate::measure::renderer_fonts());
    renderer.set_paper(Some(Rgba::WHITE));
    renderer.set_limits(limits);
    renderer.set_clock(clock);
    // The walk of a big page costs more than its few pixels: it is shared out over the machine's cores less one (`DIACRAFT_THREADS` says otherwise).
    renderer.set_parallel(Parallel::with_threads(default_threads()));
    let rendered = renderer.render(doc, page.id, &view);
    if rendered.rgba_premul.is_empty() {
        return Err("the page could not be drawn".to_owned());
    }
    Ok((rendered, renderer.work_done()))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/save/tests.rs"]
mod tests;
