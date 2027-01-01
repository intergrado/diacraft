//! The items of a shape's own in its right-click menu (item 1):
//! the rows of its Actions section, as `shape.actions` answers them, above the usual rows with a divider, and those whose text starts with a percent sign below all of them.
//! An item with items of its own opens them in a submenu beside it. An item DiaCraft cannot run is drawn quiet with the reason as its tip, so that it never looks like a command that does
//! nothing. The rows are `menu.ShapeAction.<row>`. Choosing one, by the pointer, by Enter or by the letter its label underlines, runs `shape.run_action`, and the window opens what the answer
//! says it opens (a program that calls the command opens nothing) and says what the item could not do in the status bar. The menu of a BPMN event ends the shape's own items with two of the
//! window's, **Attach to Activity** and **Detach from Activity** (`edit/drags/event_attach.rs`), for a person who cannot drag.

mod item_words;
mod opens;

use diacraft_i18n::{reason, tc};
use egui::containers::menu::{MenuConfig, MenuState, SubMenu};
use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, Rect, Response, Sense, Stroke, Ui, Vec2, pos2, vec2};
use serde_json::{Value, json};

use self::item_words::item_words;
use super::controls::{self, Cx, Side};
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::window::icons;
use crate::window::theme::{self, size};
use crate::window::widgets::{self, label_colour, menu_scroll, paint_button_bg, text_width};
use crate::window::widgets::{BoxMark, paint_check_box};

/// The most items a menu draws: `shape.actions` reads at most 256 rows.
const MAX_ITEMS: usize = 256;

/// The most characters of a row, its label and its reason the menu keeps: the engine's cap on a row's text.
const MAX_TEXT_CHARS: usize = 256;

/// The room before a label, for its mark, and after it, for the arrow of a submenu.
const BEFORE: f32 = 30.0;
const AFTER: f32 = 34.0;

/// One item of a shape's own.
#[derive(Clone, Debug)]
pub(crate) struct ShapeAction {
    row: String,
    label: String,
    /// The letter that chooses the item, and its place in the label.
    access: Option<(char, usize)>,
    enabled: bool,
    checked: bool,
    begins_group: bool,
    at_bottom: bool,
    why: String,
    children: Vec<ShapeAction>,
    /// An item of the window's own, which runs no row of the shape's.
    own: Option<Own>,
}

/// An item of the window's own on the menu of an event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Own {
    Attach,
    Detach,
}

/// `text` cut to [`MAX_TEXT_CHARS`] before it is copied.
fn cut(text: &str) -> String {
    text.chars().take(MAX_TEXT_CHARS).collect()
}

/// Whose rows the menu under a right click holds: those of the shape the click was on, or of the page's own sheet on an empty place; none while a text is open. → the page and the shape, and the
/// items.
pub(crate) fn under_click(app: &mut DiacraftApp, words: bool) -> (Option<(u32, Option<u32>)>, Vec<ShapeAction>) {
    let of = app.current_page().filter(|_| !words).map(|page| (page, app.ui.edit.context_hit()));
    (of, of.map_or_else(Vec::new, |(page, id)| read(app, page, id)))
}

/// The parameters that name the menu of the shape `id` of `page`, or with no `id` of the page's own rows.
fn params(page: u32, id: Option<u32>) -> Value {
    match id {
        Some(id) => json!({"page": page, "id": id}),
        None => json!({"page": page}),
    }
}

/// The items of the shape `id` of `page`, or with no `id` of the page's own rows, none where the engine refuses to list them. With action tags off the rows of the tags are among them.
fn read(app: &mut DiacraftApp, page: u32, id: Option<u32>) -> Vec<ShapeAction> {
    let mut asked = params(page, id);
    if let Some(map) = asked.as_object_mut() {
        map.insert("all".to_owned(), json!(!app.show_action_tags()));
    }
    let Ok(answer) = app.session.execute("shape.actions", &asked) else { return Vec::new() };
    let mut items = submenus(answer.get("items"));
    if let Some(id) = id {
        let apart = !items.is_empty();
        items.extend(event_items(app, page, id, apart));
    }
    items
}

/// The items of the menu of the action tag whose row is `row`, on the shape `id` of `page`, or with no `id` on the page's own sheet.
pub(crate) fn tag_items(app: &mut DiacraftApp, page: u32, id: Option<u32>, row: &str) -> Vec<ShapeAction> {
    let Ok(answer) = app.session.execute("shape.actions", &params(page, id)) else { return Vec::new() };
    let tags = answer.get("tags").and_then(Value::as_array);
    let tag = tags.into_iter().flatten().find(|tag| tag.get("row").and_then(Value::as_str) == Some(row));
    submenus(tag.and_then(|tag| tag.get("items")))
}

/// Draws the items of the menu of an action tag.
pub(crate) fn tag_menu(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, page: u32, id: Option<u32>, items: &[ShapeAction]) {
    list(app, ui, cx, (page, id), items, None);
}

/// The items of the list `answered`, each with the items of its submenu.
fn submenus(answered: Option<&Value>) -> Vec<ShapeAction> {
    let mut items = listed(answered, "");
    for (item, answered) in items.iter_mut() {
        let label = answered.get("label").and_then(Value::as_str).unwrap_or("");
        item.children = listed(answered.get("children"), label).into_iter().map(|(child, _)| child).collect();
    }
    items.into_iter().map(|(item, _)| item).collect()
}

/// Attach to Activity and Detach from Activity, for a BPMN event: each greyed with its reason while it cannot run. `apart` says that other items stand above them.
fn event_items(app: &mut DiacraftApp, page: u32, id: u32, apart: bool) -> Vec<ShapeAction> {
    let Some((can_attach, can_detach)) = app.event_menu(page, id) else { return Vec::new() };
    let item = |row: &str, label: &str, own: Own, enabled: bool, why: &str| ShapeAction {
        row: row.to_owned(),
        label: label.to_owned(),
        access: None,
        enabled,
        checked: false,
        begins_group: apart && own == Own::Attach,
        at_bottom: false,
        why: why.to_owned(),
        children: Vec::new(),
        own: Some(own),
    };
    // i18n: Why Attach to Activity is greyed on the menu of a BPMN event that is attached.
    let why_attached = tc!("ribbon", "The event is attached already.");
    // i18n: Why Attach to Activity is greyed on the menu of a BPMN event that lies on no outline.
    let why_apart = tc!("ribbon", "The event does not lie on the outline of a task or a sub-process.");
    let why_attach = if can_detach { why_attached } else { why_apart };
    // i18n: Why Detach from Activity is greyed on the menu of a BPMN event.
    let why_detach = tc!("ribbon", "The event is attached to nothing.");
    vec![
        // i18n: The item of a BPMN event's menu that attaches it to the task or the sub-process whose outline it lies on.
        item("AttachToActivity", tc!("ribbon", "Attach to Activity"), Own::Attach, can_attach, why_attach),
        // i18n: The item of a BPMN event's menu that takes it off the task or the sub-process it is attached to.
        item("DetachFromActivity", tc!("ribbon", "Detach from Activity"), Own::Detach, can_detach, why_detach),
    ]
}

/// The items of a list of an answer, each with what it was read from and without those of its submenu. The list is the submenu of the item `under`, or the menu itself where that is empty.
fn listed<'a>(items: Option<&'a Value>, under: &str) -> Vec<(ShapeAction, &'a Value)> {
    let Some(items) = items.and_then(Value::as_array) else { return Vec::new() };
    let text = |v: &Value, key: &str| cut(v.get(key).and_then(Value::as_str).unwrap_or(""));
    let flag = |v: &Value, key: &str| v.get(key).and_then(Value::as_bool).unwrap_or(false);
    let access = |v: &Value| {
        let key = v.get("access_key").and_then(Value::as_str)?.chars().next()?;
        Some((key, usize::try_from(v.get("access_at").and_then(Value::as_u64)?).ok()?))
    };
    let menu: Vec<String> = items.iter().take(MAX_ITEMS).map(|item| text(item, "label")).collect();
    items
        .iter()
        .take(MAX_ITEMS)
        .map(|item| {
            let english = text(item, "label");
            let label = item_words(&english, under, &menu).to_owned();
            let read = ShapeAction {
                row: text(item, "row"),
                // The letter that chooses an item is one of its English words, so a translated label has none.
                access: access(item).filter(|_| label == english),
                label,
                enabled: flag(item, "enabled"),
                checked: flag(item, "checked"),
                begins_group: flag(item, "begins_group"),
                at_bottom: flag(item, "at_bottom"),
                why: text(item, "why"),
                children: Vec::new(),
                own: None,
            };
            (read, item)
        })
        .filter(|(item, _)| !item.row.is_empty() && !item.label.is_empty())
        .collect()
}

/// How wide the menu is made by the items: the widest label with room for a mark before it.
pub(crate) fn width(ui: &Ui, items: &[ShapeAction]) -> f32 {
    let font = theme::font(size::LABEL);
    items.iter().map(|item| BEFORE + text_width(ui, &item.label, &font) + AFTER).fold(0.0_f32, f32::max)
}

/// Draws the items that go above the usual rows, or with `bottom` those that go below them, with the divider between the two; nothing where there are none.
pub(crate) fn rows(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, (page, id): (u32, Option<u32>), items: &[ShapeAction], bottom: bool) {
    let drawn = list(app, ui, cx, (page, id), items, Some(bottom));
    if drawn && !bottom {
        ui.separator();
    }
}

/// Draws the items of one menu, or of the part of it that `bottom` names, each with the separator above it that it asks for: the first of a part has none, but the first of the bottom is
/// always parted from the usual rows. → whether it drew one.
fn list(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, of: (u32, Option<u32>), items: &[ShapeAction], bottom: Option<bool>) -> bool {
    let asked = by_letter(ui, items);
    let mut drawn = false;
    for (at, item) in items.iter().enumerate().filter(|(_, item)| bottom.is_none_or(|bottom| item.at_bottom == bottom)) {
        let parted = if drawn { item.begins_group } else { bottom == Some(true) };
        if parted {
            ui.separator();
        }
        row(app, ui, cx, of, item, asked == Some(at));
        drawn = true;
    }
    drawn
}

/// Which item of the menu `ui` is in is chosen by the letter pressed in this frame: the first that can be chosen and underlines it. None while a submenu of the menu is open: the letter is then
/// for that one's items.
fn by_letter(ui: &Ui, items: &[ShapeAction]) -> Option<usize> {
    if MenuState::from_ui(ui, |state, _| state.open_item.is_some()) {
        return None;
    }
    let letters: Vec<String> = ui.input(|input| input.events.iter().filter_map(|event| letter_of(event).map(str::to_lowercase)).collect());
    if letters.is_empty() {
        return None;
    }
    items.iter().position(|item| item.enabled && item.access.is_some_and(|(key, _)| letters.contains(&key.to_lowercase().to_string())))
}

/// The letter an event types: a key pressed with no command key, or a text.
fn letter_of(event: &egui::Event) -> Option<&str> {
    match event {
        egui::Event::Key { key, pressed: true, modifiers, .. } if !modifiers.ctrl && !modifiers.command => Some(key.name()),
        egui::Event::Text(text) => Some(text),
        _ => None,
    }
}

/// Draws one item; `asked` says that its letter was pressed.
fn row(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, of: (u32, Option<u32>), item: &ShapeAction, asked: bool) {
    let opens = !item.children.is_empty();
    let (rect, mut resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), if item.enabled { Sense::click() } else { Sense::hover() });
    if asked {
        // The letter is used here: the submenu it opens, and the drawing once the menu has closed, do not see it.
        ui.input_mut(|input| input.events.retain(|event| letter_of(event).is_none()));
        if opens {
            // As Enter on the row: the submenu opens and takes the keyboard.
            resp.request_focus();
            resp.flags.insert(egui::response::Flags::FAKE_PRIMARY_CLICKED);
        }
    }
    if item.checked {
        widgets::name_check(&resp, item.enabled, true, &item.label);
    } else {
        widgets::name_button(&resp, item.enabled, &item.label);
    }
    paint(ui, cx, rect, &resp, item);
    app.note(format!("menu.ShapeAction.{}", item.row), rect, item.enabled);
    if !item.enabled {
        resp.menu_tip(reason(&item.why).into_owned());
    } else if opens {
        submenu(app, ui, cx, of, item, &resp);
    } else if asked || resp.clicked() {
        choose(app, of.0, of.1, item);
        controls::chosen(app, ui);
    }
}

/// Paints an item: its ground, the tick of one that is on, its label with the letter that chooses it underlined, and the arrow of one that opens a submenu.
fn paint(ui: &Ui, cx: Cx, rect: Rect, resp: &Response, item: &ShapeAction) {
    paint_button_bg(ui, rect, resp, item.enabled, false, &cx.t, 3);
    let painter = ui.painter();
    if item.checked {
        let b = Rect::from_center_size(pos2(rect.left() + 12.0, rect.center().y), Vec2::splat(13.0));
        paint_check_box(painter, b, cx.t.accent, cx.t.input_border, BoxMark::Tick(cx.t.accent_text));
    }
    let colour = label_colour(&cx.t, item.enabled);
    let opens = !item.children.is_empty();
    let font = theme::font(size::LABEL);
    let room = rect.width() - BEFORE - if opens { 22.0 } else { 6.0 };
    let shown = controls::elided(ui, &item.label, &font, room);
    let galley = painter.layout_job(label_job(&shown, item.access, &font, colour));
    painter.galley(pos2(rect.left() + BEFORE, rect.center().y - galley.size().y * 0.5), galley, colour);
    if opens {
        icons::chevron(painter, pos2(rect.right() - 10.0, rect.center().y), 2.5, colour);
    }
}

/// The label `shown` in one line, with its character at the place of `access` underlined, where the label was not cut before it.
fn label_job(shown: &str, access: Option<(char, usize)>, font: &egui::FontId, colour: Color32) -> LayoutJob {
    let plain = TextFormat::simple(font.clone(), colour);
    let mut job = LayoutJob { break_on_newline: false, ..LayoutJob::default() };
    let found = access.and_then(|(key, at)| shown.char_indices().nth(at).filter(|(_, c)| *c == key));
    let Some((from, key)) = found else {
        job.append(shown, 0.0, plain);
        return job;
    };
    let to = from.saturating_add(key.len_utf8());
    let underlined = TextFormat { underline: Stroke::new(1.0, colour), ..plain.clone() };
    for (range, format) in [(0..from, plain.clone()), (from..to, underlined), (to..shown.len(), plain)] {
        job.append(shown.get(range).unwrap_or_default(), 0.0, format);
    }
    job
}

/// The submenu of `item` beside its row `resp`, on the side that has room for it, as tall as the window lets it be and scrolling past that.
fn submenu(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, of: (u32, Option<u32>), item: &ShapeAction, resp: &Response) {
    let wanted = width(ui, &item.children);
    let frame = egui::Frame::menu(ui.style()).total_margin().sum().x;
    let around = frame + egui::style::ScrollStyle::solid().allocated_width();
    let gap = frame * 0.5 + MenuConfig::new().submenu_gap;
    let window = ui.ctx().content_rect();
    let (side, room) = controls::submenu_placement(window.right() - resp.rect.right() - gap, resp.rect.left() - gap - window.left(), wanted + around);
    // egui opens a submenu on the side the interface reads to: it is turned for this one to say which side is wanted.
    let native = ui.style().right_to_left;
    ui.style_mut().right_to_left = side == Side::Left;
    SubMenu::new().show(ui, resp, |ui| {
        menu_scroll::tall_menu(ui, &cx.t, wanted.min((room - around).max(0.0)), |ui| {
            list(app, ui, cx, of, &item.children, None);
        });
    });
    ui.style_mut().right_to_left = native;
}

/// Chooses the item: one of the window's own runs its command, a row of the sheet's is run by `shape.run_action`.
fn choose(app: &mut DiacraftApp, page: u32, id: Option<u32>, item: &ShapeAction) {
    match (item.own, id) {
        (Some(Own::Attach), Some(id)) => app.attach_by_menu(page, id),
        (Some(Own::Detach), Some(id)) => app.detach_by_menu(page, id),
        _ => run(app, page, id, &item.row),
    }
}

/// Runs the row of the sheet's, opens what the answer says it opens (`opens.rs`) and says in the status bar what was not done.
fn run(app: &mut DiacraftApp, page: u32, id: Option<u32>, row: &str) {
    let mut asked = params(page, id);
    if let Some(map) = asked.as_object_mut() {
        map.insert("row".to_owned(), json!(row));
    }
    let answer = match app.execute("shape.run_action", &asked) {
        Ok(answer) => answer,
        Err(e) => {
            app.say_failure(&e);
            return;
        }
    };
    if let Some(word) = answer.get("opens").and_then(Value::as_str) {
        opens::open(app, page, id, row, word);
    }
    // A link or a page: gone to as a click on a link goes, so a program's click opens no address.
    if let Some(follow) = answer.get("follow") {
        app.go_to_link(follow);
    }
    let notes: Vec<_> = answer.get("notes").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(reason).collect();
    if !notes.is_empty() {
        app.set_notice(&notes.join("; "));
    }
}
