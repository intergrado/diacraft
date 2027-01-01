//! Drawing a topic: its blocks (headings, paragraphs, lists, notes, code, tables, picture captions) and the inlines of their text. What a click
//! asks for is collected as an [`Action`], and the pane does it after the frame is drawn.

use diacraft_help::{Block, List, Span, Target, Topic};
use diacraft_i18n::tl;
use egui::text::LayoutJob;
use egui::{
    CornerRadius, EventFilter, FontId, FontSelection, Frame, Grid, Id, Label, Margin, Rect, RichText, Stroke, TextStyle, Ui, WidgetText, accesskit,
    vec2,
};

use super::long_words::{Part, clinging, is_blank, leading, parts, word_width};
use super::{About, Place, links, open_stencil};
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::window::theme::{self, Tokens, size};

/// The room between two blocks.
const BLOCK_GAP: f32 = 7.0;
/// How much smaller than the rest a piece of code may be drawn to stay on its row.
const SMALLEST_CODE: f32 = 0.8;
/// The room that is left behind such a piece, since a smaller size makes the sum of its letters less exact.
const CODE_SPARE: f32 = 2.0;

/// What a click in the pane asks for.
pub(super) enum Action {
    Go(Place),
    /// Show where the ribbon control with this id is.
    Show(String),
    /// Open the built-in stencil with this id in the Shapes window.
    OpenStencil(String),
    /// A web address of an allowed site.
    Web(String),
    /// Run `app.feedback`, as the report link of the help home does.
    Feedback,
    Copy(String),
    Retry,
}

/// What a frame of the pane drew, to be put with the window's once it is drawn.
#[derive(Default)]
pub(super) struct Out {
    pub(super) actions: Vec<Action>,
    pub(super) notes: Vec<(String, Rect, bool)>,
    pub(super) focus: Vec<Id>,
    links: usize,
    copies: usize,
    tables: usize,
    pub(super) grids: usize,
}

/// What drawing a topic needs.
pub(super) struct Page<'a> {
    pub(super) t: &'a Tokens,
    pub(super) ctx: egui::Context,
    pub(super) web: bool,
    /// What the help home says of the program.
    pub(super) about: About,
    /// The id of the topic being drawn, where a `#anchor` link goes.
    pub(super) topic: String,
    /// The heading to scroll to.
    pub(super) anchor: Option<String>,
    /// The help file a master names of its own, said above its topic.
    pub(super) master_help: Option<String>,
    pub(super) out: Out,
    /// The window, whose art and caches draw the shapes of a stencil.
    pub(super) app: &'a mut DiacraftApp,
}

/// How a run of text is drawn.
#[derive(Clone, Copy, Default)]
struct Style {
    strong: bool,
    em: bool,
    dim: bool,
}

/// The start of the text after a piece of a paragraph, which is drawn with that piece ([`clinging`]).
#[derive(Clone, Copy, Default)]
struct Tail<'a> {
    text: &'a str,
    style: Style,
}

/// The end of the text before a piece of a paragraph, which is drawn with that piece ([`leading`]).
#[derive(Clone, Copy, Default)]
struct Head<'a> {
    text: &'a str,
    style: Style,
}

impl Page<'_> {
    fn rich(&self, text: &str, style: Style) -> RichText {
        let font = font_of(style);
        let colour = if style.dim { self.t.text_dim } else { self.t.text };
        let rich = RichText::new(text).font(font).color(colour);
        if style.em { rich.italics() } else { rich }
    }

    /// What the pane says above the topic of a master that names a help file of its own: the file is not opened.
    pub(super) fn master_help_line(&mut self, ui: &mut Ui) {
        let Some(named) = self.master_help.take() else { return };
        let words = tl!("This master names a help file of its own (\u{201C}{named}\u{201D}). DiaCraft does not open help files that drawings name.")
            .replace("{named}", &named);
        let t = self.t;
        let shown = Frame::new().fill(t.accent_soft).inner_margin(Margin::same(8)).corner_radius(CornerRadius::same(4)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(Label::new(self.rich(&words, Style::default())).wrap());
        });
        self.out.notes.push(("help.masterFile".to_owned(), shown.response.rect, true));
        ui.add_space(BLOCK_GAP);
    }

    /// A link, underlined in the accent colour, that asks for `action`. It is named `help.link.<n>` in the order of the pane's links, or `name`.
    pub(super) fn link(&mut self, ui: &mut Ui, text: &str, name: Option<String>, action: Action) -> egui::Response {
        self.link_and_tail(ui, text, name, action, Head::default(), Tail::default())
    }

    fn link_and_tail(&mut self, ui: &mut Ui, text: &str, name: Option<String>, action: Action, head: Head<'_>, tail: Tail<'_>) -> egui::Response {
        let font = theme::font(size::LABEL);
        if !head.text.is_empty() {
            // The row ends before the head only where the first word of the link has no room beside it.
            let word = text.split(is_blank).next().unwrap_or(text);
            let behind = if word.len() == text.len() { tail.text.trim_end_matches(is_blank) } else { "" };
            let wanted = width_in(ui, head.text, &font_of(head.style)) + width_in(ui, word, &font) + width_in(ui, behind, &font_of(tail.style));
            if wanted > ui.available_size_before_wrap().x {
                own_row(ui);
            }
            self.text(ui, head.text, head.style, Head::default(), Tail::default());
        }
        let drawn = one_text(&fitted(ui, text, &font, tail));
        let rich = RichText::new(&drawn).font(font.clone()).color(self.t.accent).underline();
        let response = ui.link(self.with_tail(ui, rich, &font, Head::default(), tail));
        if drawn != text || !tail.text.is_empty() {
            ui.ctx().accesskit_node_builder(response.id, |node| node.set_label(text));
        }
        let name = name.unwrap_or_else(|| format!("help.link.{}", self.out.links));
        self.out.links += 1;
        self.out.notes.push((name, response.rect, true));
        self.focusable(ui, &response);
        if response.clicked() {
            self.out.actions.push(action);
        }
        response
    }

    /// A widget the keyboard can be on: the pane's keys are its own while it has them, so the arrows scroll and do not move the focus.
    pub(super) fn focusable(&mut self, ui: &Ui, response: &egui::Response) {
        self.out.focus.push(response.id);
        if response.has_focus() {
            let filter = EventFilter { vertical_arrows: true, ..EventFilter::default() };
            ui.memory_mut(|m| m.set_focus_lock_filter(response.id, filter));
        }
    }

    /// The text of `spans` as the pane reads it: a link to a control or a command reads as its label and key, a key as the platform writes it.
    pub(super) fn plain(&self, spans: &[Span]) -> String {
        let mut out = String::new();
        self.plain_into(spans, &mut out);
        out
    }

    fn plain_into(&self, spans: &[Span], out: &mut String) {
        for span in spans {
            match span {
                Span::Text(text) | Span::Code(text) => out.push_str(text),
                Span::Strong(inner) | Span::Em(inner) => self.plain_into(inner, out),
                Span::Link { target, text } => match target {
                    Target::Key(chord) => out.push_str(&links::key_text(&self.ctx, &chord.canonical())),
                    Target::Control(id) => match links::control(id) {
                        Some(found) => out.push_str(&links::control_text(&self.ctx, self.web, found.ctl())),
                        None => self.plain_into(text, out),
                    },
                    Target::Command(id) => match links::command_text(&self.ctx, self.web, id) {
                        Some(words) => out.push_str(&words),
                        None => self.plain_into(text, out),
                    },
                    _ => self.plain_into(text, out),
                },
            }
        }
    }

    /// A run of text with its emphasis, code and links, wrapped to the width there is.
    fn inlines(&mut self, ui: &mut Ui, spans: &[Span], style: Style) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
            self.spans(ui, spans, style, Head::default(), Tail::default(), false);
        });
    }

    /// Draws `spans`, the last one with `tail`, the first with `head`. The start of a text that stays with the word before it is drawn with the span before,
    /// and the end of a text that stays with the word after it is drawn with the span after. `follows` says whether anything follows these spans. It returns
    /// the end of the last text that goes with what follows.
    fn spans<'a>(&mut self, ui: &mut Ui, spans: &'a [Span], style: Style, mut head: Head<'a>, last: Tail<'a>, follows: bool) -> Head<'a> {
        let mut drawn = 0;
        for (n, span) in spans.iter().enumerate() {
            let tail = match spans.get(n.saturating_add(1)) {
                Some(Span::Text(text)) => Tail { text: clinging(text), style },
                Some(_) => Tail::default(),
                None => last,
            };
            let has_next = n.saturating_add(1) < spans.len() || follows;
            head = match span {
                Span::Text(text) => {
                    let rest = text.get(drawn..).unwrap_or(text);
                    let lead = if has_next { leading(rest) } else { "" };
                    let body = rest.get(..rest.len().saturating_sub(lead.len())).unwrap_or(rest);
                    self.text(ui, body, style, head, tail);
                    Head { text: lead, style }
                }
                Span::Strong(inner) => self.spans(ui, inner, Style { strong: true, ..style }, head, tail, has_next),
                Span::Em(inner) => self.spans(ui, inner, Style { em: true, ..style }, head, tail, has_next),
                Span::Code(text) => {
                    self.code_in_text(ui, text, head, tail);
                    Head::default()
                }
                Span::Link { target, text } => {
                    self.target(ui, target, text, style, head, tail);
                    Head::default()
                }
            };
            drawn = if n.saturating_add(1) < spans.len() { tail.text.len() } else { 0 };
        }
        head
    }

    /// Code in a sentence, its `head` and its `tail`. It is copied, so it gets no hyphen: a word a little wider than the row is drawn a little smaller, and a much
    /// wider one starts a row and goes on in the next.
    fn code_in_text(&self, ui: &mut Ui, text: &str, head: Head<'_>, tail: Tail<'_>) {
        let mut font = TextStyle::Monospace.resolve(ui.style());
        let widest = text.split_whitespace().map(|word| width_in(ui, word, &font)).fold(0.0, f32::max);
        let room = ui.available_width()
            - width_in(ui, tail.text.trim_end_matches(is_blank), &font_of(tail.style))
            - width_in(ui, head.text, &font_of(head.style))
            - CODE_SPARE;
        let scale = if widest > room { room / widest } else { 1.0 };
        if (SMALLEST_CODE..1.0).contains(&scale) {
            font.size *= scale;
        }
        let rich = RichText::new(text).font(font.clone()).color(self.t.text).background_color(self.t.input_fill);
        let mut job = self.with_tail(ui, rich, &font, head, tail);
        if scale < SMALLEST_CODE {
            own_row(ui);
            // Between any two letters, and not first after the period of `.vsdx`.
            job.wrap.break_anywhere = true;
        }
        ui.add(Label::new(job).wrap());
    }

    /// `rich`, which is in `font`, with `head` before it and the start of the text after it as one text, so that no row ends or begins between them. A blank that
    /// finds no room behind the last word of `rich` is left out: the row ends there.
    fn with_tail(&self, ui: &Ui, rich: RichText, font: &FontId, head: Head<'_>, tail: Tail<'_>) -> LayoutJob {
        let word = rich.text().rsplit(is_blank).next().unwrap_or_default();
        let behind = tail.text.trim_end_matches(is_blank);
        let full = width_in(ui, word, font) + width_in(ui, head.text, &font_of(head.style)) + width_in(ui, tail.text, &font_of(tail.style))
            > ui.available_width();
        let behind = if full { behind } else { tail.text };
        let mut job = LayoutJob::default();
        if !head.text.is_empty() {
            self.rich(head.text, head.style).append_to(&mut job, ui.style(), FontSelection::Default, ui.text_valign());
        }
        rich.append_to(&mut job, ui.style(), FontSelection::Default, ui.text_valign());
        if !behind.is_empty() {
            self.rich(behind, tail.style).append_to(&mut job, ui.style(), FontSelection::Default, ui.text_valign());
        }
        job
    }

    /// A run of prose and its `tail`, with a hyphen in a word that is wider than the row.
    fn text(&self, ui: &mut Ui, text: &str, style: Style, head: Head<'_>, tail: Tail<'_>) {
        let joined;
        let text = if head.text.is_empty() {
            text
        } else {
            joined = format!("{}{}", head.text, text);
            joined.as_str()
        };
        if text.is_empty() && tail.text.is_empty() {
            return;
        }
        let parts = fitted(ui, text, &font_of(style), tail);
        let count = parts.len();
        for (n, part) in parts.into_iter().enumerate() {
            if part.own_row {
                own_row(ui);
            }
            let tail = if n.saturating_add(1) == count { tail } else { Tail::default() };
            let job = self.with_tail(ui, self.rich(&part.text, style), &font_of(style), Head::default(), tail);
            let response = ui.add(Label::new(job).wrap());
            if part.text != part.said {
                ui.ctx().accesskit_node_builder(response.id, |node| node.set_value(format!("{}{}", part.said, tail.text)));
            }
        }
    }

    fn target<'a>(&mut self, ui: &mut Ui, target: &Target, text: &'a [Span], style: Style, head: Head<'a>, tail: Tail<'a>) {
        match target {
            Target::Topic { id, anchor } => {
                let words = self.plain(text);
                self.link_and_tail(ui, &words, None, Action::Go(Place::Topic { id: id.clone(), anchor: anchor.clone() }), head, tail);
            }
            Target::Anchor(anchor) => {
                let words = self.plain(text);
                self.link_and_tail(ui, &words, None, Action::Go(Place::Topic { id: self.topic.clone(), anchor: Some(anchor.clone()) }), head, tail);
            }
            Target::Control(id) => match links::control(id) {
                Some(found) => {
                    let words = links::control_text(&self.ctx, self.web, found.ctl());
                    let response = self.link_and_tail(ui, &words, None, Action::Show(id.clone()), head, tail);
                    response.screen_tip(tl!("Show where {control} is").replace("{control}", found.ctl().caption()));
                }
                None => {
                    self.spans(ui, text, style, head, tail, false);
                }
            },
            // A command no control reaches has no place to show: it reads as its name and key, and a click does nothing.
            Target::Command(id) => match links::command_text(&self.ctx, self.web, id) {
                Some(words) => {
                    self.text(ui, &words, Style { strong: true, ..style }, head, tail);
                }
                None => {
                    self.spans(ui, text, style, head, tail, false);
                }
            },
            // A stencil this build does not know, such as one a topic of a later release names, is text.
            Target::Stencil(id) if open_stencil::known(id) => {
                let words = self.plain(text);
                let response = self.link_and_tail(ui, &words, None, Action::OpenStencil(id.clone()), head, tail);
                // i18n: The tip of a link in a help topic that opens a stencil.
                response.screen_tip(tl!("Open this stencil in the Shapes window"));
            }
            Target::Stencil(_) => {
                self.spans(ui, text, style, head, tail, false);
            }
            Target::Key(chord) => {
                let rich =
                    RichText::new(links::key_text(&self.ctx, &chord.canonical())).monospace().color(self.t.text).background_color(self.t.input_fill);
                let job = self.with_tail(ui, rich, &TextStyle::Monospace.resolve(ui.style()), head, tail);
                ui.add(Label::new(job).wrap());
            }
            Target::Web(url) => {
                let words = self.plain(text);
                let response = self.link_and_tail(ui, &words, None, Action::Web(url.clone()), head, tail);
                response.screen_tip(url);
            }
        }
    }

    /// A heading, of level 1 (the topic's title), 2 or 3, named `help.heading.<anchor>`: what a screen reader steps through.
    pub(super) fn heading(&mut self, ui: &mut Ui, words: &str, level: u8, anchor: &str) {
        let points = match level {
            1 => size::LABEL + 5.0,
            2 => size::LABEL + 2.0,
            _ => size::LABEL,
        };
        let font = theme::font_strong(points);
        let rich = RichText::new(one_text(&fitted(ui, words, &font, Tail::default()))).font(font).color(self.t.text);
        let response = ui.add(Label::new(WidgetText::from(rich)).wrap());
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_role(accesskit::Role::Heading);
            node.set_level(usize::from(level));
            node.set_label(words);
        });
        if level == 1 {
            self.out.notes.push(("help.title".to_owned(), response.rect, true));
        } else {
            self.out.notes.push((format!("help.heading.{anchor}"), response.rect, true));
        }
        if self.anchor.as_deref() == Some(anchor) && level != 1 {
            ui.scroll_to_rect_animation(response.rect, Some(egui::Align::TOP), egui::style::ScrollAnimation::none());
        }
    }

    /// The blocks of a topic.
    pub(super) fn blocks(&mut self, ui: &mut Ui, topic: &Topic) {
        for block in &topic.doc.blocks {
            ui.add_space(BLOCK_GAP);
            self.block(ui, block);
        }
        if topic.doc.cut_short {
            ui.add_space(BLOCK_GAP);
            let response = ui.label(self.rich(tl!("This topic is cut short"), Style { dim: true, ..Style::default() }));
            self.out.notes.push(("help.cutshort".to_owned(), response.rect, true));
        }
    }

    fn block(&mut self, ui: &mut Ui, block: &Block) {
        match block {
            Block::Heading { level, text, anchor } => {
                let words = self.plain(&text.spans);
                self.heading(ui, &words, *level, anchor);
            }
            Block::Para(text) => self.inlines(ui, &text.spans, Style::default()),
            Block::List(list) => self.list(ui, list, 0),
            Block::Note(text) => {
                let t = self.t;
                let shown = Frame::new().fill(t.accent_soft).inner_margin(Margin::same(8)).corner_radius(CornerRadius::same(4)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    self.inlines(ui, &text.spans, Style::default());
                });
                self.out.notes.push(("help.note".to_owned(), shown.response.rect, true));
            }
            Block::Code { text, .. } => self.code(ui, text),
            Block::Table { header, rows } => {
                let columns = header.len().max(1);
                let width = ((ui.available_width() - 8.0 * columns as f32) / columns as f32).max(40.0);
                let id = self.out.tables;
                self.out.tables += 1;
                Grid::new(("help_table", id)).striped(true).num_columns(columns).max_col_width(width).spacing(vec2(8.0, 4.0)).show(ui, |ui| {
                    for cell in header {
                        ui.vertical(|ui| {
                            ui.set_max_width(width);
                            self.inlines(ui, &cell.spans, Style { strong: true, ..Style::default() });
                        });
                    }
                    ui.end_row();
                    for row in rows {
                        for cell in row {
                            ui.vertical(|ui| {
                                ui.set_max_width(width);
                                self.inlines(ui, &cell.spans, Style::default());
                            });
                        }
                        ui.end_row();
                    }
                });
            }
            // No picture is drawn: its alt text is a caption.
            Block::Picture { alt, .. } => self.caption(ui, alt, "help.caption"),
            Block::Shapes { stencil, alt, .. } => self.shapes(ui, stencil, alt),
        }
    }

    /// A line in the style of a picture's caption, noted as `name`.
    pub(super) fn caption(&mut self, ui: &mut Ui, words: &str, name: &str) {
        let response = ui.add(Label::new(self.rich(words, Style { em: true, dim: true, ..Style::default() })).wrap());
        self.out.notes.push((name.to_owned(), response.rect, true));
    }

    fn list(&mut self, ui: &mut Ui, list: &List, depth: usize) {
        for (n, item) in list.items.iter().enumerate() {
            let marker = if list.ordered { format!("{}.", n + 1) } else { "\u{2022}".to_owned() };
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                ui.add_space(4.0 + 12.0 * depth as f32);
                ui.label(self.rich(&marker, Style { dim: true, ..Style::default() }));
                ui.vertical(|ui| {
                    self.inlines(ui, &item.text.spans, Style::default());
                    // A list of the format has two levels: deeper items were flattened when the topic was read.
                    if let Some(sub) = &item.sub
                        && depth == 0
                    {
                        self.list(ui, sub, depth + 1);
                    }
                });
            });
        }
    }

    /// A code block, in the monospace face, with its **Copy** button.
    fn code(&mut self, ui: &mut Ui, text: &str) {
        let n = self.out.copies;
        self.out.copies += 1;
        let t = self.t;
        let frame = Frame::new()
            .fill(t.input_fill)
            .stroke(Stroke::new(1.0, t.input_border))
            .inner_margin(Margin::same(6))
            .corner_radius(CornerRadius::same(4));
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                let response = ui.small_button(tl!("Copy"));
                self.out.notes.push((format!("help.copy.{n}"), response.rect, true));
                self.focusable(ui, &response);
                if response.clicked() {
                    self.out.actions.push(Action::Copy(text.to_owned()));
                }
            });
            ui.add(Label::new(RichText::new(text).monospace().color(t.text)).wrap());
        });
    }
}

fn font_of(style: Style) -> FontId {
    if style.strong { theme::font_strong(size::LABEL) } else { theme::font(size::LABEL) }
}

/// `text` as it fits the width of a row of `ui` in `font`, with `tail` behind its last word ([`parts`]).
fn fitted(ui: &Ui, text: &str, font: &FontId, tail: Tail<'_>) -> Vec<Part> {
    let room = ui.available_width();
    // No letter is wider than its font is high, so most texts need no measuring.
    let most = |word: &str| word.chars().count().saturating_add(1) as f32 * font.size;
    if text.split(is_blank).all(|word| most(word) <= room) && most(text.rsplit(is_blank).next().unwrap_or_default()) + most(tail.text) <= room {
        return vec![Part { text: text.to_owned(), said: text.to_owned(), own_row: false }];
    }
    let reserve = width_in(ui, tail.text.trim_end_matches(is_blank), &font_of(tail.style));
    ui.fonts_mut(|fonts| parts(text, reserve, room, |letter| fonts.glyph_width(font, letter)))
}

/// The width of `word` in `font`.
fn width_in(ui: &Ui, word: &str, font: &FontId) -> f32 {
    ui.fonts_mut(|fonts| word_width(word, |letter| fonts.glyph_width(font, letter)))
}

/// The text of `parts` for one widget.
fn one_text(parts: &[Part]) -> String {
    parts.iter().map(|part| part.text.as_str()).collect()
}

/// Goes to the next row, unless nothing stands in this one.
fn own_row(ui: &mut Ui) {
    if ui.cursor().left() > ui.max_rect().left() + 0.5 {
        ui.end_row();
    }
}
