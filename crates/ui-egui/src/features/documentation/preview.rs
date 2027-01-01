//! The formatted text of a documentation as it will show: headings, words with their marks, lists, tables, quotes, code, rules and links that open nothing. It keeps the text it
//! read last, so a text that does not change is read once.

mod drawn;

use diacraft_engine::documentation_blocks;
use diacraft_i18n::tl;
use diacraft_report::markdown::Documentation;
use diacraft_report::{Block, TextKind};
use egui::{EventFilter, Id, Key, Label, Modifiers, Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind, Ui, WidgetInfo, accesskit, vec2};

use crate::window::theme::{self, Tokens, size};
use crate::work;
use drawn::Drawn;

/// The most characters of the words a screen reader is told of one preview: what the longest formatted text holds.
const MOST_SPOKEN: usize = 65_536;

/// The room between two blocks.
const BLOCK_GAP: f32 = 6.0;

/// How far one press of an arrow key moves a preview that has the keyboard.
const LINE_STEP: f32 = 40.0;

/// The preview of one text.
#[derive(Default)]
pub(crate) struct Preview {
    /// The text read last.
    read_of: Option<String>,
    read: Documentation,
    /// The words of the blocks, as a screen reader is told them.
    words: String,
}

impl Preview {
    /// Reads `text` again when it is not the one read last.
    pub(crate) fn follow(&mut self, text: &str) {
        if self.read_of.as_deref() == Some(text) {
            return;
        }
        work::count(|w| w.documentation_reads += 1);
        self.read = documentation_blocks(text);
        self.words = words_of(&self.read.blocks);
        self.read_of = Some(text.to_owned());
    }

    /// Whether the text is past a limit and shown as it was typed.
    pub(crate) fn is_plain(&self) -> bool {
        self.read.plain
    }

    /// Draws the preview, `height` points high, with the sentence of a text past a limit above it. What it drew is added to `seen` under `name`.
    pub(crate) fn show(&self, ui: &mut Ui, t: &Tokens, name: &str, height: f32, seen: &mut Vec<(String, Rect)>) {
        if self.read.plain {
            let words =
                RichText::new(tl!("This text is too long to format. It is shown as typed.")).font(theme::font(size::LABEL)).color(t.notice_text);
            let said = ui.add(Label::new(words).wrap());
            seen.push((format!("{name}.plain"), said.rect));
        }
        let area = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), height));
        // The preview takes the keyboard between the box and the buttons, and is read as its words. It is made before what is in it, so that a link's tip works.
        let focus = ui.interact(area, Id::unique((name, "preview")), Sense::focusable_noninteractive());
        focus.widget_info(|| WidgetInfo::labeled(accesskit::Role::Document, true, tl!("Preview")));
        ui.ctx().accesskit_node_builder(focus.id, |node| node.set_value(self.words.as_str()));
        if focus.has_focus() {
            ui.memory_mut(|m| m.set_focus_lock_filter(focus.id, EventFilter { vertical_arrows: true, ..EventFilter::default() }));
        }
        seen.push((format!("{name}.preview"), area));
        ScrollArea::vertical().id_salt((name, "scroll")).max_height(height).auto_shrink([false, false]).show(ui, |ui| {
            if focus.has_focus() {
                scroll_by_keys(ui, height);
            }
            let mut drawn = Drawn { t, name, seen, links: 0, tables: 0 };
            for block in &self.read.blocks {
                drawn.block(ui, block);
                ui.add_space(BLOCK_GAP);
            }
        });
        let edge = if focus.has_focus() { Stroke::new(1.5, t.accent) } else { Stroke::new(1.0, t.input_border) };
        ui.painter().rect_stroke(area, 2.0, edge, StrokeKind::Inside);
    }
}

/// The words of `blocks`, a line to a block and a row of a table, with the numbers of a numbered list. It is cut at [`MOST_SPOKEN`].
fn words_of(blocks: &[Block]) -> String {
    let mut words = String::new();
    for block in blocks {
        match block {
            Block::Text { kind, runs } => {
                if let TextKind::ListItem { number: Some(number), .. } = kind {
                    speak(&mut words, &format!("{number}. "));
                }
                runs.iter().for_each(|run| speak(&mut words, &run.text));
            }
            Block::Table(table) => {
                let rows = std::iter::once(&table.header).chain(&table.rows);
                for row in rows.filter(|row| !row.is_empty()) {
                    for cell in row {
                        cell.runs.iter().for_each(|run| speak(&mut words, &run.text));
                        speak(&mut words, " ");
                    }
                    speak(&mut words, "\n");
                }
            }
            Block::Picture(picture) => speak(&mut words, &picture.alt),
            Block::Rule => {}
        }
        speak(&mut words, "\n");
        if words.len() >= MOST_SPOKEN {
            break;
        }
    }
    words.truncate(words.trim_end().len());
    words
}

/// Adds `text` to `words` as far as the room for them lets.
fn speak(words: &mut String, text: &str) {
    let room = MOST_SPOKEN.saturating_sub(words.len());
    words.extend(text.chars().take(room));
}

/// Moves a preview that has the keyboard: the arrows by a few lines, Page Up and Page Down by most of its height.
fn scroll_by_keys(ui: &mut Ui, height: f32) {
    let steps = [(Key::ArrowDown, -LINE_STEP), (Key::ArrowUp, LINE_STEP), (Key::PageDown, -0.8 * height), (Key::PageUp, 0.8 * height)];
    let moved: f32 = ui.input_mut(|i| steps.iter().filter(|(key, _)| i.consume_key(Modifiers::NONE, *key)).map(|(_, by)| by).sum());
    if moved != 0.0 {
        ui.scroll_with_delta(vec2(0.0, moved));
    }
}
