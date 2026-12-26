//! The Alt Text tab of the Format Shape pane: a Title and a
//! Description for the shapes selected, the texts a screen reader speaks in place of the picture.
//!
//! `docs/commands/review.md`, "What the window does with alt text", says what the tab shows, takes and sends.
//! The boxes read the engine's own lookup (`diacraft_engine::draw::alt_text`, the one `shape.alt_text` and the
//! check use) once for each revision, page and selection, so a box and the command never disagree. A quiet box is disabled for a screen reader
//! and still shows its text; a shape on a locked layer makes the boxes quiet, in the engine's words.

mod alt_cache;
mod alt_view;
mod note;
mod which;

pub(crate) use alt_cache::AltCache;

pub(crate) use alt_view::AltView;
pub(crate) use note::Note;
pub(crate) use which::Which;

use std::sync::Arc;

use diacraft_engine::doc::alt_text::Where;
use diacraft_engine::doc::{Document, Resolver, SheetRef};
use diacraft_engine::draw::alt_text::{self as engine, Located, Read, Target as Sheet};
use diacraft_engine::draw::layers;
use diacraft_i18n::{filled, n_, nc_, text as shown_words, tl, tn};
use egui::{RichText, Ui};
use serde_json::{Value, json};

use super::fields::{BoxLook, Field, Target, Typed};
use super::plural_count;
use crate::app::DiacraftApp;
use crate::features::comments::text_button;
use crate::panes::title::{fitted, tip_when_cut};
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets;

/// The names of the two boxes in `ui.elements`.
pub(crate) const TITLE_FIELD: &str = "pane.alttext.title";

/// The most characters either box takes (the reference application's Description box takes 255, and the Title box's own limit is not published).
pub(crate) const BOX_CHARS: usize = 255;

/// The most shapes one edit is written to: a batch holds at most 256 commands, and the edit is one undo step.
pub(crate) const MAX_SHAPES: usize = 256;

/// The rows the Description box shows.
const DESCRIPTION_ROWS: usize = 5;

pub(crate) const GUARD_WORDS: &str = n_!("This text is protected by a GUARD formula and cannot be changed here.");

/// Why a box takes no typing when its text is longer than it takes, with its places unfilled.
const LONG_WORDS: &str = n_!(
    "The text is {length} characters, more than the box takes ({most}): the box shows the first {most} and cannot change it, and a save keeps all of it. Clear Alt Text empties it."
);

/// Ghost text of a box when the shapes selected hold different texts.
const MIXED_WORDS: &str = n_!("(multiple values)");

/// What both boxes say when no shape is selected.
const SELECT_WORDS: &str = n_!("Select a shape to edit its alt text.");

/// One of the two texts as the section shows it for the shapes selected.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Side {
    /// What the box holds while nothing is typed in it: the shapes' own text (cut at [`BOX_CHARS`]), a formula's text, or nothing for a text that is inherited.
    pub shown: String,
    /// Ghost text of the empty box: the master's text the shapes inherit, or "(multiple values)".
    pub hint: Option<String>,
    /// The shapes differ.
    pub mixed: bool,
    /// Why the box takes no typing (this text only), in words.
    pub read_only: Option<String>,
    /// A line under the box: where the text comes from, in English for the window state.
    pub note: Option<String>,
    /// What `note` says, for the pane to say it in the display language.
    pub from: Option<Note>,
    /// The characters of a text the box is too short for, when that is why it takes no typing.
    pub long: Option<usize>,
    /// The shapes that have a row of their own over a text the master has: Use master's text acts on them.
    pub inheritable: Vec<u32>,
    /// A shape has this text (its own or its master's).
    pub has_text: bool,
    /// A `GUARD` protects the text on a shape.
    pub protected: bool,
}

/// What one shape has of one text.
struct Entry {
    id: u32,
    boxed: String,
    ghost: Option<String>,
    length: usize,
    long: bool,
    protected: bool,
    own: bool,
    has_text: bool,
    /// The master's text for the shape, when the shape has a master and it has text.
    master_text: bool,
    /// The text comes from the master; its name.
    from_master: Option<String>,
    formula: bool,
}

/// A master shape's two texts, owned.
struct AltTextOwned {
    title: String,
    description: String,
}

impl AltTextOwned {
    fn of(&self, which: Which) -> &str {
        match which {
            Which::Title => &self.title,
            Which::Description => &self.description,
        }
    }
}

impl DiacraftApp {
    /// The reading of the shapes `ids` of page `page`, made again only when the drawing, the page or the selection is not the last one's.
    fn alt_view(&mut self, page: u32, ids: &[u32]) -> Arc<AltView> {
        let key = (self.ui.generation, self.session.revision(), page);
        let fresh = self.ui.panes.alt.view.as_ref().filter(|v| v.key == Some(key) && v.ids == ids).cloned();
        if let Some(view) = fresh {
            return view;
        }
        let mut view = self.session.document().map(|doc| read_view(doc, page, ids)).unwrap_or_default();
        view.key = Some(key);
        view.ids = ids.to_vec();
        let view = Arc::new(view);
        self.ui.panes.alt.view = Some(Arc::clone(&view));
        view
    }

    /// `window.altText`: **Edit Alt Text** (the shape's menu, a finding's Add Alt Text). For a shape (`of` `shape`, the default): the shape `id` on its page, or the shapes selected when no `id`
    /// is given, are shown and selected and the Format Shape pane opens at its Alt Text section with the Title box ready for typing. For a page (`of` `page`): Page Setup opens on its Alt Text tab.
    pub(crate) fn alt_text_command(&mut self, of: Option<&str>, id: Option<u32>, page: Option<u32>) -> diacraft_engine::Result<()> {
        const ID: &str = "window.altText";
        let bad = |msg: String| diacraft_engine::EngineError::BadParams { cmd: ID.to_owned(), msg };
        match of.unwrap_or("shape") {
            "page" => {
                self.open_page_setup(crate::dialogs::page_setup::DialogTab::AltText, page)?;
                self.page_setup_focus_alt_title();
                Ok(())
            }
            "shape" => {
                match id {
                    Some(id) => {
                        let doc = self.session.document().ok_or_else(|| bad("no document open".to_owned()))?;
                        let holder = diacraft_engine::draw::page_holding(doc, page, &[id]);
                        let found = holder.filter(|p| doc.find_shape(diacraft_engine::doc::Owner::Page(*p), id).is_some());
                        let page = found.ok_or_else(|| bad(format!("no shape has id {id}")))?;
                        if self.current_page() != Some(page) {
                            self.execute("page.select", &json!({"id": page}))?;
                        }
                        self.select(&[id]);
                    }
                    None => {
                        self.selection_target(ID)?;
                    }
                }
                self.ui.panes.format.tab = super::format_shape::FormatTab::AltText;
                self.pane_command("format_shape", Some(true))?;
                self.ui.panes.raise(super::Pane::FormatShape);
                self.ui.panes.fields.focus_next = Some(TITLE_FIELD.to_owned());
                Ok(())
            }
            other => Err(bad(format!("`of` is `shape` or `page`, not `{}`", diacraft_engine::shown(other, 32)))),
        }
    }

    /// Whether Edit Alt Text can run with the parameters `args` (a control's, as JSON text): a shape needs a shape selected, a page needs a drawing.
    pub(crate) fn alt_text_verdict(&self, args: &str) -> Result<(), String> {
        self.session.document().ok_or_else(|| "no document open".to_owned())?;
        let of_page = serde_json::from_str::<Value>(args).ok().is_some_and(|v| v.get("of").and_then(Value::as_str) == Some("page"));
        if of_page || !self.ui.edit.selection().is_empty() { Ok(()) } else { Err("nothing is selected".to_owned()) }
    }

    /// The section's reading for the window state: `null` unless the Alt Text tab was on the screen in the last frame.
    pub(crate) fn alt_text_state(&self) -> Value {
        self.ui.panes.alt.view_shown().map_or(Value::Null, AltView::json)
    }

    /// Forgets the reading: another drawing replaced the open one.
    pub(super) fn forget_alt_pane(&mut self) {
        self.ui.panes.alt = AltCache::default();
    }

    /// The tab's body: the heading, the two boxes and Clear Alt Text.
    pub(super) fn alt_text_section(&mut self, ui: &mut Ui, t: &Tokens) {
        self.ui.panes.alt.shown = true;
        let selection = self.selection_here();
        let view = match &selection {
            Some((page, ids)) => self.alt_view(*page, ids),
            None => {
                let view = Arc::new(AltView { blocked: Some(SELECT_WORDS.to_owned()), ..AltView::default() });
                self.ui.panes.alt.view = Some(Arc::clone(&view));
                view
            }
        };
        let (page, ids) = selection.unwrap_or((0, Vec::new()));
        ui.label(RichText::new(tl!("Alt Text")).font(theme::font(size::TAB)).color(t.text));
        ui.add_space(2.0);
        note_line(ui, tl!("What a screen reader says in place of the shape: a short title first, then a longer description."), t.text_dim);
        if let Some(words) = blocked_shown(&view) {
            let colour = if ids.is_empty() { t.text_dim } else { t.notice_text };
            note_line(ui, &words, colour);
        }
        ui.add_space(6.0);
        self.alt_box(ui, t, Which::Title, &view, page, &ids);
        ui.add_space(8.0);
        self.alt_box(ui, t, Which::Description, &view, page, &ids);
        ui.add_space(8.0);
        let can_clear = view.can_clear();
        let clear = text_button(ui, t, tl!("Clear Alt Text"), can_clear);
        self.note("pane.alttext.clear", clear.rect, can_clear);
        if clear.clicked() && can_clear {
            self.alt_write(&ids, page, &json!({"clear": true}), nc_!("command", "Clear alt text"), TITLE_FIELD);
        }
    }

    /// One of the boxes: its label, the box, how many characters it holds, and what the engine and the shapes say about it.
    fn alt_box(&mut self, ui: &mut Ui, t: &Tokens, which: Which, view: &AltView, page: u32, ids: &[u32]) {
        let side = view.side(which);
        let (label, access, rows) = match which {
            Which::Title => (tl!("Title"), tl!("Alt text title"), None),
            Which::Description => (tl!("Description"), tl!("Alt text description"), Some(DESCRIPTION_ROWS)),
        };
        let name = which.field();
        ui.label(RichText::new(label).font(theme::font(size::LABEL)).color(t.text));
        let quiet = blocked_shown(view).or_else(|| read_only_shown(side));
        let enabled = quiet.is_none();
        let field =
            Field { label: access, name, shown: Some(side.shown.clone()), enabled, why_not: quiet.as_deref(), target: Some(Target { page, ids }) };
        let hint = if side.mixed { Some(shown_words(MIXED_WORDS)) } else { side.hint.as_deref() };
        self.pane_box(ui, t, field, None, BoxLook { rows, hint, limit: BOX_CHARS, stacked: true, ..BoxLook::LINE });
        if enabled {
            let typed = self.pane_field_text(name).map_or(0, |text| text.chars().count());
            let words = typed_words(typed);
            note_line(ui, &words, if typed >= BOX_CHARS { t.notice_text } else { t.text_dim });
        } else if view.blocked.is_none()
            && let Some(words) = quiet.as_deref()
        {
            note_line(ui, words, t.notice_text);
        }
        if let Some(from) = &side.from {
            note_line(ui, &from.shown(), t.text_dim);
        }
        if !side.inheritable.is_empty() && view.blocked.is_none() {
            let words = match which {
                Which::Title => tl!("Use master's title"),
                Which::Description => tl!("Use master's description"),
            };
            // In another language the words may be wider than the pane: they are cut then, and stay the button's name and its tip.
            let shown = fitted(ui, words, &theme::font(size::LABEL), ui.available_width() - 18.0);
            let button = text_button(ui, t, &shown, true);
            if shown != words {
                widgets::name_button(&button, true, words);
            }
            self.note(format!("{name}.inherit"), button.rect, true);
            if tip_when_cut(button, &shown, words).clicked() {
                self.alt_inherit(which, page, &side.inheritable);
            }
        }
    }

    /// A value typed in one of the boxes, sent at the top of a frame (`fields.rs`): `shape.alt_text` for the shape the box showed, a batch of them for several, one undo step.
    pub(super) fn send_alt_typed(&mut self, typed: Typed) {
        let Typed { name, text, page, ids } = typed;
        let which = if name == TITLE_FIELD { Which::Title } else { Which::Description };
        let text = normalise(&text, which == Which::Title);
        self.alt_write(&ids, page, &json!({ which.word(): text }), nc_!("command", "Set alt text"), which.field());
    }

    /// Writes `params` (`title`, `description` or `clear`) to the shapes `ids` of page `page`: one command for one shape, a batch for several, **one undo step**. A refusal is said under the
    /// box `field` and in the status bar, in the engine's words.
    fn alt_write(&mut self, ids: &[u32], page: u32, params: &Value, label: &str, field: &str) {
        let steps: Vec<(&str, Value)> = ids
            .iter()
            .map(|id| {
                let mut p = params.clone();
                if let Some(map) = p.as_object_mut() {
                    map.insert("id".to_owned(), json!(id));
                    map.insert("page".to_owned(), json!(page));
                }
                ("shape.alt_text", p)
            })
            .collect();
        self.alt_run(steps, label, field, page, ids);
    }

    /// Use master's text: the own row of each shape stops holding a text of its own (the cell's formula is cleared, and the cell inherits again), one undo step.
    fn alt_inherit(&mut self, which: Which, page: u32, ids: &[u32]) {
        let cell = format!("User.{}.Value", which.row());
        let steps: Vec<(&str, Value)> =
            ids.iter().map(|id| ("sheet.set_cell", json!({"id": id, "page": page, "cell": cell, "formula": ""}))).collect();
        self.alt_run(steps, nc_!("command", "Use master's alt text"), which.field(), page, ids);
    }

    fn alt_run(&mut self, steps: Vec<(&str, Value)>, label: &str, field: &str, page: u32, ids: &[u32]) {
        let result = match steps.as_slice() {
            [] => return,
            _ if steps.len() > MAX_SHAPES => {
                // i18n: A step is one step of the undo history: what one Undo takes back.
                Err(format!("{} shapes are more than one undo step takes ({MAX_SHAPES}): select fewer shapes.", steps.len()))
            }
            [(command, params)] => self.execute(command, params).map(|_| ()).map_err(|e| crate::commands::refusal::refusal_words(&e)),
            many => {
                let commands: Vec<Value> = many.iter().map(|(command, params)| json!({"command": command, "params": params})).collect();
                self.execute("command.batch", &json!({"commands": commands, "label": label}))
                    .map(|_| ())
                    .map_err(|e| crate::commands::refusal::refusal_words(&e))
            }
        };
        match result {
            Ok(()) => self.field_accepted(),
            Err(words) => self.field_refused(field, words, page, ids),
        }
    }
}

/// The text with the line breaks a box of this kind keeps: one line is one line (a break is a space), several lines hold line feeds (a carriage return is a line break too).
pub(crate) fn normalise(text: &str, one_line: bool) -> String {
    let unified = text.replace("\r\n", "\n").replace('\r', "\n");
    if one_line { unified.replace('\n', " ") } else { unified }
}

/// The first `most` characters of `text`.
pub(crate) fn first_chars(text: &str, most: usize) -> String {
    text.chars().take(most).collect()
}

/// The words of a text the box cannot hold because it is longer than the box takes, in English.
pub(crate) fn long_words(length: usize) -> String {
    long_filled(LONG_WORDS, length)
}

/// [`long_words`] as the pane draws them.
fn long_shown(length: usize) -> String {
    long_filled(shown_words(LONG_WORDS), length)
}

fn long_filled(form: &str, length: usize) -> String {
    filled(form, &[("length", &length.to_string()), ("most", &BOX_CHARS.to_string())])
}

/// The line under a box that takes typing: how many characters it holds of the most it takes.
fn typed_words(typed: usize) -> String {
    let form = if typed >= BOX_CHARS { tl!("{typed} of {most} characters: the box takes no more.") } else { tl!("{typed} of {most} characters") };
    filled(form, &[("typed", &typed.to_string()), ("most", &BOX_CHARS.to_string())])
}

/// Why one text takes no typing, as the pane draws it.
fn read_only_shown(side: &Side) -> Option<String> {
    side.read_only.as_ref()?;
    Some(side.long.map_or_else(|| shown_words(GUARD_WORDS).to_owned(), long_shown))
}

/// Why both boxes take no typing, as the pane draws it: nothing is selected, too many shapes, or the engine's words about a locked layer.
fn blocked_shown(view: &AltView) -> Option<String> {
    let words = view.blocked.as_deref()?;
    Some(match view.shapes {
        0 => shown_words(SELECT_WORDS).to_owned(),
        shapes if shapes > MAX_SHAPES => tn!(
            plural_count(shapes),
            "{n} shape is selected: alt text is written to at most {most} shapes in one undo step, so select fewer shapes.",
            "{n} shapes are selected: alt text is written to at most {most} shapes in one undo step, so select fewer shapes."
        )
        .replace("{most}", &MAX_SHAPES.to_string()),
        _ => words.to_owned(),
    })
}

fn entry(which: Which, id: u32, read: &Read, master: Option<&(Option<String>, AltTextOwned)>) -> Entry {
    let part = which.part(read);
    let inherited = matches!(part.from, Where::Master(_));
    let boxed = match (&part.formula, inherited) {
        (Some(formula), _) => formula.clone(),
        (None, true) => String::new(),
        (None, false) => part.text.clone(),
    };
    let ghost = (inherited && part.formula.is_none() && !part.text.is_empty()).then(|| part.text.clone());
    let boxed_chars = boxed.chars().count();
    let long = !inherited && (boxed_chars > BOX_CHARS || part.length > BOX_CHARS && part.formula.is_none());
    let master_text = master.is_some_and(|(_, text)| !text.of(which).is_empty());
    Entry {
        id,
        boxed: if boxed_chars > BOX_CHARS { first_chars(&boxed, BOX_CHARS) } else { boxed },
        ghost,
        length: part.length.max(boxed_chars),
        long,
        protected: part.protected,
        own: part.from == Where::Own,
        has_text: !part.text.is_empty(),
        master_text,
        from_master: inherited.then(|| master.and_then(|(name, _)| name.clone()).unwrap_or_default()),
        formula: part.formula.is_some(),
    }
}

/// The master a shape inherits from: its name, and the texts of the master's shape.
fn master_of(doc: &Document, res: &Resolver<'_>, at: &Located) -> Option<(Option<String>, AltTextOwned)> {
    let SheetRef::Shape(shape) = &at.sheet else { return None };
    let step = res.master_step(shape).ok()??;
    let found = diacraft_engine::doc::alt_text::read(res, &SheetRef::Shape(step.shape.clone()));
    let name = doc.master(step.master).and_then(|m| m.name.as_deref()).map(|n| diacraft_engine::shown(n, 40));
    Some((name, AltTextOwned { title: Which::Title.master_text(&found).to_owned(), description: Which::Description.master_text(&found).to_owned() }))
}

fn side_of(entries: &[Entry], one_shape: bool) -> Side {
    let Some(first) = entries.first() else { return Side::default() };
    let same = entries.iter().all(|e| e.boxed == first.boxed && e.ghost == first.ghost);
    let protected = entries.iter().any(|e| e.protected);
    let long = entries.iter().find(|e| e.long).map(|e| e.length).filter(|_| !protected);
    let read_only = if protected { Some(GUARD_WORDS.to_owned()) } else { long.map(long_words) };
    let inheritable: Vec<u32> = entries.iter().filter(|e| e.own && e.master_text && !e.protected).map(|e| e.id).collect();
    let from = match (&first.from_master, first.formula) {
        (_, _) if !same || read_only.is_some() => None,
        // A master that has no text for it gives nothing to say.
        (Some(_), _) if first.ghost.is_none() => None,
        (Some(name), _) => Some(Note::Inherited((one_shape && !name.is_empty()).then(|| name.clone()))),
        (None, true) if one_shape => Some(Note::Formula),
        _ => None,
    };
    Side {
        shown: if same { first.boxed.clone() } else { String::new() },
        hint: if same { first.ghost.clone() } else { Some(MIXED_WORDS.to_owned()) },
        mixed: !same,
        read_only,
        note: from.as_ref().map(Note::english),
        from,
        long,
        inheritable,
        has_text: entries.iter().any(|e| e.has_text),
        protected,
    }
}

/// The section's reading of the shapes `ids` of page `page`.
fn read_view(doc: &Document, page: u32, ids: &[u32]) -> AltView {
    let mut view = AltView { shapes: ids.len(), ..AltView::default() };
    if ids.len() > MAX_SHAPES {
        view.blocked = Some(format!(
            "{} shapes are selected: alt text is written to at most {MAX_SHAPES} shapes in one undo step, so select fewer shapes.",
            ids.len()
        ));
        return view;
    }
    match layers::first_locked(doc, page, ids) {
        Ok(Some((id, layer))) => view.blocked = Some(layers::locked_words(id, &layer)),
        Ok(None) => {}
        Err(problem) => view.blocked = Some(problem.message),
    }
    let res = Resolver::new(doc);
    let mut titles = Vec::with_capacity(ids.len());
    let mut descriptions = Vec::with_capacity(ids.len());
    for id in ids {
        let Ok(at) = engine::locate(doc, &Sheet::Shape { page, id: *id }) else { continue };
        let read = engine::read(doc, &at);
        let master = master_of(doc, &res, &at);
        titles.push(entry(Which::Title, *id, &read, master.as_ref()));
        descriptions.push(entry(Which::Description, *id, &read, master.as_ref()));
    }
    view.title = side_of(&titles, ids.len() == 1);
    view.description = side_of(&descriptions, ids.len() == 1);
    view
}

/// A small line of words under a box: wrapped, dim or in the notice colour.
fn note_line(ui: &mut Ui, words: &str, colour: egui::Color32) {
    ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL - 1.0)).color(colour)).wrap());
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/panes/alt_text/tests.rs"]
mod tests;
