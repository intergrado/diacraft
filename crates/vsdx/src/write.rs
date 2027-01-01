//! Saving a document to a package: [`write()`] takes the document and, for one read from a file, the bytes of that file ([`OriginalBytes`]).
//!
//! A save into a file never rewrites the whole document from the model. Each part is the file's bytes, those bytes with the
//! shapes that changed written among them (a page or a master, R42, `trees/splice.rs`), the file's tree patched at the edited nodes (`trees/patch.rs`), or
//! regenerated from the file's rows (the content types and the relationships parts, `trees/types.rs` and `trees/parts.rs`): the lowest of those levels
//! that works. A new drawing takes the same path from the package
//! of no page that `from_model/skeleton.rs` makes. A model that holds anything of a VSDX package has no file to splice into and is written from the
//! model alone (`from_model/held.rs`). Every save is read back by this crate's reader before it is returned ([`write()`] says what else a save does).
//!
//! Its rules
//! are in `/`.

mod beside_pages;
mod check_room;
mod foreign;
mod from_model;
mod macro_project;
mod master_numbers;
mod moved;
mod name_walk;
mod part_size;
mod person;
mod plan;
mod run_numbers;
mod saved_forms;
mod style_form;
mod trees;
mod written;

pub use from_model::picture_shown::attrs_of as picture_attributes_as_saved;
pub use from_model::skeleton::new_windows_part;
pub use master_numbers::numbered_as_saved;
pub use moved::{Moved, moved_shapes};
pub use part_size::{ContentSize, allowance, content_sizes, largest_part};
pub use person::Say;
pub use saved_forms::as_saved_alone;
pub use written::Written;

use std::fmt;
pub(crate) use style_form::is_ours;

use diacraft_doc::Document;
use diacraft_doc::lang::Tag;

use self::check_room::beside_the_copy;
use self::from_model::{held, root, skeleton};
use self::macro_project::MacroProject;
use self::name_walk::NameWalk;
use self::run_numbers::RunNumbers;

pub(crate) use self::trees::build::connect_el;
use self::trees::build::within;
pub(crate) use self::trees::date_formulas::is_written_formula;
pub(crate) use self::trees::parts::{CT_RELS, CT_XML, parts_led_to, relative_target};
use self::trees::parts::{Tree, rels_name};
pub(crate) use self::trees::silent_rows::as_the_file_holds;
use crate::VsdxError;
use crate::read::unheld::part_label;
use crate::report::{Kind, Variant};
pub(super) use plan::read_back_failed;
use plan::{CT_MASTER, CT_MASTERS, CT_OCTET, CT_PAGE, MACRO_NAMES_SHOWN, Plan, R, VBA_PROJECT, masters_used, run};

/// The file a document was read from, for a save that keeps what the model does not hold.
#[derive(Clone, Copy)]
pub struct OriginalBytes<'a> {
    /// The bytes of the file as they were read.
    pub bytes: &'a [u8],
    /// The document as the reader made it from `bytes`, when the caller has it: the model the edits are compared with. Without it the save
    /// reads `bytes` again.
    pub baseline: Option<&'a Document>,
}

/// What a save may be asked.
#[derive(Clone, Debug, Default)]
pub struct WriteOptions {
    /// The variant to write: `None` keeps the original's, and a new drawing is a `.vsdx`. A Save As to another type rewrites the
    /// document part's `Override` and keeps every other part. A stencil written as a drawing or a template gets an empty page part for each page
    /// row that had none; a drawing or a template written as a stencil keeps its pages, and a warning says so.
    pub variant: Option<Variant>,
    /// Seconds since 1970-01-01 UTC, for `modified` when there are edits and for `created` and `modified` of a new drawing. The writer has no
    /// clock: the caller gives the time (so that a save in a test is the same bytes, and a web build has nothing to panic on). `None` leaves
    /// the times as they are.
    pub now: Option<i64>,
    /// Ask the reference app to recalculate the whole document when it opens: for a caller that changed geometry and did not recompute what
    /// depends on it. Added once, found by name first.
    pub recalc_document: bool,
    /// The caller's choice to leave the macro project out when the type written cannot hold one: without it, a package with a VBA
    /// project saved to `.vsdx`, `.vssx` or `.vstx` is [`WriteError::MacroProject`] and nothing is written. With it, the project, its
    /// signature parts and their relationships and types are taken out, and a warning says so in words. It does nothing when the type written
    /// allows macros or the package has no project.
    pub drop_macros: bool,
    /// The file is the source of a **new document**, a copy made from a template and not the template itself: `modified` of
    /// `docProps/core.xml` is set to `now` and `created` to the drawing's own creation date, or `now` when it has none (a splice takes the
    /// file's own date for the template's; both times are the template's otherwise), and every other property stays.
    pub new_copy: bool,
    /// **The content of the drawing is as it was when it was read** (the content stamp of the native format): a save from the model alone has no file to
    /// compare with, so the caller says whether the model is the one it read. With `true` the writer keeps the bookkeeping as the file had it: the thumbnail and its
    /// relationship, `Application` of `docProps/app.xml`, and `modified` of `docProps/core.xml`. With `false` (the default) it writes the bookkeeping of an edited save: the
    /// thumbnail part and its relationship are left out (the `Default` row for its extension stays), `Application` is `DiaCraft`, and `modified` is the save's `now`. **Only the
    /// model writer reads it**: a save into a file (`original` given) judges for itself, by comparing the model with the file's.
    pub content_unchanged: bool,
    /// **A Save with no edit since the caller last wrote this very file** (an unedited Save after a Save As is no edit and writes the same bytes). A save into a file
    /// (`original` given) that finds no edit then leaves `Application` of `docProps/app.xml` as the file has it, where every other save names DiaCraft there: a
    /// file the model writer wrote with the bookkeeping it read (`content_unchanged`, the unedited visit) names the program it was read from, and the Save after it
    /// named DiaCraft, other bytes with no edit. The caller gives `false` for a file it read from the disk, which is saved as before; an edit is stamped as before. The model writer does not read it.
    pub resave_unedited: bool,
    /// **A Save As**: the file is given the save's time as `modified` even when nothing was edited, and every other part is as an
    /// unedited visit writes it. A Save into the drawing's own file with no edit writes nothing new, so the caller gives `false` there.
    pub save_as: bool,
    /// **The most bytes of model that the check of the file may hold beside the drawing**: the check reads the file with the drawing's own shapes in the place of the equal ones, a page at a time,
    /// and what a page says otherwise is held besides. A file that would hold more is not kept ([`WriteError::is_for_the_check`]). `None` is no limit.
    pub check_room: Option<u64>,
    /// The bytes of the file made that the caller has counted before it gave [`WriteOptions::check_room`]: what the file has beyond them is taken from that room.
    pub counted_file: u64,
    /// The language a drawing that states none is taken to be in: the one the caller gives a new drawing. `None` is `en-US`. **Only the model writer reads it**.
    pub language: Option<Tag>,
}

/// What a save wrote into the file of the data of the other format that a VSDX file has no place for (`carry.rs`): how many items of DiaCraft's solution part and parts of DiaCraft's own, and whether a macro
/// project or embedded objects of the other format are among the parts. The classes of the data are the engine's to say (it knows the model); this says that something rides, and that macros and objects do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Carried {
    /// The items written, one for the document's data and one for each page, master, style and shape that holds some.
    pub items: usize,
    /// The parts of DiaCraft's own (`/diacraft/blob<n>.<ext>`): the bytes of the other format's parts and pictures.
    pub parts: usize,
    /// A macro project of the other format rides.
    pub macros: bool,
    /// Embedded objects of the other format ride.
    pub objects: bool,
}

/// Why a document could not be written. A message holds words, numbers and part names, never the content of the document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriteError {
    /// The original bytes could not be read again.
    Original(VsdxError),
    /// The container refused: a name, a type, a size (it holds no package past 4 GiB or 65,535 parts).
    Package(diacraft_opc::WriteError),
    /// A tree that XML cannot hold: a character, a name.
    Xml { part: String, error: diacraft_opc::xml::XmlWriteError },
    /// An edit to something the model keeps and the writer does not write yet. Nothing was written: the model and the file would otherwise
    /// disagree after a save that said it worked.
    Unsupported(&'static str),
    /// The original is not the file the model was read from. Nothing was written.
    Mismatch(&'static str),
    /// A cap of the model passed.
    Limit(&'static str),
    /// A package with a VBA project, to a type that cannot hold one.
    MacroProject,
    /// A part of the other format's data that cannot ride in the file: its name is not one a package can hold, or it is past the cap of a part. Nothing was written.
    Carried { part: String, why: &'static str },
    /// The bytes written do not read back.
    SelfCheck(String),
    /// A worker thread of the save stopped while it made a part of the file (a bug, which the save reports and does not abort for). Nothing was written.
    Worker(&'static str),
    /// The drawing holds data sets of its own and the file holds a data list DiaCraft could not read, which writing them into it would hide. Nothing was written.
    UnreadData,
}

// ------------------------------------------------------------------------------------------------------------------------ the plan

impl WriteError {
    /// A word for a harness to compare.
    pub fn class(&self) -> &'static str {
        match self {
            WriteError::Original(e) => e.class(),
            WriteError::Package(e) => e.class(),
            WriteError::Xml { .. } => "xml_not_writable",
            WriteError::Unsupported(_) => "write_unsupported",
            WriteError::Mismatch(_) => "write_mismatch",
            WriteError::Limit(_) => "write_limit",
            WriteError::MacroProject => "macro_project_dropped",
            WriteError::Carried { .. } => "carried_part_refused",
            WriteError::SelfCheck(_) => "write_self_check",
            WriteError::Worker(_) => "write_worker",
            WriteError::UnreadData => "write_unread_data",
        }
    }

    /// The kind of this refusal's cause, as a person meets it; `None` for the two whose own words say what to do.
    pub fn say(&self) -> Option<Say> {
        Some(match self {
            WriteError::MacroProject | WriteError::UnreadData => return None,
            WriteError::Unsupported(what) => Say::of_change(what).unwrap_or(Say::Cell),
            WriteError::Xml { error: diacraft_opc::xml::XmlWriteError::NotXmlChar { .. }, .. } => Say::Character,
            WriteError::Xml { .. } | WriteError::Mismatch(_) | WriteError::Worker(_) | WriteError::SelfCheck(_) => Say::Own,
            WriteError::Limit(_) if self.is_for_the_check() => Say::Memory,
            WriteError::Limit(what) => Say::of_limit(what),
            WriteError::Carried { .. } => Say::Carried,
            WriteError::Package(e) => Say::of_package(e),
            WriteError::Original(e) => Say::of_original(e),
        })
    }

    /// What a person is told of this refusal: the words of its kind, or the refusal's own words for the two that have none. No full stop at the end.
    /// The technical sentence is what [`Display`](fmt::Display) writes, for a log.
    pub fn for_a_person(&self) -> String {
        self.say().map_or_else(|| self.to_string(), |say| say.words().to_owned())
    }
}

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WriteError::Original(e) => write!(f, "the file this drawing was opened from cannot be read again: {e}"),
            WriteError::Package(e) => write!(f, "the file cannot be made: {e}"),
            // A part name can hold a person's words: only a name that is package structure is shown (`part_label`).
            WriteError::Xml { part, error } => write!(f, "{} cannot be written: {error}", part_label("a part", part)),
            WriteError::Unsupported(what) => write!(f, "saving does not yet write this change: {why}", why = what),
            WriteError::Mismatch(what) => write!(f, "the file on record is not the one this drawing was opened from: {why}", why = what),
            WriteError::Limit(what) => write!(f, "the drawing is past a limit: {why}", why = what),
            WriteError::MacroProject => {
                write!(
                    f,
                    "this file holds a macro project, which a file of the type chosen cannot hold; save it as a type that allows macros (.vsdm, .vssm or .vstm) to keep it, or choose to leave the macros out of the new file"
                )
            }
            WriteError::Carried { part, why } => {
                // The name of an entry of the other format is a person's, as any file name is: it is shown when it holds nothing but letters, digits, spaces and `/ . _ -`, and is short.
                let plain = !part.is_empty()
                    && part.len() <= 80
                    && part.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'.' | b'_' | b'-' | b' '));
                if plain {
                    write!(f, "the part {part} of the data DiaCraft carries from another format cannot be written into the file: {why}")
                } else {
                    write!(f, "a part of the data DiaCraft carries from another format cannot be written into the file: {why}")
                }
            }
            WriteError::SelfCheck(why) => write!(f, "the file just made does not read back, so it was not kept: {why}"),
            WriteError::Worker(what) => write!(f, "a worker thread of the save stopped while it {what}, so nothing was saved"),
            WriteError::UnreadData => write!(
                f,
                "this drawing's own data sets could not be read; saving a new one would hide them: save as a new file or remove the new data set"
            ),
        }
    }
}

impl std::error::Error for WriteError {}

/// Writes `doc` as a package, with default options.
///
/// **A save is checked before it is returned.** The bytes are read again with this crate's own reader; a package that does not read is
/// [`WriteError::SelfCheck`] and the caller never sees it, so the file it was going to replace is not replaced by a damaged one. The document
/// that reading gives is what the file holds, and the baseline for the next save ([`Written::document`]).
///
/// **What a save does beyond the model**, our choices where no spec row settles them: `Application` of `docProps/app.xml` is `DiaCraft`;
/// the thumbnail is removed when there are edits; `modified` is set when there are edits
/// and a time is given; the page names in `app.xml` follow the pages; `RecalcDocument` is added on request.
/// A property part that is not usable XML is kept as it was, and the save says so: the reader opens such a file,
/// so the save must not refuse it. A save into a file writes a change to the document properties and to the unknown elements of the document.
pub fn write(doc: &Document, original: Option<&OriginalBytes<'_>>) -> Result<Vec<u8>, WriteError> {
    write_with(doc, original, &WriteOptions::default()).map(|w| w.bytes)
}

/// [`write()`] with options, and the report of what was done. One thread: see [`write_with_threads`].
///
/// **The entries are in a defined order**, so that one model saved twice is the same bytes, in one process or in two: the content types stream
/// first and the package relationships second, then the parts the source package had, in the order of its central
/// directory, then the parts the save made, in the order the writer makes them, then the relationships parts it made, by the place of the part
/// each belongs to. [`Written::rewritten`], [`Written::added`] and [`Written::removed`] are in the same orders. Nothing in the writer takes its
/// order from a hash map.
pub fn write_with(doc: &Document, original: Option<&OriginalBytes<'_>>, options: &WriteOptions) -> Result<Written, WriteError> {
    write_with_threads(doc, original, options, 1)
}

/// [`write_with`] **on up to `threads` threads**: the parts of the pages and masters that an edit touched are patched on workers, one part to a thread and no more at once than the
/// memory of their trees allows, and the parts of the package are compressed on workers (`diacraft_opc::PackageWriter::add_all`); the results are put back in the order the parts have. **The bytes
/// are the bytes of one thread, at any number of threads**, and so is every error, which is the first of the sequence. 1 is the single-threaded path, which makes no thread.
pub fn write_with_threads(
    doc: &Document,
    original: Option<&OriginalBytes<'_>>,
    options: &WriteOptions,
    threads: usize,
) -> Result<Written, WriteError> {
    // **No master shape has a number that the program that opens the file leaves out** (`master_numbers.rs`): every way of writing is given the drawing so numbered.
    // **No text has runs that the program numbers otherwise** (`run_numbers.rs`), for as long as the file can take the rows that this needs.
    master_numbers::saved(doc, |given| {
        run_numbers::saved(|numbers| match original {
            Some(file) => run(given, file, options, numbers, false, threads),
            None => write_new(given, options, numbers, threads),
        })
    })
}

/// **The unchanged drawing of another program keeps what its file had**: a file made whole from it is given nothing of what DiaCraft's own drawings state. The size of that file is
/// counted by the same question (`part_size.rs`).
fn keeps_what_it_had(doc: &Document, content_unchanged: bool) -> bool {
    content_unchanged && !diacraft_doc::units_are_ours_to_state(doc)
}

/// A drawing with no file to splice into: a drawing never saved, and a model written from the model alone. **The pages index is made from the model, with the background pages first** (in each of the 70 files of the corpus that hold both kinds, every background page comes before every foreground one):
/// a page keeps its `ID`, its name, its
/// `BackPage` and what it holds, and the pages of each kind keep the order the model has. The drawing handed back is what the file reads as, in that order. A file that is saved into
/// keeps the order it has (the splice changes only what an edit changed), so this is for the writers that make the index.
fn write_new(doc: &Document, options: &WriteOptions, numbers: &RunNumbers, threads: usize) -> R<Written> {
    // **A language cell is written as the files hold one** (`plain_languages.rs`): the tag alone, where the drawing holds a string formula for it. A model has no file to compare
    // with, so every cell is looked at; the engine asks for the same drawing before it writes one from the model, and the check after the save finds the file as it was written.
    let given = doc;
    // Not in the unchanged drawing of another program, which keeps what its file had.
    let keeps_cells = keeps_what_it_had(doc, options.content_unchanged);
    // **The styles have the numbers that belong to their names** (`style_form.rs`), and a drawing with a theme the ones that stand beside *Theme*.
    let stencil = options.variant.is_some_and(|variant| variant.kind == Kind::Stencil);
    let styled = if keeps_cells { None } else { style_form::for_a_new_file(doc, stencil) };
    let doc = styled.as_ref().unwrap_or(doc);
    // **The cells that another program needs** (`pages::for_other_programs`) are part of the drawing that the check after the save compares the file with.
    let (added, added_cells) = if keeps_cells { Default::default() } else { crate::pages::for_other_programs(doc, None) };
    let doc = added.as_ref().unwrap_or(doc);
    let plain = crate::pages::plain_languages::plain_languages(doc, None);
    let doc = plain.as_ref().unwrap_or(doc);
    // **The text of a `User` or `Field` row says `STR`** (`string_units.rs`): the `Value` of every such row that holds a text is given the unit, whatever made it (the text of an `.odg`
    // drawing's rows says none), **in a drawing whose units are DiaCraft's to state**: one that came from no VSDX package or from one that names DiaCraft. The
    // cells of the package of another program are written as they were read. The engine asks for the same drawing before it writes one from the model.
    let strung = crate::read::string_units::string_units(doc);
    let doc = strung.as_ref().map_or(doc, |fitted| &fitted.doc);
    // **A formula is written as every program reads it** (`common_form.rs`): the own sheet of another page in full, `Pages[Plan]!ThePage!PageWidth`, its name without quotes, plain blanks.
    let common = crate::pages::common_form::in_common_form(doc, options);
    let doc = common.as_ref().unwrap_or(doc);
    let ordered = doc.pages_background_first();
    // With the pages put in order the file is not what the drawing was read as, so the bookkeeping of an unedited visit (the thumbnail, the program's name) is not kept.
    let edited_options;
    let (doc, options) = match &ordered {
        Some(in_order) => {
            edited_options = WriteOptions { content_unchanged: false, ..options.clone() };
            (in_order, &edited_options)
        }
        None => (doc, options),
    };
    // **The runs of each text have the numbers that the program gives them** (`text_runs.rs`): before the root is given its face and its language, which are the file's and no run's. Not in the unchanged
    // drawing of another program, which keeps what its file had, here and below.
    let keeps_cells = keeps_what_it_had(doc, options.content_unchanged);
    let numbered = (!keeps_cells).then(|| numbers.fit(doc, None, options.language.as_ref())).flatten();
    let doc = numbered.as_ref().unwrap_or(doc);
    // **The root style states what the program assumes**: a model that came from no VSDX file is written with the cells of its style 0 that a reader would take as another value
    // than the assumed one, and a drawing of DiaCraft's own with the face and language cells. The model handed back keeps the root the caller had ([`root::stated`]).
    let stated = root::stated(doc, options.language.as_ref());
    let to_write = stated.as_ref().map_or(doc, |s| &s.doc);
    // **The rows of letters are the ones the words use** (`text_rows.rs`), **a text block is whole** (`text_blocks.rs`) **and a grouped instance holds its local pin** (`member_pins.rs`).
    let fitted = (!keeps_cells).then(|| crate::pages::fit_for_readers(to_write, None)).flatten();
    let to_write = fitted.as_ref().unwrap_or(to_write);
    let options = &beside_the_copy(options, given, to_write)?;
    // A model that holds anything of a VSDX package is written from the model alone (`held.rs`); a drawing made new is the skeleton, patched.
    let mut written = if held::wanted(to_write) {
        held::write(to_write, options)?
    } else {
        // **The page names are the ones the program that opens the file keeps** (`page_names.rs`), before the skeleton is made: its list of page names in the properties is made from
        // the drawing it is given. `run` finds nothing more to rename in what it is handed.
        let kept = crate::pages::names::keep_page_names(to_write, None);
        let to_make = kept.as_ref().map_or(to_write, |k| &k.doc);
        let skeleton = skeleton::build(to_make, options)?;
        let mut made = run(to_make, &OriginalBytes { bytes: &skeleton, baseline: None }, options, numbers, true, threads)?;
        if let Some(words) = kept.as_ref().filter(|k| !k.renamed.is_empty()).map(crate::pages::names::KeptNames::words) {
            made.warnings.insert(0, words);
        }
        made
    };
    if let Some(stated) = &stated {
        stated.give_back(&mut written.document);
    }
    // The caller's check of the file compares it with the drawing as numbered: a file made from the model alone gave it no further form that the caller did not ask for itself.
    if written.as_written.is_none() {
        // (The drawing with its runs numbered has the cells added, too, and that one the numbers of its styles.)
        written.as_written = numbered.or(added).or(styled);
    }
    written.added_cells = added_cells;
    Ok(written)
}

// ------------------------------------------------------------------------------------------------------------------------ helpers

#[cfg(test)]
#[path = "../../../unit-tests/crates/vsdx/src/write/page_order_words.rs"]
mod page_order_words;

#[cfg(test)]
#[path = "../../../unit-tests/crates/vsdx/src/write/read_back_words.rs"]
mod read_back_words;
