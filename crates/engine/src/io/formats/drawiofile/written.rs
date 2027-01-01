//! What a write of a draw.io file, an Excalidraw scene or a Mermaid flowchart tells the person (M-OUT-WARN):
//! the summary the write gives beside the bytes, the result's `written` field, and its sentences. The window, the command line and MCP say
//! them by [`words`] only.

mod mermaid;
mod scene;

use mermaid::MERMAID_CLASSES;
use scene::SCENE_CLASSES;

use diacraft_sort::SharedSort as _;
use serde_json::{Value, json};

use super::words::{CASES_KEPT, MAX_NOTES, Note};
use crate::import::of_count;
use crate::shown;
use crate::{counted, said, uncounted};

/// The longest the file's name is, in characters, in a sentence and read back from a result.
const NAME_CHARS: usize = 64;
/// The longest a case is, in characters.
pub(crate) const CASE_CHARS: usize = 120;
/// The longest a class's word is, in characters, read back from a result.
const CLASS_CHARS: usize = 64;

/// Every class of M-OUT-WARN's table, in order, each with its one and its many sentence; `{n}` is the count.
pub const CLASSES: &[(&str, &str, &str)] = &[
    row(
        "drawio_write_outline_as_box",
        counted!(
            "{n} shape was saved as a rectangle, because its outline could not be written.",
            "{n} shapes were saved as rectangles, because their outlines could not be written."
        ),
    ),
    row(
        "drawio_write_holes_unsettled",
        counted!(
            "{n} shape was saved part by part, because its holes could not be worked out, so a hole in it may show filled.",
            "{n} shapes were saved part by part, because their holes could not be worked out, so a hole in them may show filled."
        ),
    ),
    row(
        "drawio_write_route_cut",
        counted!(
            "{n} connector was saved with a straight or shortened route, because its route could not be written whole.",
            "{n} connectors were saved with a straight or shortened route, because their routes could not be written whole."
        ),
    ),
    row(
        "drawio_write_points_dropped",
        counted!(
            "{n} shape was saved without its connection points, because it had more than could be written.",
            "{n} shapes were saved without their connection points, because they had more than could be written."
        ),
    ),
    row(
        "drawio_write_picture_dropped",
        counted!(
            "{n} picture of a kind the file cannot hold, or too large for it, was saved as a rectangle.",
            "{n} pictures of a kind the file cannot hold, or too large for it, were saved as rectangles."
        ),
    ),
    row(
        "drawio_write_object_as_picture",
        counted!("{n} embedded object was saved as its picture.", "{n} embedded objects were saved as their pictures."),
    ),
    row(
        "drawio_write_fill_pattern",
        counted!(
            "{n} shape with a fill pattern was saved with a solid fill, or without the color behind the pattern.",
            "{n} shapes with a fill pattern were saved with a solid fill, or without the color behind the pattern."
        ),
    ),
    row(
        "drawio_write_gradient_approximated",
        counted!(
            "{n} gradient was saved as a two-color gradient in the nearest direction.",
            "{n} gradients were saved as two-color gradients in the nearest direction."
        ),
    ),
    row(
        "drawio_write_shadow_approximated",
        counted!("{n} shadow was saved as a plain shadow, not as it looks here.", "{n} shadows were saved as a plain shadow, not as they look here."),
    ),
    row(
        "drawio_write_effect_dropped",
        counted!(
            "{n} shape lost effects the file has no place for, such as glow, bevels, line patterns or line ends on open shapes.",
            "{n} shapes lost effects the file has no place for, such as glow, bevels, line patterns or line ends on open shapes."
        ),
    ),
    row(
        "drawio_write_text_moved",
        counted!(
            "The text of {n} shape was placed in the shape, not where it was.",
            "The text of {n} shapes was placed in the shape, not where it was."
        ),
    ),
    row(
        "drawio_write_text_format_dropped",
        counted!("{n} text lost tab stops, letter spacing or other text formats.", "{n} texts lost tab stops, letter spacing or other text formats."),
    ),
    row("drawio_write_field_as_text", counted!("{n} field was saved as the text it showed.", "{n} fields were saved as the text they showed.")),
    row(
        "drawio_write_data_as_text",
        counted!(
            "{n} shape's data was saved as plain text, without its types, formats or prompts.",
            "{n} shapes' data was saved as plain text, without its types, formats or prompts."
        ),
    ),
    row(
        "drawio_write_link_dropped",
        counted!(
            "{n} link was not saved: a shape keeps only its first web, email or page link.",
            "{n} links were not saved: a shape keeps only its first web, email or page link."
        ),
    ),
    row(
        "drawio_write_page_link_dropped",
        counted!(
            "{n} link of a page was not saved: this type of file has no place for it.",
            "{n} links of pages were not saved: this type of file has no place for them."
        ),
    ),
    row(
        "drawio_write_glue_dropped",
        counted!(
            "{n} connector end was saved unglued, because it was glued to a guide or to something the file does not hold.",
            "{n} connector ends were saved unglued, because they were glued to guides or to things the file does not hold."
        ),
    ),
    row(
        "drawio_write_line_end_approximated",
        counted!("{n} line end was saved as a plain arrowhead.", "{n} line ends were saved as a plain arrowhead."),
    ),
    row(
        "drawio_write_jump_dropped",
        counted!(
            "{n} connector was saved without its line jumps over connectors that lie in front of it.",
            "{n} connectors were saved without line jumps over connectors that lie in front of them."
        ),
    ),
    row(
        "drawio_write_layer_merged",
        counted!("{n} shape that was on more than one layer was saved on one.", "{n} shapes that were on more than one layer were saved on one."),
    ),
    row(
        "drawio_write_layer_settings",
        counted!("{n} layer lost its print, snap, glue or color settings.", "{n} layers lost their print, snap, glue or color settings."),
    ),
    row(
        "drawio_write_order_changed",
        counted!("On {n} page, shapes were restacked layer by layer.", "On {n} pages, shapes were restacked layer by layer."),
    ),
    row(
        "drawio_write_lock_dropped",
        counted!("{n} shape lost protections the file has no place for.", "{n} shapes lost protections the file has no place for."),
    ),
    row(
        "drawio_write_container_flattened",
        counted!(
            "{n} container or list was saved as plain shapes: its members no longer move with it.",
            "{n} containers or lists were saved as plain shapes: their members no longer move with them."
        ),
    ),
    row(
        "drawio_write_group_as_line",
        counted!(
            "{n} one-dimensional group with a glued end was saved as a line, without its members, because a line has no place for them.",
            "{n} one-dimensional groups with a glued end were saved as lines, without their members, because a line has no place for them."
        ),
    ),
    row(
        "drawio_write_runs_joined",
        counted!(
            "{n} connector drawn as several lines was saved as one line, because a connector with a glued end has only one.",
            "{n} connectors drawn as several lines were saved as one line each, because a connector with a glued end has only one."
        ),
    ),
    row(
        "drawio_write_behaviour_dropped",
        counted!(
            "{n} shape lost its actions, control handles or double-click behavior.",
            "{n} shapes lost their actions, control handles or double-click behavior."
        ),
    ),
    row(
        "drawio_write_params_dropped",
        counted!(
            "{n} shape lost settings of its library shape, because its outline was changed.",
            "{n} shapes lost settings of their library shape, because their outline was changed."
        ),
    ),
    row(
        "drawio_write_group_figure_hidden",
        counted!("{n} group was saved without its own figure, which it hides.", "{n} groups were saved without their own figure, which they hide."),
    ),
    row("drawio_write_comment_dropped", counted!("{n} comment was not saved.", "{n} comments were not saved.")),
    row("drawio_write_scale_dropped", counted!("{n} page lost its drawing scale.", "{n} pages lost their drawing scale.")),
    row(
        "drawio_write_page_grown",
        counted!(
            "{n} page was saved larger than it is, because a shape reaches past its edge.",
            "{n} pages were saved larger than they are, because shapes reach past their edges."
        ),
    ),
    row("drawio_write_macros_left_out", uncounted!(said!("The drawing's macros were not saved."))),
];

/// What a write of a draw.io file, a scene or a flowchart could not keep: the file's name as the person typed it, the pages written, and each counted class.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Written {
    pub name: String,
    pub pages: u64,
    /// Whether it is a scene, the elements of one page, and not a file of cells.
    pub scene: bool,
    /// Whether it is a Mermaid flowchart, the text of one page: it says what was left out and nothing about the look.
    pub mermaid: bool,
    /// For a BPMN file: whether its Shape Data is in it. Its sentences and their order are those of `crate::bpmnfile::written`. `None` for a draw.io file and a scene.
    pub bpmn_details: Option<bool>,
    pub notes: Vec<Note>,
}

impl Written {
    /// Counts one case of `class` (a word of one of the tables); keeps the first `CASES_KEPT` cases.
    pub fn note(&mut self, class: &'static str, case: impl FnOnce() -> String) {
        self.add(class, case, false);
    }

    /// [`Written::note`] of a case that is a name which others have too, such as a font's: each name is kept once.
    pub(crate) fn note_name(&mut self, class: &'static str, name: &str) {
        self.add(class, || name.to_owned(), true);
    }

    fn add(&mut self, class: &'static str, case: impl FnOnce() -> String, once: bool) {
        let note = match self.notes.iter().position(|n| n.class == class) {
            Some(at) => self.notes.get_mut(at),
            None => {
                self.notes.push(Note { class: class.to_owned(), count: 0, cases: Vec::new(), libraries: Vec::new() });
                self.notes.last_mut()
            }
        };
        let Some(note) = note else { return };
        note.count = note.count.saturating_add(1);
        if note.cases.len() < CASES_KEPT {
            let case = shown(&case(), CASE_CHARS);
            if !(once && note.cases.contains(&case)) {
                note.cases.push(case);
            }
        }
    }

    /// The notes in the table's order.
    fn ordered(&self) -> Vec<&Note> {
        let place = if self.bpmn_details.is_some() { crate::bpmnfile::written::rank } else { rank };
        let mut notes: Vec<&Note> = self.notes.iter().collect();
        notes.shared_sort_by(|a, b| place(&a.class).cmp(&place(&b.class)).then_with(|| a.class.cmp(&b.class)));
        notes
    }

    /// `{name, pages, notes: [{class, count, cases}]}`, notes in the table's order, `scene` true for a scene, `mermaid` for a flowchart and `bpmn_details` for a BPMN file.
    pub fn to_json(&self) -> Value {
        let notes: Vec<Value> = self.ordered().iter().map(|n| json!({ "class": n.class, "count": n.count, "cases": n.cases })).collect();
        let mut value = json!({ "name": self.name, "pages": self.pages, "notes": notes });
        if let Some(fields) = value.as_object_mut() {
            if self.scene {
                fields.insert("scene".to_owned(), Value::Bool(true));
            }
            if self.mermaid {
                fields.insert("mermaid".to_owned(), Value::Bool(true));
            }
            if let Some(details) = self.bpmn_details {
                fields.insert("bpmn_details".to_owned(), Value::Bool(details));
            }
        }
        value
    }

    /// Reads the field back within the caps the import's field has, or `None` for a value that is not one.
    pub fn from_json(value: &Value) -> Option<Written> {
        let name = shown(value.get("name")?.as_str()?, NAME_CHARS);
        let mut notes = Vec::new();
        for entry in value.get("notes")?.as_array()?.iter().take(MAX_NOTES) {
            let class = shown(entry.get("class")?.as_str()?, CLASS_CHARS);
            let cases = entry.get("cases")?.as_array()?.iter().take(CASES_KEPT).filter_map(Value::as_str).map(|c| shown(c, CASE_CHARS)).collect();
            notes.push(Note { class, count: entry.get("count")?.as_u64()?, cases, libraries: Vec::new() });
        }
        let scene = value.get("scene").and_then(Value::as_bool).unwrap_or(false);
        let mermaid = value.get("mermaid").and_then(Value::as_bool).unwrap_or(false);
        let bpmn_details = value.get("bpmn_details").and_then(Value::as_bool);
        Some(Written { name, pages: value.get("pages")?.as_u64()?, scene, mermaid, bpmn_details, notes })
    }
}

/// A row of a table: a class with its sentence for a count of 1 and the one for any other number.
const fn row(class: &'static str, (one, many): (&'static str, &'static str)) -> (&'static str, &'static str, &'static str) {
    (class, one, many)
}

/// The classes of the three kinds of write.
fn classes() -> impl Iterator<Item = &'static (&'static str, &'static str, &'static str)> {
    CLASSES.iter().chain(SCENE_CLASSES).chain(MERMAID_CLASSES)
}

/// Where a class stands in the table's order; a class the table lacks stands after every class it has.
fn rank(class: &str) -> usize {
    classes().position(|(c, _, _)| *c == class).unwrap_or(usize::MAX)
}

/// The sentences of M-OUT-WARN: the first always, then one for each note in the table's order, a class with no sentence still said in the generic sentence. A flowchart
/// has one sentence for each note alone.
pub fn words(written: &Written) -> Vec<String> {
    if written.bpmn_details.is_some() {
        return crate::bpmnfile::written::words(written);
    }
    let name = if written.name.is_empty() { "The file".to_owned() } else { format!("\u{201c}{}\u{201d}", shown(&written.name, NAME_CHARS)) };
    sentences(written, &name, "saved")
}

/// [`words`] of a copy, which no file was made of.
pub(crate) fn copied_words(written: &Written) -> Vec<String> {
    sentences(written, "The copy", "copied")
}

fn sentences(written: &Written, name: &str, saved: &str) -> Vec<String> {
    let mut out = if written.mermaid { Vec::new() } else { vec![first_sentence(written, name)] };
    for note in written.ordered() {
        out.push(noted(note, saved));
    }
    out
}

/// What the file of `written`, called `name`, keeps and what it leaves out. The sentences of a copy and of a file with no name are of their own, since no name is put in them.
fn first_sentence(written: &Written, name: &str) -> String {
    let (scene, one_page) = (written.scene, written.pages == 1);
    let said = match (name, scene, one_page) {
        ("The copy", true, true) => said!("The copy keeps how the shapes look. Formulas, master shapes, shape data and layers are not in it."),
        ("The file", true, true) => said!("The file keeps how its page looks. Formulas, master shapes, shape data and layers are not in it."),
        ("The file", false, true) => said!("The file keeps how its page looks. Formulas, master shapes and other ShapeSheet data are not in it."),
        ("The file", true, false) => said!("The file keeps how its {n} pages look. Formulas, master shapes, shape data and layers are not in it."),
        ("The file", false, false) => {
            said!("The file keeps how its {n} pages look. Formulas, master shapes and other ShapeSheet data are not in it.")
        }
        (_, true, true) => said!("{name} keeps how its page looks. Formulas, master shapes, shape data and layers are not in it."),
        (_, false, true) => said!("{name} keeps how its page looks. Formulas, master shapes and other ShapeSheet data are not in it."),
        (_, true, false) => said!("{name} keeps how its {n} pages look. Formulas, master shapes, shape data and layers are not in it."),
        (_, false, false) => said!("{name} keeps how its {n} pages look. Formulas, master shapes and other ShapeSheet data are not in it."),
    };
    // The name is put in last: it may hold the marks.
    said.replace("{n}", &written.pages.to_string()).replace("{name}", name)
}

/// The sentence of a note, with `saved` or `copied` for what was done.
fn noted(note: &Note, saved: &str) -> String {
    let Some((_, one, many)) = classes().find(|(class, _, _)| *class == note.class) else {
        return unknown(note, saved);
    };
    // The names are put in last: one of them may hold the marks.
    of_count((one, many), note.count).replace("{saved}", saved).replace("saved", saved).replace("{names}", &named(note))
}

/// The sentence of a note of a class that no table has.
fn unknown(note: &Note, saved: &str) -> String {
    let said = if note.count == 1 {
        // i18n: saved = saved | copied
        said!("{n} thing of the kind \u{201c}{class}\u{201d} could not be {saved} as it is.")
    } else {
        // i18n: saved = saved | copied
        said!("{n} things of the kind \u{201c}{class}\u{201d} could not be {saved} as they are.")
    };
    // The class is put in last: it may hold the marks.
    said.replace("{n}", &note.count.to_string()).replace("{saved}", saved).replace("{class}", &shown(&note.class, CLASS_CHARS))
}

/// The names a note keeps, and a mark for more of them.
fn named(note: &Note) -> String {
    let more = note.cases.len() >= CASES_KEPT && note.count > CASES_KEPT as u64;
    let names = note.cases.join(", ");
    if more { format!("{names}, \u{2026}") } else { names }
}
