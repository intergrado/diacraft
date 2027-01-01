//! The phases of saving a VSDX file in one form or another: what to write, from what, the check after the write, and the session's settling.

mod file_size;
mod for_others;
mod inputs;
mod line_words;
mod master_icons;
mod room;
mod ways;
mod write;
mod writer;
mod writer_doc;

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use diacraft_doc::{Document, RawElement};
use diacraft_vsdx::{Kind, Variant, WriteOptions, Written};
use serde_json::Value;

use super::exports::{bpmn, drawio, excalidraw};
use super::{
    Made, SavePath, StencilList, Target, Why, is_the_open_drawing, make_native, make_odg, make_odg_model, refused_save, save_path, settled_target,
    took_the_files_package_data, with_file_package_data, with_stencil_list,
};
use crate::Session;
use crate::across::{self, Options};
use crate::check;
use crate::cmd::my_shapes;
use crate::error::{EngineError, NotMade, Result, bad, changed_on_disk, failed};
use crate::file::{FileFormat, FileStamp, OpenFile};
use crate::session::saving::SaveInputs;
use crate::solutions::process::settings;

pub(crate) use writer::Writer;

use for_others::ForOthers;
use inputs::{Inputs, as_opened};
pub(super) use room::{SAVE_HAS_ROOM, STEPS_GONE, lets_go};
use ways::format_of;
pub(super) use write::without_what_is_the_files;
use writer_doc::WriterDoc;

/// What a Save As says of one type of file that no other has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Form {
    /// The compressed form of a draw.io file.
    pub compressed: bool,
    /// The page that a scene holds.
    pub page: Option<u32>,
    /// Whether a BPMN file holds the simulation, when a Save As says.
    pub simulation: Option<bool>,
    /// Whether a BPMN file that holds what the new one lacks is replaced all the same.
    pub drop_unread: bool,
}

/// What a save is asked for: whether the name of the file says its type (a Save As), whether a file that changed on the disk is replaced, what the file is written without, and its form.
#[derive(Clone, Copy)]
pub(in crate::cmd) struct SaveAsk {
    pub by_extension: bool,
    pub force: bool,
    pub options: Options,
    pub(super) form: Form,
}

/// A save as it was asked for, judged: what it took out of its session, the file it is to be written to and the writer of it. It holds no session, so the file is made of it on any thread.
pub(super) struct SavePlan {
    pub taken: SaveInputs,
    pub cmd: String,
    pub path: PathBuf,
    pub target: PathBuf,
    pub ask: SaveAsk,
    /// Whether the drawing stands on a VSDX file and is written whole and not spliced into it: the session let go of the model that file reads as, to have the room to save
    /// ([`SavePlan::for_room`]), or the drawing has another form than the file ([`crate::session::saving::Crossed`]).
    whole: bool,
    own: Option<(PathBuf, PathBuf, Option<FileStamp>)>,
    working: Option<FileFormat>,
    wanted: Target,
    route: SavePath,
}

/// Where a save's route led: to the file, made by the writer of another format, or to a VSDX file that is still to be made.
enum Routed<'a> {
    Made(Made),
    Vsdx(VsdxSave<'a>),
}

/// A save of a VSDX file.
struct VsdxSave<'a> {
    plan: &'a SavePlan,
    /// The type the file is of.
    named: Variant,
    /// The type the writer is asked for; `None` leaves the file the type it has.
    variant: Option<Variant>,
    /// Whether the file is written from the model alone, and not spliced into the one the drawing has.
    from_model: bool,
}

/// The VSDX document as its dressing phases leave it.
struct DocumentPlan {
    settled: Arc<Document>,
    to_write: WriterDoc,
    given: across::onto::Given,
    restore_from: Option<Document>,
    not_recorded: Option<&'static str>,
    /// DiaCraft's data with the list of open stencils, when the drawing takes it from the save.
    listed_data: Option<Arc<RawElement>>,
    adopts_what_was_settled: bool,
    names_said: Option<String>,
    /// Whether the drawing was given marks of a flowchart with lanes that it lacked, or a file written from the model its masters.
    marked: bool,
    stencil: bool,
    /// What the file holds for other programs and the drawing does not.
    for_others: ForOthers,
    into_own_file: bool,
    /// Whether the file the drawing stands on was written whole for want of room ([`SavePlan::for_room`]), which the answer says.
    whole: bool,
}

/// What the writer made and the check after it said.
struct WritePlan {
    written: Written,
    checked: check::Outcome,
    result: Value,
}

impl SavePlan {
    /// How the drawing's own file looked when it was read or last written, when this save goes into it and does not replace a file that something else has changed.
    pub(super) fn own_stamp(&self) -> Option<FileStamp> {
        let (_, resolved, then) = self.own.as_ref().filter(|_| !self.ask.force)?;
        then.filter(|_| is_the_open_drawing(&self.target, &[Some(resolved)]))
    }

    /// Whether the file is written whole because its model was let go of.
    fn for_room(&self) -> bool {
        self.whole && self.taken.crossed().is_none()
    }

    /// The refusal `not` of this save, with the types that take the drawing named first when it is one of a size.
    pub(super) fn refusal(&self, not: NotMade) -> EngineError {
        ways::named_first(&self.taken, &self.path, self.ask, not)
    }
}

/// **What is judged of a save before anything is made**, of the active document of `s`. The file that would be written is settled first ([`settled_target`]: a link is refused unless it leads to
/// the drawing's own file), and for `file.save_as` the extension of that file says the kind.
///
/// **The drawing's own file**. A path that is the drawing's own, opened or saved through a link, is written at the file the link led to
/// then, resolved once when it was opened or saved: a link pointed elsewhere since does not move the save. That
/// file is compared with how it looked when the drawing was opened or last saved (its size and modified time, `FileStamp`, and where they are as they
/// were, its bytes); if something else has changed it, the save is [`crate::EngineError::ChangedOnDisk`] and nothing is made, unless `force` is
/// true. Both commands judge the extension of the file that would be written; `file.save_as` takes the kind of file from it, and `file.save` keeps
/// the kind the file had.
///
/// A macro project is refused here for a draw.io file, a scene and a BPMN file. The VSDX writer finds one in the package, so a save of such a file is refused when the file is made.
pub(super) fn begin(s: &Session, cmd: &str, path: &Path, ask: SaveAsk) -> Result<SavePlan> {
    let mut plan = plan_of(s, cmd, path, ask)?;
    plan.route = judged_route(&plan)?;
    if let (Some(then), Some(source)) = (plan.own_stamp(), plan.taken.source())
        && changed_on_the_disk(s, &plan.target, then, source)
    {
        return Err(own_file_changed(cmd));
    }
    match plan.route {
        SavePath::DrawioModel => drawio::refuse_macros(&plan.taken, cmd, ask.by_extension, ask.options)?,
        SavePath::ExcalidrawModel => excalidraw::refuse_macros(&plan.taken, cmd, ask.by_extension, ask.options)?,
        SavePath::BpmnModel => bpmn::refuse_macros(&plan.taken, cmd, ask.by_extension, ask.options)?,
        _ => {}
    }
    Ok(plan)
}

/// **The file made in memory**, on any thread: the writer makes it and reads it back before it is returned, so a document the writer cannot write leaves the disk untouched.
///
/// # Errors
/// Why it was not made: what the save can still do about it is by the kind.
pub(super) fn make(plan: &SavePlan) -> std::result::Result<Made, NotMade> {
    let save = match routed(plan)? {
        Routed::Made(made) => return Ok(made),
        Routed::Vsdx(save) => save,
    };
    let mut inputs = inputs_of(&save)?;
    let mut document = document_of(&save, &inputs)?;
    write::dress_of(&save, &mut inputs, &mut document);
    let write = write::write_of(&save, &inputs, &mut document)?;
    Ok(write::finish(&save, inputs, document, write))
}

/// The refusal of a save that would replace a file that something else has changed.
pub(super) fn own_file_changed(cmd: &str) -> EngineError {
    changed_on_disk(
        cmd,
        "the file on the disk has been changed by something else since this drawing was opened or last saved, so it was not replaced; \
         save again with `force` to replace it, or save as another file",
    )
}

/// Phase one: the drawing's file, the type it is to be written as and the route to it.
fn plan_of(s: &Session, cmd: &str, path: &Path, ask: SaveAsk) -> Result<SavePlan> {
    let SaveAsk { by_extension, form, .. } = ask;
    if s.in_group() {
        return Err(failed(cmd, format!("`{cmd}` cannot run inside a batch or other undo group")));
    }
    // A drawing that came from a flat file (`.fodg`) is **saved in place as a flat file**: `file.save` writes the file's own form, whatever the file
    // is called. **A Save As is another matter**: it writes the drawing from the model, as a `.diacraft` file, an `.odg` package or a VSDX type, as for any
    // drawing, and the flat file is left as it is. A `.fodg` is never a Save As target (below), and a flat document is never written under another name or the name of an `.odg`.
    let flat = s.source().is_some_and(OpenFile::is_flat);
    // A new drawing, or one made from a template, has no file of its own (and keeps no template's bytes, NP10): nothing it is saved to is "its own file".
    let own = s.source().filter(|f| f.is_named()).map(|f| (f.path().to_path_buf(), f.target().to_path_buf(), f.stamp()));
    let target = settled_target(s, cmd, path, own.as_ref().map(|(own_path, resolved, _)| (own_path.as_path(), resolved.as_path())))?;
    // Save As does not offer `.fodg`: judged on the file that would be written, as the other extensions are.
    if by_extension && target.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("fodg")) {
        return Err(bad(cmd, crate::odgfile::FODG_NOT_OFFERED));
    }
    // The type of file a save writes is decided by the drawing's working file and by the name it is given (`save_path`): a `.diacraft` file is written as one whatever the
    // name of the file it is saved over (the bytes decided what it is when it was opened, 1.2), and Save As goes by the extension. A refusal is in words, before anything is made.
    let working = s.source().and_then(OpenFile::format);
    let stencil = s.is_stencil();
    let wanted = match s.source().and_then(OpenFile::native) {
        Some(native) if !by_extension => Target::Diacraft(native.kind()),
        _ => Target::of_path(&target),
    };
    // **`file.save` keeps the format of the file the drawing has**, whatever the table says of another one: a name that is another format's is no name for this file, and is refused
    // with the words of the drawing's own file (use `file.save_as`). Without this, saving a VSDX package called
    // `a.odg`, or an `.odg` called `a.diacraft`, would turn the file into another format by its name. (Save As is the way to change the format, and names it.)
    let wanted = match working {
        Some(format) if !by_extension && format_of(wanted).is_some_and(|named| named != format) => Target::Other,
        _ => wanted,
    };
    if form.page.is_some() && wanted != Target::Excalidraw {
        return Err(bad(cmd, "`page` is for an .excalidraw file, which holds one page: every other type holds every page of the drawing"));
    }
    // (A flat file is saved as it is by `file.save`, whatever it is called: its own file is not named for a type. A Save As goes by the table, but a flat file is **no package to splice into**:
    // an `.odg` or `.otg` that it is saved as is written from the model, as for a drawing that has no `.odg` of its own.)
    let route = match save_path(working, stencil, wanted) {
        _ if flat && !by_extension => SavePath::OdgSplice(diacraft_odg::Variant::Drawing),
        SavePath::OdgSplice(variant) if flat => SavePath::OdgModel(variant),
        other => other,
    };
    let taken = s.save_inputs().ok_or_else(|| failed(cmd, "no document open"))?;
    let whole = working == Some(FileFormat::Vsdx) && (taken.baseline.is_none() || taken.crossed().is_some());
    Ok(SavePlan { taken, cmd: cmd.to_owned(), path: path.to_path_buf(), target, ask, whole, own, working, wanted, route })
}

/// The route after what an `.odg` is asked to leave out and what its drawing is, or the refusal of one that leads to no file.
fn judged_route(plan: &SavePlan) -> Result<SavePath> {
    let (s, SaveAsk { by_extension, options, .. }) = (&plan.taken, plan.ask);
    // **A Save As from an `.odg` to another `.odg` that is asked to leave out what the file carries of another format** (a VBA project, VSDX objects that ride in it) is written from the model, as a
    // Save As of a VSDX file to an `.odg` is: a splice into the file cannot take out of it what it holds.
    let leaves_out = || {
        // (An object that a person deleted is nothing to leave out.)
        let without = across::let_go::without(s.document());
        let doc = without.as_ref().unwrap_or_else(|| s.document());
        let earlier = s.source().and_then(OpenFile::odg).map(|state| state.left_out().asked).unwrap_or_default();
        let new = Options { drop_macros: options.drop_macros && !earlier.drop_macros, drop_objects: options.drop_objects && !earlier.drop_objects };
        across::dropped::odg_leaves_out(doc, new).unwrap_or(false)
    };
    match plan.route {
        SavePath::OdgSplice(kind) if by_extension && !options.is_empty() && leaves_out() => Ok(SavePath::OdgModel(kind)),
        // A drawing that has another form than its file is written whole into it, in the kind the file has.
        SavePath::OdgSplice(kind) if s.crossed().is_some() => {
            let own = s.source().and_then(|file| diacraft_odg::sniff(file.bytes())).filter(|_| !by_extension);
            Ok(SavePath::OdgModel(own.unwrap_or(kind)))
        }
        // An object whose shape an undo brought back has no frame in the file, and a splice writes none: the file, which was written from the drawing, is written from it again.
        SavePath::OdgSplice(kind) if brings_an_object_back(s, options) => Ok(SavePath::OdgModel(kind)),
        SavePath::Refused(why) => Err(refused_save(&plan.cmd, why, by_extension)),
        other => Ok(other),
    }
}

/// Phase two: the writers that are not the VSDX one.
fn routed(plan: &SavePlan) -> std::result::Result<Routed<'_>, NotMade> {
    let (s, cmd, SaveAsk { by_extension, options, form, .. }) = (&plan.taken, &*plan.cmd, plan.ask);
    let (path, target, time) = (&*plan.path, plan.target.clone(), save_time(s, by_extension));
    match (plan.route, plan.wanted) {
        // A `.diacraft` drawing saved as a VSDX type is written from the model alone (`write_with(doc, None, ..)`): a `.diacraft` file keeps no VSDX file to write into.
        (SavePath::VsdxModel, Target::Vsdx(named)) => Ok(Routed::Vsdx(vsdx_save(plan, named, true))),
        (SavePath::VsdxSplice(named), _) => Ok(Routed::Vsdx(vsdx_save(plan, named, false))),
        (SavePath::Native(kind), _) => make_native(s, cmd, path, target, kind, time).map(Routed::Made),
        // The kind a Save As names (`.odg` a drawing, `.otg` a template) is asked of the writer, and a Save keeps the kind the file has.
        (SavePath::OdgSplice(variant), _) => make_odg(s, cmd, path, target, by_extension.then_some(variant), options, time).map(Routed::Made),
        // An `.odg` or `.otg` written from the model alone: the drawing's working file is a `.diacraft` file, or it has none.
        (SavePath::OdgModel(variant), _) => make_odg_model(s, cmd, path, target, variant, options, time).map(Routed::Made),
        // Every page as a draw.io file, from the model: the form is the Save As's, or for a Save the one the file has.
        (SavePath::DrawioModel, _) => {
            let asked = drawio::Asked { by_extension, options, compressed: form.compressed, time };
            drawio::make(s, cmd, path, target, asked).map(Routed::Made)
        }
        // One page as a scene, from the model: the page is the Save As's, or for a Save the one the file has.
        (SavePath::ExcalidrawModel, _) => {
            let asked = excalidraw::Asked { by_extension, page: form.page, options, time };
            excalidraw::make(s, cmd, path, target, asked).map(Routed::Made)
        }
        // Every page that holds an element as a BPMN file, from the model.
        (SavePath::BpmnModel, _) => {
            let asked = bpmn::Asked { by_extension, simulation: form.simulation, drop_unread: form.drop_unread, options, time };
            bpmn::make(s, cmd, path, target, asked).map(Routed::Made)
        }
        (SavePath::Refused(_) | SavePath::VsdxModel, _) => Err(refused_save(cmd, Why::NoType(plan.working), by_extension).into()),
    }
}

/// Whether the drawing shows an object that its `.odg` lacks a frame of and that only the model writer writes one for ([`undone_object`](crate::odgfile::undone_object)).
fn brings_an_object_back(s: &SaveInputs, options: Options) -> bool {
    s.source().and_then(OpenFile::odg).is_some_and(|state| crate::odgfile::undone_object::needs_a_frame(s.document(), state, options))
}

/// Whether something else changed the drawing's file at `target` since it was read or written: its size or modified time is other than `then`, or they are as they were and it holds other bytes than
/// `read`. A file that has gone is written again. The bytes are read only when the size and time do not answer.
fn changed_on_the_disk(s: &Session, target: &Path, then: FileStamp, read: &OpenFile) -> bool {
    stamp_of_target(s, target).is_some_and(|now| now != then || holds_other_bytes(s, target, read))
}

/// Whether the file at `target` holds other bytes than `read` was read or written with: a file of My Shapes is asked of the session's store, any other of the disk.
fn holds_other_bytes(s: &Session, target: &Path, read: &OpenFile) -> bool {
    match crate::cmd::my_shapes::place::name_of(target) {
        Some(name) => crate::cmd::my_shapes::place::holds_other_bytes(s, &name, read),
        None => read.differs_on_disk(target),
    }
}

/// A save of a file of the type `named`, spliced into the one the drawing has or written `from_model`; the drawing's own file that is to be written whole is written from the model too.
fn vsdx_save(plan: &SavePlan, named: Variant, from_model: bool) -> VsdxSave<'_> {
    // A Save keeps the type its file has, which a file written whole is asked for by name.
    let kept = || plan.taken.source().and_then(OpenFile::extension).and_then(Variant::from_extension);
    let by_extension = plan.ask.by_extension;
    let variant = if plan.whole && !by_extension { kept().or(Some(named)) } else { by_extension.then_some(named) };
    let from_model = from_model || plan.whole;
    VsdxSave { plan, named, variant, from_model }
}

/// Phase three: the drawing and file a VSDX save works from, and the options of its writer.
fn inputs_of(save: &VsdxSave<'_>) -> Result<Inputs> {
    let VsdxSave { plan, named, variant, from_model } = save;
    let (s, SaveAsk { by_extension, options, .. }, from_model) = (&plan.taken, plan.ask, *from_model);
    // (No content stamp is made here: a pending one keeps the document the drawing was read as, and is made when something asks for it.)
    let (doc, source, baseline) = (Arc::clone(&s.doc), s.source.clone(), s.baseline.clone());
    // **From the model alone** (`SavePath::VsdxModel`), there is no file to splice into: the working file is a `.diacraft` one, whose bytes are no VSDX package. Whether the drawing is the
    // one its VSDX file was read as is the content stamp's to say (the thumbnail, `Application` and `modified` are kept when it is, and written as an edited save
    // writes them when it is not, or when there is no stamp to ask), and never the dirty flag's, which a reopen does not keep. A save into a VSDX file judges for itself.
    // **The objects the model writer writes as embeddings are left out of a splice**: the file holds each once, as an embedding, and the drawing, which still holds the part the embedding was written from,
    // is given to a splice without it, as is the baseline it is compared with. Otherwise an edit rewrites DiaCraft's part from the drawing and puts the object's file in it a second time.
    let natively: Arc<[Arc<str>]> = if from_model { Arc::default() } else { source.as_ref().map(|f| Arc::clone(f.natively())).unwrap_or_default() };
    let mut spliced_baseline = baseline.as_ref().filter(|_| !from_model).map(|held| WriterDoc::Shared(Arc::clone(held)));
    if let Some(held) = &mut spliced_baseline {
        held.change(|held| Ok(across::natively::without_parts(Cow::Borrowed(held), &natively)))?;
    }
    let as_opened = spliced_baseline.as_ref().and_then(|held| as_opened(held.doc(), &doc));
    let content_unchanged = from_model && s.content_unchanged() == Some(true);
    // **What a Save As left out stays out of every save into the file it wrote**: `earlier` is what the file lacks already, and `asked` what it will lack when this save is
    // written. A file written from the model has no earlier, unless it is the drawing's own file written whole, and a file the drawing was read from has none.
    let earlier = if from_model && !plan.whole { Options::default() } else { source.as_ref().map(OpenFile::asked).unwrap_or_default() };
    let asked = earlier.union(options);
    // Whether the type written holds a macro project: the type a Save As names, and for a Save the type the file has.
    let macro_enabled = if by_extension {
        named.macro_enabled
    } else {
        source.as_ref().and_then(OpenFile::extension).and_then(Variant::from_extension).map_or(named.macro_enabled, |v| v.macro_enabled)
    };
    // `recalc_document` stays false: no command changes geometry without recomputing what depends on it yet (revisit when one does).
    // A drawing with no file yet (a new one, or one made from a template: it keeps no file's bytes, NP10) is written as a new document, with times of its own. (A source with no path is the
    // bytes of a template an `.odg` drawing was made from, which no command makes now.)
    // A draw.io file and a BPMN file keep nothing of a VSDX package: a drawing that stands on one is written as a new document, as a drawing with no file is.
    let new_copy = source.as_ref().is_none_or(|f| !f.is_named() || matches!(f.format(), Some(FileFormat::Drawio | FileFormat::Bpmn)));
    // **A Save with no edit into a file this session wrote writes the bytes the last save wrote**, the program's name in its properties included: the model writer keeps the
    // name of the program a drawing was read from while its content is as read (the unedited visit), and a splice names DiaCraft on every save.
    let resave_unedited = !from_model && !by_extension && !s.is_dirty() && source.as_ref().is_some_and(OpenFile::written_here);
    let write_options = WriteOptions {
        variant: *variant,
        now: s.now(),
        recalc_document: false,
        drop_macros: asked.drop_macros,
        new_copy,
        content_unchanged,
        resave_unedited,
        save_as: by_extension,
        // (What the check of the file may hold is known once the copy that is written is made.)
        check_room: None,
        counted_file: 0,
        language: Some(s.language.clone()),
    };
    // The modified time the drawing holds before the save, to see whether the file it writes holds another.
    let held_time = doc.props.modified.clone();
    Ok(Inputs {
        doc,
        source,
        baseline,
        spliced_baseline,
        as_opened,
        from_model,
        natively,
        content_unchanged,
        earlier,
        asked,
        macro_enabled,
        write_options,
        held_time,
    })
}

/// The document as the writer is given it, for a save across or with objects left out.
fn across_input(cmd: &str, inputs: &Inputs, mut to_write: WriterDoc) -> Result<(WriterDoc, across::onto::Given, Option<Document>)> {
    let mut restore_from: Option<Document> = None;
    let given = if inputs.from_model {
        let owned = to_write.change(|given| with_file_package_data(cmd, inputs.source.as_ref(), inputs.baseline.as_deref(), Cow::Borrowed(given)))?;
        if took_the_files_package_data(inputs.source.as_ref(), owned) {
            // The entries of the file are on the drawing now, and with them those of what was deleted since the file was written.
            to_write.change(|given| Ok(across::let_go::without(given).map_or(Cow::Borrowed(given), Cow::Owned)))?;
            if !inputs.asked.is_empty() {
                restore_from = Some(Document::clone(to_write.doc()));
            }
        }
        let mut given = across::onto::given(to_write.doc(), diacraft_doc::Format::Vsdx, inputs.asked).map_err(|why| failed(cmd, why))?;
        if let Some(changed) = given.doc.take() {
            to_write = WriterDoc::Owned(Box::new(changed));
        }
        given
    } else if inputs.asked.is_empty() {
        across::onto::Given::default()
    } else {
        // A save into a file that lacks what a Save As left out: the writer is given the drawing as it was given then (`across::dropped`).
        let mut left = Default::default();
        to_write.change(|given| {
            let (made, gone) =
                across::dropped::given(given, inputs.asked, inputs.earlier.drop_macros && !inputs.macro_enabled).map_err(|why| failed(cmd, why))?;
            left = gone;
            Ok(made)
        })?;
        across::onto::Given { left, ..across::onto::Given::default() }
    };
    Ok((to_write, given, restore_from))
}

/// The kind of file the save writes: the one a Save As names, and for a Save the one the file has.
fn written_kind(save: &VsdxSave<'_>, inputs: &Inputs) -> Kind {
    let own = inputs.source.as_ref().and_then(OpenFile::extension).and_then(Variant::from_extension);
    own.filter(|_| !save.plan.ask.by_extension).map_or(save.named.kind, |variant| variant.kind)
}

/// The drawing with the marks that its flowcharts with lanes, and the document that holds them, lack; `None` when nothing is lacked.
fn marked_whole(doc: &Document) -> Option<Document> {
    let parts = crate::draw::container::swimlane::marks::swimlane_marks::complete(doc);
    crate::draw::container::swimlane::marks::document_marks::complete(parts.as_ref().unwrap_or(doc)).or(parts)
}

/// **The masters of the flowcharts with lanes are put into the file and not into the drawing**, those the file holds as it holds them. `as_read`: the save writes the drawing into
/// its file with no change. → whether there are any.
fn put_masters_in(to_write: &mut WriterDoc, inputs: &Inputs, as_read: bool) -> Result<bool> {
    let file = inputs.file();
    let mut some = false;
    to_write.change(|given| {
        let with = crate::draw::container::swimlane::marks::lane_masters::put_in(given, file, as_read);
        some = with.is_some();
        Ok(with.map_or(Cow::Borrowed(given), Cow::Owned))
    })?;
    // The shapes that draw their title themselves say where it is by a member of the file's alone.
    to_write.change(|given| {
        let with = across::list_heads::members::put_in(given, file);
        some |= with.is_some();
        Ok(with.map_or(Cow::Borrowed(given), Cow::Owned))
    })?;
    // The strips of titles are lengths there, so that they keep their depth when a side is pulled.
    to_write.change(|given| Ok(across::title_strips::put_in(given, file).map_or(Cow::Borrowed(given), Cow::Owned)))?;
    Ok(some)
}

/// **A label with a word longer than its text block gets a wider one in the file and not in the drawing**, the one the file holds as it holds it.
fn widen_labels(to_write: &mut WriterDoc, inputs: &Inputs) -> Result<()> {
    let file = inputs.file();
    to_write.change(|given| Ok(across::long_words::put_in(given, file).map_or(Cow::Borrowed(given), Cow::Owned)))?;
    Ok(())
}

/// **A cell that tells the time holds the time of the save in the file and not in the drawing**, the one the file holds as it holds it.
fn tell_the_time(s: &SaveInputs, to_write: &mut WriterDoc, inputs: &Inputs) -> Result<()> {
    // The unchanged drawing of another program is written as its file had it.
    if inputs.content_unchanged && !diacraft_doc::units_are_ours_to_state(to_write.doc()) {
        return Ok(());
    }
    let file = inputs.file();
    let env = crate::draw::fields::Env::new(s.local_now(), None);
    to_write.change(|given| Ok(across::clock_cells::put_in(given, file, &env).map_or(Cow::Borrowed(given), Cow::Owned)))?;
    Ok(())
}

/// Phase four: the drawing as the writer states it, and the copy a save across gives the writer.
fn document_of(save: &VsdxSave<'_>, inputs: &Inputs) -> Result<DocumentPlan> {
    let VsdxSave { plan, named, .. } = save;
    let (s, cmd, by_extension) = (&plan.taken, &*plan.cmd, plan.ask.by_extension);
    // Whether there is a file to splice into.
    let spliced = inputs.original().is_some();
    // **Background pages first**: a drawing with no file to splice into (a new one, and one written from the model alone) and a Save As, which writes a
    // file of its own, list every background page before every foreground one, as all 70 files of the corpus that hold both kinds do. A drawing a session makes keeps them so and is
    // not touched; the drawing of a file that has another order is put in order here, and **becomes the order the file holds** below, so that the next save compares the same order (no undo step).
    // A Save into the drawing's own file changes only what was edited, and keeps the order the file has.
    let ordered: Option<Arc<Document>> = if !spliced || by_extension { inputs.doc.pages_background_first().map(Arc::new) } else { None };
    let reordered = ordered.is_some();
    let settled: Arc<Document> = ordered.unwrap_or_else(|| Arc::clone(&inputs.doc));
    // **A whole-shape glue of plain places is given its formulas by a save that writes the file again**. The application drops a whole-shape `Connect` row whose
    // end cells hold no glue formula, and a connector pasted from a draw.io diagram or copied from an `.odg` drawing holds plain places there. A save into the file after a change, and any Save As,
    // give the ends of a connector of DiaCraft's the cells that a save across gives them (another program's own ends are kept), on every page. **A Save As also gives a connector of
    // DiaCraft's that lacks them the cells that make it one the application routes**, and a Save into the file gives them to the connectors new to the file only.
    // The cells **become the drawing's**, like the order above (no undo step), so that the next save compares the file with a drawing that holds them. A Save with no change writes
    // the pages as they were read. (A save from the model dresses its own copy below.)
    let dressed = if spliced {
        let splice = across::onto::Splice::of(by_extension, s.is_dirty());
        across::onto::for_splice(&settled, splice, inputs.baseline.as_deref()).map_err(|why| failed(cmd, why))?
    } else {
        None
    };
    let settled_glue = dressed.is_some();
    let settled: Arc<Document> = dressed.map(Arc::new).unwrap_or(settled);
    // Both VSDX writers and their read-back check use the same portable text frame. An unedited Save into the original file keeps its pages.
    let rewrite_pages = !spliced || by_extension || s.is_dirty();
    let labels = across::connector_text::for_vsdx(&settled, rewrite_pages).map_err(|why| failed(cmd, why))?;
    let mut adopts_what_was_settled = reordered || settled_glue || labels.is_some();
    let settled = labels.map(Arc::new).unwrap_or(settled);
    // **The marks by which other programs know a flowchart with lanes**: a drawing or a template that holds one is given what it and its parts lack of them, whether or not it was
    // edited, and the marks become the drawing's (no undo step), so that the next save finds nothing to give.
    let completed = if written_kind(save, inputs) == Kind::Stencil { None } else { marked_whole(&settled) };
    let mut marked = completed.is_some();
    adopts_what_was_settled |= marked;
    let settled = completed.map(Arc::new).unwrap_or(settled);
    let (to_write, not_recorded, listed_drawn) = with_stencil_list(s, &settled, StencilList::of_vsdx(named.kind));
    adopts_what_was_settled |= listed_drawn;
    let to_write = match to_write {
        Cow::Owned(doc) => WriterDoc::Owned(Box::new(doc)),
        Cow::Borrowed(_) => WriterDoc::Shared(Arc::clone(&settled)),
    };
    // **What a person deleted is not in the file**: the writer, and the check after it, are given the drawing without it. The session's drawing (`settled`) keeps it for an undo.
    let to_write = across::let_go::without(to_write.doc()).map_or(to_write, |without| WriterDoc::Owned(Box::new(without)));
    // **A save across**: a drawing that stands on an `.odg` takes the package data of that file as it is now (as a save as `.diacraft` does), and the model writer is given the drawing
    // as the other format needs it: the objects left out when asked, and the picture box of a picture an `.odg` held (`across::onto`).
    // The drawing a Save As that leaves something out puts what it left out back on (`across::dropped::restore`): the drawing as the writer was given it, with the package data of the `.odg` it stands on
    // when it was given that (the session's drawing held an object's file that the `.odg` does not, its frame deleted, which the Save As did not write and `restore` put back, and the
    // next edit would write it into the file the Save As wrote without it). `None` when that is the drawing itself.
    let (mut to_write, given, restore_from) = across_input(cmd, inputs, to_write)?;
    // (And it is not what was deleted that is put back.)
    let restore_from = restore_from.or_else(|| if inputs.asked.is_empty() { None } else { across::let_go::without(&settled) });
    if !inputs.from_model {
        to_write.change(|given| Ok(across::natively::without_parts(Cow::Borrowed(given), &inputs.natively)))?;
    }
    let listed_data = if listed_drawn { to_write.doc().diacraft.clone() } else { None };
    // What a deleted shape held of another program's settings is not in the file either. The session's drawing keeps it.
    to_write.change(|given| Ok(settings::to_save(given, inputs.baseline.as_deref(), s.is_dirty())))?;
    let holds_pages = written_kind(save, inputs) != Kind::Stencil;
    if holds_pages {
        // (A file written from the model holds more than the drawing did.)
        marked |= put_masters_in(&mut to_write, inputs, !rewrite_pages)? && inputs.from_model;
    }
    line_words::keep(save, inputs, &mut to_write)?;
    widen_labels(&mut to_write, inputs)?;
    tell_the_time(s, &mut to_write, inputs)?;
    let for_others = ForOthers::give(&mut to_write, inputs, holds_pages, save.plan.ask.by_extension)?;
    Ok(DocumentPlan {
        settled,
        to_write,
        given,
        restore_from,
        not_recorded,
        listed_data,
        adopts_what_was_settled,
        names_said: None,
        marked,
        stencil: false,
        for_others,
        into_own_file: false,
        whole: plan.for_room(),
    })
}

/// How the file at `target` looks now, asked of the session's store for a file of My Shapes and of the disk for any other; `None` when it is not there.
pub(in crate::cmd::file) fn stamp_of_target(s: &Session, target: &Path) -> Option<FileStamp> {
    match my_shapes::place::name_of(target) {
        Some(name) => my_shapes::place::stamp_now(s, &name),
        None => FileStamp::of_path(target),
    }
}

/// **The time recorded as the drawing's modified time**: every Save As, edited or not, and
/// every save of a changed drawing (changes that are not saved, or no file of its own yet) record it, in the file and in the drawing that is open, for every format; a Save with no edit into
/// the drawing's own file records none and writes what it wrote. `None` when no clock can be read.
pub(in crate::cmd::file) fn save_time(s: &SaveInputs, save_as: bool) -> Option<Arc<str>> {
    let records = save_as || s.is_dirty() || !s.source().is_some_and(OpenFile::is_named);
    records.then(|| s.now().and_then(diacraft_calc::utc_iso)).flatten().map(Arc::from)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/file/save_plan/tests.rs"]
mod tests;
