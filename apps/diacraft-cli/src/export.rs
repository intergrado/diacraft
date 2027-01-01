//! `diacraft-cli export`: a page of a drawing, its content or chosen shapes as a picture (PNG, JPG, GIF, TIFF, BMP, EMF, WMF, SVG or PDF), or every page as one web page (`.html`), one
//! presentation (`.pptx`) or one BPMN process model (`.bpmn`).
//!
//! A picture, an Excalidraw scene, a BPMN process model and a Mermaid flowchart are written by the engine's own `file.open` and `file.export`, so what is drawn, left out or drawn by a
//! stand-in is the window's own. A web page and a presentation read the drawing with the format's reader and are made by the engine's writers. A file that cannot be read gives the same
//! words either way, with the kind of trouble and never the path.
//!
//! The file goes exactly where `--out` says, whole or not at all, and never over the drawing. The command line has no granted folders: the automation roots guard `mcp` and the control
//! channel, whose clients did not type the path. A `convert` to a picture, a scene, a flowchart or a presentation comes through [`make`].

use std::path::Path;

use craft_atomic::atomic_write;
use diacraft_doc::Document;
use diacraft_engine::drawiofile::written::{self, Written};
use diacraft_engine::file::{package_file_cap, read_drawing_stamped};
use diacraft_engine::presentation;
use diacraft_engine::webpage::{self, Failure as Failure_, Pick, Request};
use diacraft_engine::{EngineError, Session, shown};
use diacraft_render::export::TextMode;
use diacraft_render::{Parallel, Renderer, default_threads};
use diacraft_vsdx::Limits;
use serde_json::{Value, json};

use crate::args::{BpmnOptions, ExportArgs, Format, PictureParams};
use crate::convert::engine_words;
use crate::open_notes::OpenNotes;
use crate::{Failure, say, write_answer};

/// The most characters of a message from the drawing that is repeated.
const MOST_SHOWN: usize = 300;

pub fn run(args: ExportArgs) -> Result<(), Failure> {
    let (line, _input, _notes) = make(&args)?;
    write_answer(&line)?;
    for sentence in summary(&line) {
        say(std::io::stderr(), &format!("{sentence}\n"));
    }
    Ok(())
}

/// Writes what `args` asks (`export` and `convert` to a picture type): the line `export` prints, the type of the drawing that was read, as `file.open` names it (`vsdx`,
/// `diacraft-stencil`, `odg`...; `None` for a package that is none of the six VSDX types), and what its open left out or drew plainly.
pub fn make(args: &ExportArgs) -> Result<(Value, Option<String>, OpenNotes), Failure> {
    match args.format {
        Format::Excalidraw(_) => scene(args),
        Format::Bpmn(choices) => model(args, choices),
        Format::Mermaid => flowchart(args),
        // A web page and a presentation are every page, not one.
        Format::Html => every_page(args, make_web_page),
        Format::Pptx => every_page(args, make_presentation),
        Format::Png | Format::Jpg | Format::Gif | Format::Tiff | Format::Bmp | Format::Emf | Format::Wmf | Format::Svg | Format::Pdf => picture(args),
    }
}

/// The drawing read with its format's reader and written whole by `write`: a web page or a presentation.
fn every_page(args: &ExportArgs, write: fn(&ExportArgs, &Document) -> Result<Value, Failure>) -> Result<(Value, Option<String>, OpenNotes), Failure> {
    let limits = Limits::default();
    let (bytes, _) = read_drawing_stamped(Path::new(&args.file), package_file_cap(&limits))
        .map_err(|e| Failure::Message(format!("cannot read the drawing: {e}")))?;
    let (mut doc, input, notes) = read_drawing(&bytes, &args.file, &limits)?;
    drop(bytes);
    // An SVG or WebP picture is drawn through the PNG that stands for it, which a session makes at its open.
    diacraft_engine::draw_stand_ins(&mut doc);
    make_answer(args, &doc, input, notes, write)
}

/// A page, its content or chosen shapes as a picture: `file.open`, then the engine's own `file.export`, which the window writes with too.
fn picture(args: &ExportArgs) -> Result<(Value, Option<String>, OpenNotes), Failure> {
    // A file that cannot be read is said so, in the words of a read; anything else the open refuses is said by the open.
    let (mut session, opened) = opened_to_export(args).map_err(|refused| unreadable(&args.file).unwrap_or(refused))?;
    let mut params = json!({ "path": args.out });
    if args.page.is_some() || args.picture.as_ref().is_none_or(PictureParams::takes_page) {
        params["page"] = json!(page_of(&session, args.page.unwrap_or(1))?);
    }
    put_drawing_choices(args, &mut params);
    if let Some(choices) = &args.picture {
        choices.put_into(&mut params);
    }
    let mut line = session.execute("file.export", &params).map_err(|e| not_written(&args.out, &e))?;
    // The line of a picture holds no part drawn and no resolution, as it never has. A published PDF answers its pages and no one page.
    if line.get("page").is_some()
        && let Some(fields) = line.as_object_mut()
    {
        for key in ["scope", "ppi", "part"] {
            fields.remove(key);
        }
    }
    shorten_names(&mut line);
    Ok(exported(args, line, &opened))
}

/// The names of pages from the drawing, in the page a picture is of and in the pages of a published PDF, as a line holds them.
fn shorten_names(line: &mut Value) {
    let shorten = |page: &mut Value| {
        if let Some(name) = page.get("name").and_then(Value::as_str).map(|name| shown(name, MOST_SHOWN)) {
            page["name"] = json!(name);
        }
    };
    if let Some(page) = line.get_mut("page") {
        shorten(page);
    }
    if let Some(pages) = line.get_mut("pages").and_then(Value::as_array_mut) {
        pages.iter_mut().for_each(shorten);
    }
}

/// Why the bytes of `file` cannot be had; `None` when they can, so that what was refused is the drawing and not the file.
fn unreadable(file: &str) -> Option<Failure> {
    let cap = package_file_cap(&Limits::default());
    read_drawing_stamped(Path::new(file), cap).err().map(|e| Failure::Message(format!("cannot read the drawing: {e}")))
}

/// What a person is told of a picture that was not written: the engine's words, and for a file that could not be written the words an export has.
fn not_written(out: &str, error: &EngineError) -> Failure {
    let words = engine_words(error);
    let Some(why) = words.strip_prefix("the picture could not be saved: ") else { return Failure::Message(words) };
    let out = Path::new(out);
    let why = match out.parent() {
        _ if out.is_dir() => "the path is a folder",
        Some(folder) if !folder.as_os_str().is_empty() && !folder.is_dir() => "a folder in the path is not there",
        _ => why,
    };
    Failure::Message(format!("cannot write the file: {why}"))
}

/// The resolution, the text and the paper of `args`, put into the parameters of `file.export`.
fn put_drawing_choices(args: &ExportArgs, params: &mut Value) {
    if let Some(dpi) = args.dpi {
        params["dpi"] = json!(dpi);
    }
    if args.outlines {
        params["text"] = json!("outlines");
    }
    if args.transparent {
        params["transparent"] = json!(true);
    }
}

/// The file's own bytes decide, as for `file.open`, and in its order: a `.diacraft` file is read by its own reader (within what the process leaves of the memory budget), then an
/// OpenDocument drawing, then a draw.io file (finished as `file.open` finishes it), then a scene JSON file and a legacy XML drawing (finished the same way), then an SVG or SVGZ (the new drawing `file.open` makes of it), then a DOT graph, then a GraphML graph, then a BPMN process model, then a Mermaid diagram, then a VSDX package.
fn read_drawing(bytes: &[u8], file: &str, limits: &Limits) -> Result<(Document, Option<String>, OpenNotes), Failure> {
    let cannot = |e: &dyn std::fmt::Display| Failure::Message(format!("cannot open the drawing: {}", shown(&e.to_string(), MOST_SHOWN)));
    let name = Path::new(file).file_name().and_then(|n| n.to_str()).unwrap_or_default();
    let mut notes = OpenNotes::default();
    let (doc, input) = if diacraft_engine::nativefile::sniff(bytes).is_some() {
        let limits = diacraft_engine::nativefile::Limits::beside(diacraft_engine::memory::held());
        let read = diacraft_engine::nativefile::read_native(bytes, &limits).map_err(|e| cannot(&e))?;
        (read.doc, Some(diacraft_engine::nativefile::variant_word(read.opened.kind)))
    } else if let Some(variant) = diacraft_odg::sniff(bytes) {
        let (doc, _report) = diacraft_engine::odgfile::read_odg(bytes, &diacraft_odg::Limits::default()).map_err(|e| cannot(&e))?;
        (doc, Some(variant.extension()))
    } else if let Some(words) = diacraft_engine::odgfile::other_kind_words(bytes) {
        return Err(cannot(&words));
    } else if let Some((doc, imported)) = diacraft_engine::drawiofile::read_unattended(bytes, name).map_err(|e| cannot(&e))? {
        notes = OpenNotes::of_report(imported);
        (doc, Some("drawio"))
    } else if let Some((doc, imported)) = diacraft_engine::scenejsonfile::read_unattended(bytes, name).map_err(|e| cannot(&e))? {
        notes = OpenNotes::of_report(imported);
        (doc, Some("excalidraw"))
    } else if let Some((doc, imported)) = diacraft_engine::legacyxmlfile::read_unattended(bytes, name).map_err(|e| cannot(&e))? {
        notes = OpenNotes::of_report(imported);
        (doc, Some(diacraft_engine::legacyxmlfile::variant_of(name)))
    } else if let Some((doc, why)) = diacraft_engine::svgfile::read_unattended(bytes, name).map_err(|e| cannot(&e))? {
        notes = OpenNotes::of_svg(name, why.as_deref());
        (doc, Some("svg"))
    } else if let Some((doc, imported)) = diacraft_engine::dotfile::read_unattended(bytes, name).map_err(|e| cannot(&e))? {
        notes = OpenNotes::of_report(imported);
        (doc, Some("dot"))
    } else if let Some((doc, imported)) = diacraft_engine::graphmlfile::read_unattended(bytes, name).map_err(|e| cannot(&e))? {
        notes = OpenNotes::of_report(imported);
        (doc, Some("graphml"))
    } else if let Some((doc, imported)) = diacraft_engine::bpmnfile::read_unattended(bytes, name).map_err(|e| cannot(&e))? {
        notes = OpenNotes::of_report(imported);
        (doc, Some("bpmn"))
    } else if let Some((doc, imported)) = diacraft_engine::bpmnfile::xpdl::read_unattended(bytes, name).map_err(|e| cannot(&e))? {
        notes = OpenNotes::of_report(imported);
        (doc, Some("xpdl"))
    } else if let Some((doc, imported)) = diacraft_engine::mermaidfile::read_unattended(bytes, name).map_err(|e| cannot(&e))? {
        notes = OpenNotes::of_report(imported);
        (doc, Some("mermaid"))
    } else if diacraft_engine::scenejsonfile::is_png(bytes) {
        return Err(cannot(&diacraft_engine::scenejsonfile::ONLY_A_PICTURE));
    } else {
        let (doc, report) = diacraft_vsdx::read(bytes, limits).map_err(|e| {
            let extension = Path::new(name).extension().and_then(|extension| extension.to_str());
            match diacraft_engine::legacyxmlfile::no_xml_words(e.class(), extension) {
                Some(words) => cannot(&words),
                None => cannot(&e),
            }
        })?;
        (doc, report.variant.map(|variant| variant.extension()))
    };
    Ok((doc, input.map(str::to_owned), notes))
}

/// The line of one writer of the whole drawing (`make_web_page` or `make_presentation`), with what the open left out when it was imported.
fn make_answer(
    args: &ExportArgs,
    doc: &Document,
    input: Option<String>,
    notes: OpenNotes,
    write: fn(&ExportArgs, &Document) -> Result<Value, Failure>,
) -> Result<(Value, Option<String>, OpenNotes), Failure> {
    refuse_the_drawing_itself(&args.file, &args.out)?;
    let mut line = write(args, doc)?;
    notes.put_into(&mut line);
    Ok((line, input, notes))
}

/// One page as an Excalidraw scene, alone or inside its picture (`--out x.excalidraw`, `.excalidraw.png`, `.excalidraw.svg`): the engine's own `file.open` and `file.export`, whose answer the line
/// is, with `out` and, for a file that was imported, `imported`.
fn scene(args: &ExportArgs) -> Result<(Value, Option<String>, OpenNotes), Failure> {
    let (mut session, opened) = opened_to_export(args)?;
    let number = args.page.unwrap_or(1);
    let page = page_of(&session, number)?;
    let mut params = json!({ "path": args.out, "page": page });
    put_drawing_choices(args, &mut params);
    let line = session.execute("file.export", &params).map_err(|e| Failure::Message(format!("cannot write the scene: {}", engine_words(&e))))?;
    Ok(exported(args, line, &opened))
}

/// The BPMN process model of the drawing (`--out x.bpmn`): every page that holds a BPMN shape, or the one `--page N` counts, as the engine's own `file.export` writes it.
fn model(args: &ExportArgs, choices: BpmnOptions) -> Result<(Value, Option<String>, OpenNotes), Failure> {
    let (mut session, opened) = opened_to_export(args)?;
    let mut params =
        json!({ "path": args.out, "simulation": !choices.no_simulation, "details": !choices.no_details, "drop_unread": choices.drop_unread });
    if let Some(number) = args.page {
        params["page"] = json!(page_of(&session, number)?);
    }
    let line =
        session.execute("file.export", &params).map_err(|e| Failure::Message(format!("cannot write the process model: {}", engine_words(&e))))?;
    Ok(exported(args, line, &opened))
}

/// One page as a Mermaid flowchart (`--out x.mmd`), the one `--page N` counts or the first, as the engine's own `file.export` writes it.
fn flowchart(args: &ExportArgs) -> Result<(Value, Option<String>, OpenNotes), Failure> {
    let (mut session, opened) = opened_to_export(args)?;
    let page = page_of(&session, args.page.unwrap_or(1))?;
    let params = json!({ "path": args.out, "page": page });
    let line = session.execute("file.export", &params).map_err(|e| Failure::Message(format!("cannot write the flowchart: {}", engine_words(&e))))?;
    Ok(exported(args, line, &opened))
}

/// The drawing of `args` open in a session of this process, for an export that is the engine's, with what its open answered.
fn opened_to_export(args: &ExportArgs) -> Result<(Session, Value), Failure> {
    refuse_the_drawing_itself(&args.file, &args.out)?;
    let mut session = crate::new_session();
    let opened = session
        .execute("file.open", &json!({ "path": args.file, "edit_template": true }))
        .map_err(|e| Failure::Message(format!("cannot open the drawing: {}", engine_words(&e))))?;
    Ok((session, opened))
}

/// The `ID` of the page that `--page` counts as `number` in the drawing of `session`.
fn page_of(session: &Session, number: usize) -> Result<u32, Failure> {
    let doc = session.document().ok_or_else(|| no_such_page(0, number))?;
    Ok(doc.page_numbered(number).ok_or_else(|| no_such_page(doc.pages.len(), number))?.id)
}

/// The line of an export that the engine made, with `out` and what the open of the drawing, `opened`, left out.
fn exported(args: &ExportArgs, mut line: Value, opened: &Value) -> (Value, Option<String>, OpenNotes) {
    line["out"] = json!(args.out);
    let name = Path::new(&args.file).file_name().and_then(|n| n.to_str()).unwrap_or_default();
    let notes = OpenNotes::of_answer(name, opened);
    notes.put_into(&mut line);
    (line, opened["file"]["variant"].as_str().map(str::to_owned), notes)
}

/// What a person is told of a page number that the drawing, of `count` pages, has not.
pub(crate) fn no_such_page(count: usize, number: usize) -> Failure {
    let pages = if count == 1 { "1 page".to_owned() } else { format!("{count} pages") };
    Failure::Message(format!("the drawing has {pages}: there is no page {number}"))
}

/// The sentences a person is told of the file of `line`: what it could not keep, in the engine's words, and how many shapes of hidden layers an SVG holds, not drawn.
pub fn summary(line: &Value) -> Vec<String> {
    let mut sentences = line.get("written").and_then(Written::from_json).map(|what| written::words(&what)).unwrap_or_default();
    match line.get("hidden_shapes").and_then(Value::as_u64) {
        None | Some(0) => {}
        Some(1) => sentences.push("The file holds 1 shape of a hidden layer, not drawn.".to_owned()),
        Some(count) => sentences.push(format!("The file holds {count} shapes of hidden layers, not drawn.")),
    }
    sentences
}

/// The web page of the drawing (`--out x.html`): every page that is not a background, or the one `--page N` counts, as `file.export` writes it (`diacraft_engine::webpage`, which both
/// call), written whole or not at all. The line is `file.export`'s answer for a web page: `{out, format, bytes, pages, links, data_rows, data_rows_left_out, documentation_plain,
/// links_dropped, skipped}`.
fn make_web_page(args: &ExportArgs, doc: &diacraft_doc::Document) -> Result<Value, Failure> {
    let text = if args.outlines { TextMode::AsOutlines } else { TextMode::AsText };
    let one = the_one_page(args, doc)?;
    let pick = one.as_ref().map_or(Pick::All, |id| Pick::Only(id));
    let chosen = webpage::pick_pages(doc, pick).map_err(said)?;
    let first = chosen.first().map(|(_, name)| name.as_str()).unwrap_or_default();
    let title = webpage::default_title(Some(Path::new(&args.file)), doc, first);
    // The faces `main` read once for the run, as the pictures draw in them.
    let mut renderer = Renderer::with_shared_fonts(diacraft_engine::measure::renderer_fonts());
    renderer.set_parallel(Parallel::with_threads(default_threads()));
    let made =
        webpage::make(doc, &mut renderer, &Request { pick, title: &title, details: true, text, max_time: webpage::MAX_EXPORT_TIME }).map_err(said)?;
    diacraft_engine::prefs::written(atomic_write(Path::new(&args.out), &made.bytes))
        .map_err(|e| Failure::Message(format!("cannot write the file: {}", describe(&e))))?;
    let pages: Vec<Value> = made.pages.iter().map(|(id, name)| json!({"id": id, "name": shown(name, MOST_SHOWN)})).collect();
    let skipped: Vec<Value> =
        made.skipped.iter().map(|s| json!({"kind": format!("{:?}", s.kind), "count": s.count, "first": shown(&s.first, MOST_SHOWN)})).collect();
    Ok(json!({
        "out": args.out,
        "format": "html",
        "bytes": made.bytes.len(),
        "pages": pages,
        "links": {"written": made.links_written, "refused": made.links_refused},
        "data_rows": made.data_rows,
        "data_rows_left_out": made.data_rows_left_out,
        "documentation_plain": made.documentation_plain,
        "links_dropped": made.links_dropped,
        "skipped": skipped,
    }))
}

/// The presentation of the drawing (`--out x.pptx`): a slide for each page that is not a background, or for the one `--page N` counts, as `file.export` writes it
/// (`diacraft_engine::presentation`, which both call), written whole or not at all. The line is `file.export`'s answer.
fn make_presentation(args: &ExportArgs, doc: &diacraft_doc::Document) -> Result<Value, Failure> {
    let one = the_one_page(args, doc)?;
    let mut renderer = Renderer::with_shared_fonts(diacraft_engine::measure::renderer_fonts());
    renderer.set_parallel(Parallel::with_threads(default_threads()));
    // The clock of a session, which `SOURCE_DATE_EPOCH` sets as it does for a save.
    let request = presentation::Request {
        pick: one.as_ref().map_or(Pick::All, |id| Pick::Only(id)),
        at: crate::new_session().now(),
        max_time: webpage::MAX_EXPORT_TIME,
    };
    let made = presentation::make(doc, &mut renderer, &request).map_err(said)?;
    diacraft_engine::prefs::written(atomic_write(Path::new(&args.out), &made.bytes))
        .map_err(|e| Failure::Message(format!("cannot write the file: {}", describe(&e))))?;
    Ok(made.answer(&args.out))
}

/// The `ID` of the page `--page N` counts, when it was given.
fn the_one_page(args: &ExportArgs, doc: &diacraft_doc::Document) -> Result<Option<[u32; 1]>, Failure> {
    let Some(number) = args.page else { return Ok(None) };
    let page = doc.page_numbered(number).ok_or_else(|| no_such_page(doc.pages.len(), number))?;
    Ok(Some([page.id]))
}

/// What the engine says of an export it did not make.
fn said(failure: Failure_) -> Failure {
    match failure {
        Failure_::Bad(msg) | Failure_::Failed(msg) => Failure::Message(shown(&msg, MOST_SHOWN)),
        Failure_::Bug(msg) => Failure::Message(format!("{} (please report this bug)", shown(&msg, MOST_SHOWN))),
    }
}

/// `out` must not be the drawing `file` that was read. An import opens as a new drawing with no path, so the engine cannot tell its file from another.
pub(crate) fn refuse_the_drawing_itself(file: &str, out: &str) -> Result<(), Failure> {
    refuse_the_same_file(file, out, "--out is the drawing itself: it would be written over")
}

/// `out` must not be the file `file`, with `words` saying why: writing over it would replace the file that was read with a picture of itself, or with a copy of itself that nothing
/// asked for. The two are the same when they are one file by their real paths, so a link to the file, and another spelling of its path, are caught. (A second name for the one file
/// that is no link, a hard link, is not the same path: a write goes to a new file beside the target and is renamed over it, which replaces that name and not the file.)
pub(crate) fn refuse_the_same_file(file: &str, out: &str, words: &str) -> Result<(), Failure> {
    let same = file == out || matches!((std::fs::canonicalize(file), std::fs::canonicalize(out)), (Ok(a), Ok(b)) if a == b);
    if same { Err(Failure::Message(words.to_owned())) } else { Ok(()) }
}

/// What the system said, as words: its kind, and not its text, which carries the path.
pub(crate) fn describe(error: &std::io::Error) -> &'static str {
    match error.kind() {
        std::io::ErrorKind::NotFound => "a folder in the path is not there",
        std::io::ErrorKind::PermissionDenied => "permission was refused",
        std::io::ErrorKind::IsADirectory => "the path is a folder",
        std::io::ErrorKind::StorageFull => "the disk is full",
        _ => "the system refused",
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft-cli/src/export/tests.rs"]
mod tests;
