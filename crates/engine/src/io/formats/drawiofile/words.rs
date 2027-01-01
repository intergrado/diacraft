//! What an import tells the person, in words: [`Imported`] is what the open of a draw.io file did beside the drawing, [`words`] is the card's
//! sentences, one for each class that applies, with its count, and [`Imported::to_json`] and [`Imported::from_json`] are the result's `imported` field, which the window reads
//! and words with [`words`] (it keeps no copy of the sentences, as `across::words` is for the save note).
//!
//! **The order** is M-WARN's (the classes of the mapping first, then the classes this feature adds, then the file's own warnings of R40), then the
//! connectors the engine routed and those it could not. **A class this table has no sentence for is still said**, in a sentence of its own that gives the count and the class, so that
//! no class the reader counts is dropped without a word (a test reads the reader's source for every class it declares and holds each to a sentence here).
//!
//! **No sentence names the file's format**: the first names the file the person opened, as they know it, and the rest say what was left out, drawn plainly or not understood. The names
//! in brackets are the file's own (a shape's name, a style key), escaped and cut by the reader and cut again here.

pub use crate::import::{CASES_KEPT, Imported, MAX_NOTES, MOST_LIBRARIES, Note, what_changed, words};

use diacraft_mxfile::Report;
use diacraft_sort::SharedSort as _;

use super::finish::Finished;
use crate::import::{SentenceParts, of_count};
use crate::shown;
use crate::{counted, said};

/// The class of the stand-ins, whose sentence names their libraries.
const STAND_INS: &str = "drawio_shape_approximated";
const NAME_CHARS: usize = 64;
const CASE_CHARS: usize = 120;
const CLASS_CHARS: usize = 64;

/// The sentence of a file with no page, which no count changes.
const NO_PAGES: &str = said!("The file holds no page, so the drawing is one empty page");

/// The sentences, in M-WARN's order. Each ends with no full stop: [`sentence`] adds the names, then it.
const SAYS: &[Say] = &[
    // The mapping's (M-WARN).
    say(
        "drawio_library_shape_drawn",
        counted!(
            "{n} shape from draw.io's shape libraries is drawn with DiaCraft's shapes of the same kind",
            "{n} shapes from draw.io's shape libraries are drawn with DiaCraft's shapes of the same kind"
        ),
    ),
    say(
        STAND_INS,
        counted!(
            "{n} shape from shape libraries DiaCraft does not draw is shown as rectangles",
            "{n} shapes from shape libraries DiaCraft does not draw are shown as rectangles"
        ),
    ),
    say_named(
        "drawio_style_keys_ignored",
        counted!("{n} style setting that DiaCraft does not use was ignored", "{n} style settings that DiaCraft does not use were ignored"),
    ),
    say(
        "drawio_page_colour_dropped",
        counted!(
            "{n} page color is dropped, because the page already has a background page or no page can be added for it",
            "{n} page colors are dropped, because the page already has a background page or no page can be added for it"
        ),
    ),
    say(
        "drawio_stencil_style_dropped",
        counted!(
            "{n} shape drawn from a stencil of the file loses the colors, line styles, text and pictures the stencil sets inside",
            "{n} shapes drawn from a stencil of the file lose the colors, line styles, text and pictures the stencil sets inside"
        ),
    ),
    say(
        "drawio_stencil_overlap",
        counted!(
            "{n} shape drawn from a stencil of the file has gaps where its filled parts lie partly over one another",
            "{n} shapes drawn from a stencil of the file have gaps where its filled parts lie partly over one another"
        ),
    ),
    say(
        "drawio_swimlane_fill_dropped",
        counted!(
            "{n} swimlane or frame had a body color of its own, which is not kept",
            "{n} swimlanes or frames had a body color of their own, which is not kept"
        ),
    ),
    say(
        "drawio_lifeline_stem_plain",
        counted!(
            "The line below the head of {n} UML lifeline is drawn solid and in the color of the head, not as the file has it",
            "The line below the head of {n} UML lifelines is drawn solid and in the color of the head, not as the file has it"
        ),
    ),
    say(
        "drawio_effect_dropped",
        counted!("{n} hand-drawn, glass or comic look is drawn plain", "{n} hand-drawn, glass or comic looks are drawn plain"),
    ),
    say(
        "drawio_picture_not_embedded",
        counted!(
            "{n} picture named by a web address is not shown; each address is kept as the shape's link",
            "{n} pictures named by a web address are not shown; each address is kept as the shape's link"
        ),
    ),
    say(
        "drawio_end_unresolved",
        counted!(
            "{n} connector end named no shape that the page holds and is left free",
            "{n} connector ends named no shape that the page holds and are left free"
        ),
    ),
    say("drawio_container_expanded", counted!("{n} collapsed container is shown open", "{n} collapsed containers are shown open")),
    say(
        "drawio_too_many_properties",
        counted!(
            "{n} data item past the most a shape or a drawing holds was left out",
            "{n} data items past the most a shape or a drawing holds were left out"
        ),
    ),
    say(
        "drawio_page_data_dropped",
        counted!(
            "{n} data item of a page that the file keeps for its own use (its animation, style rules and data sources) is left out",
            "{n} data items of a page that the file keeps for its own use (its animation, style rules and data sources) are left out"
        ),
    ),
    say(
        "drawio_placeholder_frozen",
        counted!(
            "{n} label with placeholders that is copied into the text, so that they no longer follow what they name, or left as written (a date or a time, a name the file does not have, or more placeholders than DiaCraft replaces in one label)",
            "{n} labels with placeholders that are copied into the text, so that they no longer follow what they name, or left as written (a date or a time, a name the file does not have, or more placeholders than DiaCraft replaces in one label)"
        ),
    ),
    say(
        "drawio_link_dropped",
        counted!(
            "{n} link with an address DiaCraft does not keep (it keeps web, mail and page links) is left out",
            "{n} links with an address DiaCraft does not keep (it keeps web, mail and page links) are left out"
        ),
    ),
    say(
        "drawio_label_content_dropped",
        counted!(
            "{n} part of labels that DiaCraft does not show (pictures, frames, scripts) is left out",
            "{n} parts of labels that DiaCraft does not show (pictures, frames, scripts) are left out"
        ),
    ),
    say("drawio_label_too_long", counted!("{n} label longer than a mebibyte was cut", "{n} labels longer than a mebibyte were cut")),
    say(
        "drawio_label_format_dropped",
        counted!(
            "{n} label with more kinds of lettering than a shape's text holds, so that the text past them has the lettering of the text before",
            "{n} labels with more kinds of lettering than a shape's text holds, so that the text past them has the lettering of the text before"
        ),
    ),
    say(
        "drawio_math_shown_as_text",
        counted!("{n} label holds mathematics, which is shown as text", "{n} labels hold mathematics, which is shown as text"),
    ),
    say(
        "drawio_style_bad_value",
        counted!("{n} style value could not be read, and the usual value is used", "{n} style values could not be read, and the usual value is used"),
    ),
    say(
        "drawio_params_not_kept",
        counted!(
            "{n} shape keeps only part of the settings of its library shape",
            "{n} shapes keep only part of the settings of their library shape"
        ),
    ),
    say(
        "drawio_label_not_kept",
        counted!(
            "{n} label is too large to be kept as the file has it. Saving the drawing writes it anew",
            "{n} labels are too large to be kept as the file has them. Saving the drawing writes them anew"
        ),
    ),
    // The classes this feature adds.
    say(
        "drawio_arrow_approximated",
        counted!(
            "{n} line end has no exact mark in DiaCraft and is drawn as the nearest one",
            "{n} line ends have no exact mark in DiaCraft and are drawn as the nearest one"
        ),
    ),
    say(
        "drawio_jump_approximated",
        counted!(
            "{n} line jump is drawn in another form or size than in the file",
            "{n} line jumps are drawn in another form or size than in the file"
        ),
    ),
    say(
        "drawio_label_not_tied",
        counted!(
            "{n} connector label past the most DiaCraft ties to a connector is placed at its place in the file and does not follow the connector",
            "{n} connector labels past the most DiaCraft ties to a connector are placed at their place in the file and do not follow the connector"
        ),
    ),
    say(
        "drawio_too_many_connections",
        counted!(
            "{n} connector end on a shape that holds as many connection points as a shape may hold is glued to the whole shape instead",
            "{n} connector ends on a shape that holds as many connection points as a shape may hold are glued to the whole shape instead"
        ),
    ),
    say(
        "drawio_picture_too_large",
        counted!("{n} picture too large to keep is shown as a placeholder", "{n} pictures too large to keep are shown as a placeholder"),
    ),
    say(
        "drawio_picture_unreadable",
        counted!("{n} picture that could not be read is shown as a placeholder", "{n} pictures that could not be read are shown as a placeholder"),
    ),
    say("drawio_page_picture_dropped", counted!("{n} background picture of a page is not kept", "{n} background pictures of a page are not kept")),
    say(
        "drawio_background_link_dropped",
        counted!(
            "{n} page named a background page that is not there, or one that loops back, and has none",
            "{n} pages named a background page that is not there, or one that loops back, and have none"
        ),
    ),
    say(
        "drawio_stencil_too_large",
        counted!(
            "{n} shape with a stencil too large to read is drawn as a rectangle",
            "{n} shapes with a stencil too large to read are drawn as a rectangle"
        ),
    ),
    say(
        "drawio_values_not_worked_out",
        counted!(
            "The values of {n} page were not all worked out, because the drawing is very large: they are as the file gives them",
            "The values of {n} pages were not all worked out, because the drawing is very large: they are as the file gives them"
        ),
    ),
    // The file's own.
    say("drawio_no_pages", (NO_PAGES, NO_PAGES)),
    say(
        "drawio_unknown_element",
        counted!(
            "{n} element of the file that DiaCraft does not know was skipped",
            "{n} elements of the file that DiaCraft does not know were skipped"
        ),
    ),
    say(
        "drawio_duplicate_page_id",
        counted!(
            "{n} page repeats the id of an earlier page: what points to that id goes to the first",
            "{n} pages repeat the id of an earlier page: what points to that id goes to the first"
        ),
    ),
    say(
        "drawio_page_text_and_model",
        counted!("{n} page held both text and a drawing: the text is read", "{n} pages held both text and a drawing: the text is read"),
    ),
    say(
        "drawio_page_unreadable",
        counted!(
            "{n} page held no drawing that DiaCraft could find and is empty",
            "{n} pages held no drawing that DiaCraft could find and are empty"
        ),
    ),
    say(
        "drawio_page_not_uri_encoded",
        counted!(
            "{n} compressed page was stored in an unusual form and read all the same",
            "{n} compressed pages were stored in an unusual form and read all the same"
        ),
    ),
    say(
        "drawio_page_zlib_wrapped",
        counted!(
            "{n} compressed page was stored in an unusual form and read all the same",
            "{n} compressed pages were stored in an unusual form and read all the same"
        ),
    ),
    say(
        "drawio_page_undecodable",
        counted!("{n} compressed page could not be decoded and is empty", "{n} compressed pages could not be decoded and are empty"),
    ),
    say(
        "drawio_bad_number",
        counted!(
            "In {n} page, a value that is no number, or is too large, was repaired",
            "In {n} pages, a value that is no number, or is too large, was repaired"
        ),
    ),
    say(
        "drawio_wrapper_inner_id",
        counted!(
            "{n} cell had an id on a wrapper and on the cell inside it: the wrapper's is used",
            "{n} cells had an id on a wrapper and on the cell inside it: the wrapper's is used"
        ),
    ),
    say(
        "drawio_parent_missing",
        counted!(
            "{n} cell named a parent that the page does not have and was moved to the first layer",
            "{n} cells named a parent that the page does not have and were moved to the first layer"
        ),
    ),
    say("drawio_cell_dropped", counted!("{n} cell that no layer holds was left out", "{n} cells that no layer holds were left out")),
    say(
        "drawio_parent_cycle",
        counted!("{n} cell in a loop of parents was moved to the first layer", "{n} cells in a loop of parents were moved to the first layer"),
    ),
    say(
        "drawio_duplicate_id",
        counted!(
            "{n} cell repeated the id of an earlier cell and was given a new one",
            "{n} cells repeated the id of an earlier cell and were given a new one"
        ),
    ),
    say(
        "drawio_cell_vertex_and_edge",
        counted!(
            "{n} cell marked as both a shape and a connector is read as a connector",
            "{n} cells marked as both a shape and a connector are read as a connector"
        ),
    ),
    say(
        "drawio_too_many_points",
        counted!(
            "{n} connector had more waypoints than DiaCraft keeps and loses the rest",
            "{n} connectors had more waypoints than DiaCraft keeps and lose the rest"
        ),
    ),
    say(
        "drawio_too_deep_tree",
        counted!("{n} cell nested too deeply was moved to the first layer", "{n} cells nested too deeply were moved to the first layer"),
    ),
    say(
        "drawio_unknown_attribute",
        counted!(
            "In {n} page, attributes that DiaCraft does not know were skipped",
            "In {n} pages, attributes that DiaCraft does not know were skipped"
        ),
    ),
    say(
        "drawio_attribute_unreadable",
        counted!("{n} stored setting could not be read and is left out", "{n} stored settings could not be read and are left out"),
    ),
    // The import's own, for a draw.io file and an Excalidraw file alike: the words of an open's note (`pictures::no_visible_pixels_words`).
    say(
        crate::import::NO_VISIBLE_PIXELS,
        counted!(
            "{n} picture has no visible pixels and shows nothing: every pixel is see-through",
            "{n} pictures have no visible pixels and show nothing: every pixel is see-through"
        ),
    ),
];

/// A class's sentence, one form for a count of 1 and another for any other number, with `{n}` the count. `named` is for the classes whose cases are names and counts
/// (`rounded 40`), which the sentence gives in brackets.
struct Say {
    class: &'static str,
    one: &'static str,
    other: &'static str,
    named: bool,
}

impl Imported {
    /// What the reader noted (`report.warnings`, each class once, with the first cases) and what the finish did, for the file named `name`.
    pub fn from_report(name: &str, report: &Report, finished: &Finished) -> Imported {
        let mut notes: Vec<Note> = report
            .warnings
            .iter()
            .filter(|(_, noted)| noted.count > 0)
            .take(MAX_NOTES)
            .map(|(class, noted)| Note {
                class: (*class).to_owned(),
                count: noted.count,
                cases: noted.cases.iter().take(CASES_KEPT).cloned().collect(),
                libraries: noted.parts.iter().take(MOST_LIBRARIES).cloned().collect(),
            })
            .collect();
        if finished.values_left > 0 {
            notes.push(Note {
                class: "drawio_values_not_worked_out".to_owned(),
                count: u64::from(finished.values_left),
                cases: Vec::new(),
                libraries: Vec::new(),
            });
        }
        // The order of the sentences, and of the classes the table has none for, by name.
        notes.shared_sort_by(|a, b| rank(&a.class).cmp(&rank(&b.class)).then_with(|| a.class.cmp(&b.class)));
        Imported { name: shown(name, NAME_CHARS), notes, routed: finished.routed, left_unrouted: finished.left_unrouted }
    }
}

const fn say(class: &'static str, (one, other): (&'static str, &'static str)) -> Say {
    Say { class, one, other, named: false }
}

const fn say_named(class: &'static str, (one, other): (&'static str, &'static str)) -> Say {
    Say { class, one, other, named: true }
}

/// Where a class stands in the order of the sentences: its place in the table, and after every class of it a class the table does not have.
fn rank(class: &str) -> usize {
    SAYS.iter().position(|s| s.class == class).unwrap_or(SAYS.len())
}

/// The sentence for a note: the class's text with its count, its names in brackets when the class has them, and a full stop. A class this table has no sentence for gets one that
/// says what it is.
fn parts_of_note(note: &Note) -> SentenceParts {
    let Some(say) = SAYS.iter().find(|s| s.class == note.class) else {
        let (one, other) =
            counted!("{n} note of a kind this DiaCraft has no words for ({class}).", "{n} notes of a kind this DiaCraft has no words for ({class}).");
        let class = shown(&note.class, CLASS_CHARS);
        return SentenceParts::whole_of(of_count((one, other), note.count).replace("{class}", &class));
    };
    let parts = named_parts(of_count((say.one, say.other), note.count), note, say.named);
    if note.class == STAND_INS { libraries_parts(parts, note) } else { parts }
}

/// A sentence and, when the class has them, the names of the note's cases in brackets after it; the full stop is [`SentenceParts::whole`]'s.
pub(crate) fn named_parts(sentence: String, note: &Note, named: bool) -> SentenceParts {
    let mut names = String::new();
    if named && !note.cases.is_empty() {
        let listed: Vec<String> = note.cases.iter().take(CASES_KEPT).map(|c| shown(c, CASE_CHARS)).collect();
        names = format!(" ({})", listed.join(", "));
    }
    SentenceParts { sentence, names, more: None }
}

/// What the stand-ins' sentence says of their libraries (S-R54): `: 7 of mxgraph.cisco19, 3 of mxgraph.office, 1 of mxgraph.mockup, and 1 more`, the most the note names and then the
/// shapes of the others; nothing for a note that names no library (a name with none is counted in the sentence's number and named in the details only).
fn libraries_parts(mut parts: SentenceParts, note: &Note) -> SentenceParts {
    let listed: Vec<String> = note.libraries.iter().take(MOST_LIBRARIES).map(|(name, n)| format!("{n} of {}", shown(name, CASE_CHARS))).collect();
    if listed.is_empty() {
        return parts;
    }
    let named = note.libraries.iter().take(MOST_LIBRARIES).fold(0u64, |sum, (_, n)| sum.saturating_add(*n));
    let others = note.count.saturating_sub(named);
    // With more shapes than the named libraries hold, "and 1 more" ends the list, as the last of its items would.
    let (names, join) = match (listed.as_slice(), others > 0) {
        ([one], false) => (one.clone(), None),
        ([a, b], false) => (format!("{a} and {b}"), None),
        ([init @ .., last], false) => (format!("{}, and {last}", init.join(", ")), None),
        ([one], true) => (one.clone(), Some(" and ")),
        (all, true) => (all.join(", "), Some(", and ")),
        ([], false) => (String::new(), None),
    };
    parts.names = format!(": {names}");
    parts.more = join.map(|join| (join, others));
    parts
}

/// The sentence of a note that a reader of another format made: a scene's, a graph's, a legacy XML drawing's, a BPMN model's or a Mermaid diagram's.
fn foreign(note: &Note) -> Option<SentenceParts> {
    crate::scenejsonfile::words::parts(note)
        .or_else(|| crate::dotfile::words::parts(note))
        .or_else(|| crate::graphmlfile::words::parts(note))
        .or_else(|| crate::legacyxmlfile::words::parts(note))
        .or_else(|| crate::bpmnfile::words::parts(note))
        .or_else(|| crate::mermaidfile::words::parts(note))
}

/// What one note says, whichever reader made it.
pub(crate) fn note_parts(note: &Note) -> SentenceParts {
    foreign(note).unwrap_or_else(|| parts_of_note(note))
}

/// What the import left out, drawn plainly or could not do, one sentence for each class that applies and for the routing, in order.
pub(crate) fn change_parts(imported: &Imported) -> Vec<SentenceParts> {
    let mut out: Vec<SentenceParts> = imported.notes.iter().map(note_parts).collect();
    if imported.routed > 0 {
        let pair = counted!(
            "{n} right-angle connector was routed by DiaCraft, so the bends may differ from the file's.",
            "{n} right-angle connectors were routed by DiaCraft, so the bends may differ from the file's."
        );
        out.push(SentenceParts::whole_of(of_count(pair, imported.routed)));
    }
    if imported.left_unrouted > 0 {
        let pair = counted!(
            "{n} right-angle connector could not be routed by DiaCraft and keeps a first guess of the route.",
            "{n} right-angle connectors could not be routed by DiaCraft and keep a first guess of the route."
        );
        out.push(SentenceParts::whole_of(of_count(pair, imported.left_unrouted)));
    }
    out
}

/// The lines of the result's `warnings`.
pub(crate) fn legacy_changes(imported: &Imported) -> Vec<String> {
    change_parts(imported).iter().map(SentenceParts::whole).collect()
}

/// The card's sentences, in order: that the file was opened as a new drawing and what saving does, then what changed ([`change_parts`]).
pub(crate) fn word_parts(imported: &Imported) -> Vec<SentenceParts> {
    // A format DiaCraft reads but never writes has a sentence of its own; one it writes back replaces its file on save.
    let first = crate::import::opened_read_only(&imported.name)
        .or_else(|| crate::bpmnfile::words::opened_package(imported))
        .or_else(|| crate::scenejsonfile::words::opened_picture(imported))
        .unwrap_or_else(|| replaces(&imported.name));
    let mut out = vec![SentenceParts::whole_of(first)];
    out.extend(change_parts(imported));
    out
}

/// The card's sentences as one text each.
pub(crate) fn legacy_words(imported: &Imported) -> Vec<String> {
    word_parts(imported).iter().map(SentenceParts::whole).collect()
}

/// The first sentence of a file that a save writes back into.
fn replaces(name: &str) -> String {
    if name.is_empty() {
        return said!("The file was opened as a new drawing. Save asks before it replaces the file.").to_owned();
    }
    format!(said!("{name} was opened as a new drawing. Save asks before it replaces {name}."), name = name)
}
