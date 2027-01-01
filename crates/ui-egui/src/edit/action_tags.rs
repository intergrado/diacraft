//! The action tags of the shapes on the page in view and of the page's own sheet: which buttons show, where they stand, what
//! presses them, the menu each opens and the key that opens one without a pointer. The buttons are the window's, painted over the page: they are in no cell, no file, no print and no picture,
//! and Presentation Mode shows none. Where the point of a tag is on the page is the engine's (`draw::actions::page_tags`, `page_sheet_tags`). The page's own are in `page.rs`.
//!
//! **What a frame costs.** A page with no tag is walked once for each revision of the drawing and costs a frame nothing more. A page with tags is asked about the shapes in view, each
//! once for each revision, and a frame reads what was asked. The page's own tags are read once for each revision.

mod button;
mod look;
mod page;
pub(crate) mod seat;
mod when;

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use diacraft_engine::doc::Owner;
use diacraft_engine::draw::actions::{PageTag, SheetTag, Shows, page_has_tags, page_sheet_tags, page_tags};
use diacraft_i18n::tl;
use egui::{Context, CursorIcon, Key, Modifiers, Painter, Pos2, Rect, Role, Sense, Ui, WidgetInfo, vec2};

use self::button::{Asked, Button, Of};
use self::seat::{SIDE, seat};
use crate::app::DiacraftApp;
use crate::canvas::selection_words;
use crate::edit::geom::inside_polygon;
use crate::edit::scene::Item;
use crate::edit::{Cx, HIT_REACH, Tool};
use crate::help::ScreenTips as _;
use crate::help::tips::TipThing;
use crate::ribbon::{controls, shape_actions};
use crate::window::theme::Tokens;
use crate::window::widgets::menu_scroll;

/// The most buttons a frame draws.
const MAX_BUTTONS: usize = 500;
/// How far around the drawing area, in points, a shape is still asked for its tags: a tag may stand beside a shape that is just out of view.
const VIEW_MARGIN: f32 = 100.0;

/// What the window holds of the tags.
#[derive(Default)]
pub(crate) struct ActionTagsUi {
    /// The drawing all of this is of (`UiState::generation`).
    generation: u64,
    read: Option<Read>,
    /// The shape whose tags show because the pointer rests on it.
    rested: Option<u32>,
    /// Whether the page's tags of `DisplayMode` 0 show: the pointer is on the paper of the page or on one of their buttons.
    on_page: bool,
    /// The tag whose menu the keyboard asked for.
    asked: Option<Asked>,
    /// The tag last opened by the keyboard, so that the next press takes the next one.
    last_asked: Option<Asked>,
    /// The buttons of the frame `pass`, in the order they are drawn: a later one is in front.
    shown: Vec<Button>,
    pass: u64,
}

/// What was read of a page at a revision.
struct Read {
    page: u32,
    /// The group whose members alone the window shows, `None` for the page.
    group: Option<u32>,
    revision: u64,
    /// Whether any shape of the page holds a tag.
    any: bool,
    /// The tags of the page's own sheet, none in the window of a group.
    own: Vec<Rc<SheetTag>>,
    asked: HashSet<u32>,
    /// The tags of the shapes asked, by the top-level shape they are on.
    found: HashMap<u32, Vec<Rc<PageTag>>>,
}

impl DiacraftApp {
    /// The tags of this frame: what shows and where, read by the press, the pointer and the paint. Called when the scene is up to date and before the press is acted on.
    pub(in crate::edit) fn action_tags_frame(&mut self, ui: &Ui, cx: &Cx, latest: Option<Pos2>, over: Option<Pos2>) {
        self.forget_another_drawing();
        let previous = std::mem::take(&mut self.ui.edit.tags.shown);
        let roots = if self.tags_can_show() { self.read_action_tags(cx) } else { None };
        let Some(roots) = roots else {
            self.ui.edit.tags.rested = None;
            self.ui.edit.tags.on_page = false;
            return;
        };
        self.rest_on_a_tag(cx, &previous, latest, over);
        self.ui.edit.tags.on_page = self.on_the_page(cx, &previous, latest, over);
        let ctx = ui.ctx();
        let shapes = self.tag_buttons(ctx, cx, &roots);
        // A button of a shape lies over one of the page's, so the page's come first.
        let mut shown = self.page_tag_buttons(ctx, cx, &shapes);
        shown.extend(shapes);
        self.ui.edit.tags.shown = shown;
        self.ui.edit.tags.pass = ctx.cumulative_pass_nr();
        self.tag_widgets(ui, cx, latest);
    }

    /// Drops what was read, rested on and asked of another drawing: its pages have the same ids, and its revisions the same small numbers.
    fn forget_another_drawing(&mut self) {
        let generation = self.ui.generation;
        if self.ui.edit.tags.generation != generation {
            self.ui.edit.tags = ActionTagsUi { generation, ..ActionTagsUi::default() };
        }
    }

    /// Whether buttons may show: the setting is on, the Pointer Tool has the drawing and nothing is dragged or typed.
    fn tags_can_show(&self) -> bool {
        let edit = &self.ui.edit;
        let dragging = edit.gesture.as_ref().is_some_and(|gesture| gesture.active) || edit.tile.is_some() || edit.ruler.is_some();
        self.show_action_tags() && edit.tool == Tool::Pointer && edit.painter.is_none() && edit.text.is_none() && !dragging
    }

    /// Reads the tags of the shapes in view that are not read at this revision, and those of the page. → those shapes, back to front; `None` for a page with no tag.
    fn read_action_tags(&mut self, cx: &Cx) -> Option<Vec<u32>> {
        let (revision, group) = (self.session.revision(), self.group_on_view(cx.page));
        // In the window of a group the tags are those of its members.
        let _inside = self.inside_the_group(cx.page);
        if !self.ui.edit.tags.read.as_ref().is_some_and(|read| (read.page, read.group, read.revision) == (cx.page, group, revision)) {
            let doc = self.session.document();
            let any = doc.is_some_and(|doc| page_has_tags(doc, cx.page));
            let own = doc.filter(|_| group.is_none()).map_or_else(Vec::new, |doc| page_sheet_tags(doc, cx.page));
            let own = own.into_iter().map(Rc::new).collect();
            self.ui.edit.tags.read = Some(Read { page: cx.page, group, revision, any, own, asked: HashSet::new(), found: HashMap::new() });
        }
        let (any, own) = self.ui.edit.tags.read.as_ref().map_or((false, false), |read| (read.any, !read.own.is_empty()));
        if !(any || own) || !self.ensure_scene(cx.page) {
            return None;
        }
        if !any {
            return Some(Vec::new());
        }
        let roots = self.tagged_roots_in_view(cx);
        let (Some(doc), Some(read)) = (self.session.document(), self.ui.edit.tags.read.as_mut()) else { return None };
        let missing: HashSet<u32> = roots.iter().copied().filter(|id| !read.asked.contains(id)).collect();
        if !missing.is_empty() {
            for tag in page_tags(doc, cx.page, &missing) {
                read.found.entry(tag.root).or_default().push(Rc::new(tag));
            }
            read.asked.extend(missing);
        }
        Some(roots)
    }

    /// The top-level shapes that a click could pick and that are in view or near it, back to front, with the one the keyboard asked about.
    fn tagged_roots_in_view(&self, cx: &Cx) -> Vec<u32> {
        let Some(scene) = self.ui.edit.scene.as_ref() else { return Vec::new() };
        let view = cx.area.expand(VIEW_MARGIN);
        let asked = self.ui.edit.tags.asked.as_ref().and_then(|(shape, _)| scene.root_of((*shape)?));
        scene
            .selectable_ids()
            .into_iter()
            .filter(|id| asked == Some(*id) || scene.get(*id).is_some_and(|item| view.intersects(screen_box(cx, item))))
            .collect()
    }

    /// The shape whose tags show because the pointer is on it or on one of its buttons; while it crosses the gap between the two the shape stays.
    fn rest_on_a_tag(&mut self, cx: &Cx, previous: &[Button], latest: Option<Pos2>, over: Option<Pos2>) {
        let before = self.ui.edit.tags.rested.take();
        let on_button = latest.and_then(|at| previous.iter().rev().find(|button| button.rect.contains(at))).and_then(Button::shape);
        let rested = on_button
            .or_else(|| over.and_then(|at| self.tagged_shape_at(cx, at)))
            .or_else(|| before.filter(|&shape| latest.is_some_and(|at| self.reaches_a_button(cx, previous, shape, at))));
        self.ui.edit.tags.rested = rested;
    }

    /// The shape with a tag that the pointer at `at` is on: a member of a group whose box holds the pointer before the group itself.
    fn tagged_shape_at(&self, cx: &Cx, at: Pos2) -> Option<u32> {
        let p = cx.page_at(at);
        let scene = self.ui.edit.scene.as_ref()?;
        let root = scene.hit(p, cx.reach(HIT_REACH))?.id;
        let tags = self.ui.edit.tags.read.as_ref()?.found.get(&root)?;
        let member = tags.iter().find(|tag| tag.shape != root && inside_polygon(&tag.corners, p)).map(|tag| tag.shape);
        member.or_else(|| tags.iter().any(|tag| tag.shape == root).then_some(root))
    }

    /// Whether `at` is between the box of `shape` and its buttons of the frame before.
    fn reaches_a_button(&self, cx: &Cx, previous: &[Button], shape: u32, at: Pos2) -> bool {
        let buttons = previous.iter().filter_map(|button| match &button.of {
            Of::Shape(tag) if tag.shape == shape => Some((button.rect, tag.corners)),
            _ => None,
        });
        let mut reach = Rect::NOTHING;
        let mut any = false;
        for (rect, corners) in buttons {
            reach = reach.union(rect);
            for corner in corners {
                reach.extend_with(cx.screen_at(corner));
            }
            any = true;
        }
        any && reach.expand(2.0).contains(at)
    }

    /// The buttons of the shapes `roots`, back to front.
    fn tag_buttons(&self, ctx: &Context, cx: &Cx, roots: &[u32]) -> Vec<Button> {
        let (Some(scene), Some(read)) = (self.ui.edit.scene.as_ref(), self.ui.edit.tags.read.as_ref()) else { return Vec::new() };
        let tags = &self.ui.edit.tags;
        let mut out = Vec::new();
        for tag in roots.iter().filter_map(|root| read.found.get(root)).flatten() {
            if out.len() >= MAX_BUTTONS {
                break;
            }
            let rect = seat(cx.screen_at(tag.at), tag.tag.x_justify, tag.tag.y_justify);
            let button = Button { of: Of::Shape(Rc::clone(tag)), rect };
            let asked = button.is(&tags.asked) || egui::Popup::is_id_open(ctx, button.id().with("popup"));
            let shows = match tag.tag.shows {
                Shows::Always => true,
                Shows::Selected => self.ui.edit.selection.contains(&tag.shape),
                Shows::Pointer => tags.rested == Some(tag.shape),
            };
            // A tag that is disabled never shows, nor one of a shape that a click could not pick or that draws nothing.
            if tag.tag.disabled || !(shows || asked) || !scene.selectable(tag.shape) || scene.get(tag.shape).is_some_and(|item| item.hidden) {
                continue;
            }
            out.extend(in_view(cx.area, button, asked));
        }
        out
    }

    /// A widget for each button, with its name, its tip and its menu; one under a handle of the selection takes no press.
    fn tag_widgets(&mut self, ui: &Ui, cx: &Cx, latest: Option<Pos2>) {
        for button in self.ui.edit.tags.shown.clone() {
            let under = latest.filter(|at| button.rect.contains(*at)).is_some_and(|at| self.a_mark_takes(cx, at));
            let sense = if under { Sense::hover() } else { Sense::click() };
            let response = ui.interact(button.rect, button.id(), sense);
            self.note(button.name(), button.rect, true);
            self.tell_of_the_tag(ui, &response, cx.page, &button);
            if !button.tag().description.is_empty() {
                let thing = TipThing::ActionTag { page: cx.page, shape: button.shape(), row: response.id };
                response.clone().drawing_tip(thing, button.tag().description.as_str());
            }
            self.tag_menu(ui, &response, cx.page, &button);
        }
    }

    fn tell_of_the_tag(&self, ui: &Ui, response: &egui::Response, page: u32, button: &Button) {
        if !ui.ctx().has_accesskit_node(egui::accesskit_root_id()) {
            return;
        }
        // i18n: The name of the small button beside a shape that opens a menu of its actions, where the drawing gives it no tip.
        let name = tl!("Action tag");
        let label = if button.tag().description.is_empty() { name } else { button.tag().description.as_str() };
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
        let Some(doc) = self.session.document() else { return };
        // What the button is of: the shape's name, or the page's.
        let called = match button.shape() {
            Some(shape) => selection_words::called_of(doc, page, shape),
            None => doc.page(page).map(|p| p.name.to_string()).unwrap_or_default(),
        };
        ui.ctx().accesskit_node_builder(response.id, |node| node.set_description(called.as_str()));
    }

    /// The menu of the button, opened by a press on it, by Enter on it or by the keyboard's key.
    fn tag_menu(&mut self, ui: &Ui, response: &egui::Response, page: u32, button: &Button) {
        if button.is(&self.ui.edit.tags.asked) {
            egui::Popup::open_id(ui.ctx(), egui::Popup::default_response_id(response));
            self.ui.edit.tags.last_asked = self.ui.edit.tags.asked.take();
        }
        let cx = controls::Cx { t: Tokens::get(ui.ctx()), tab: "canvas" };
        let (shape, row) = (button.shape(), button.tag().row.clone());
        egui::Popup::menu(response).show(|ui| {
            let items = shape_actions::tag_items(self, page, shape, &row);
            if items.is_empty() {
                // i18n: What the menu of an action tag shows when no action is tied to the tag.
                ui.label(tl!("This tag has no actions."));
                return;
            }
            let width = shape_actions::width(ui, &items);
            menu_scroll::tall_menu(ui, &cx.t, width, |ui| shape_actions::tag_menu(self, ui, cx, page, shape, &items));
        });
    }

    /// Whether a handle of the selection or an AutoConnect arrow takes a press at `at` before a tag does.
    fn a_mark_takes(&self, cx: &Cx, at: Pos2) -> bool {
        self.handle_cursor(cx, cx.page_at(at)).is_some() || self.auto_arrow_at(cx, at).is_some()
    }

    /// Whether a press at `at` is a button's: it is then no press of the drawing.
    pub(in crate::edit) fn tag_answers(&self, cx: &Cx, at: Pos2) -> bool {
        let tags = &self.ui.edit.tags;
        !self.auto_in_flyout(at) && tags.shown.iter().any(|button| button.rect.contains(at)) && !self.a_mark_takes(cx, at)
    }

    /// The middle of the button a finger at `at` means, within its reach: the one that holds the place, the last drawn of several, else the nearest.
    pub(in crate::edit) fn tag_near(&self, at: Pos2, reach: f32) -> Option<Pos2> {
        let shown = &self.ui.edit.tags.shown;
        if let Some(button) = shown.iter().rev().find(|button| button.rect.contains(at)) {
            return Some(button.rect.center());
        }
        shown
            .iter()
            .rev()
            .map(|button| (button.rect.distance_to_pos(at), button))
            .filter(|(distance, _)| *distance <= reach)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, button)| button.rect.center())
    }

    /// Paints the buttons of this frame over the picture and under the handles.
    pub(in crate::edit) fn paint_action_tags(&self, painter: &Painter, t: &Tokens) {
        let ctx = painter.ctx();
        let tags = &self.ui.edit.tags;
        if tags.pass != ctx.cumulative_pass_nr() {
            return;
        }
        let pointer = ctx.input(|i| i.pointer.hover_pos());
        for button in &tags.shown {
            let lit = pointer.is_some_and(|at| button.rect.contains(at))
                || egui::Popup::is_id_open(ctx, button.id().with("popup"))
                || ctx.memory(|m| m.has_focus(button.id()));
            look::paint(painter, t, button.rect, lit);
        }
    }

    /// The hand over a button, when a press there is the button's.
    pub(in crate::edit) fn tag_cursor(&self, cx: &Cx, at: Pos2) -> Option<CursorIcon> {
        self.tag_answers(cx, at).then_some(CursorIcon::PointingHand)
    }

    /// Alt+Shift+F10: asks for the menu of the next tag of the shape with the keyboard's focus or the first shape selected. → whether the key was pressed.
    pub(in crate::edit) fn run_tag_menu_key(&mut self, ctx: &Context, page: u32) -> bool {
        let pressed = ctx.input_mut(|i| i.consume_key(Modifiers::ALT | Modifiers::SHIFT, Key::F10));
        if pressed {
            self.ask_tag_menu(ctx, page);
        }
        pressed
    }

    fn ask_tag_menu(&mut self, ctx: &Context, page: u32) {
        if !self.show_action_tags() {
            // i18n: What the status bar says when the key of the action tags is pressed while they are hidden.
            self.set_notice(tl!("Action tags are hidden. Show them in File, Options, Advanced."));
            return;
        }
        if self.ui.edit.tool != Tool::Pointer || !self.ensure_scene(page) {
            return;
        }
        let focus = self.ui.edit.focus_walk.focus().filter(|focus| focus.page == page).map(|focus| focus.id);
        let selected = self.ui.edit.selection.first().copied().filter(|_| self.ui.edit.selection_page == Some(page));
        let next = match focus.or(selected) {
            Some(shape) => {
                let Some((shape, row)) = self.next_tag_of(page, shape) else {
                    // i18n: What the status bar says when the key of the action tags is pressed on a shape that has none.
                    self.set_notice(tl!("The shape has no action tag."));
                    return;
                };
                (Some(shape), row)
            }
            None => {
                let Some(row) = self.next_page_tag(page) else {
                    // i18n: What the status bar says when the key of the action tags is pressed with no shape selected and the page has none of its own.
                    self.set_notice(tl!("There is no action tag here. Select a shape that has one."));
                    return;
                };
                (None, row)
            }
        };
        self.ui.edit.tags.asked = Some(next);
        ctx.request_repaint();
    }

    /// The tag of `shape` after the one the keyboard opened last, round: its own, else those of its members.
    fn next_tag_of(&self, page: u32, shape: u32) -> Option<(u32, String)> {
        let scene = self.ui.edit.scene.as_ref()?;
        let root = scene.root_of(shape)?;
        if !scene.selectable(shape) {
            return None;
        }
        let _inside = self.inside_the_group(page);
        let doc = self.session.document()?;
        let owner = Owner::Page(page);
        let asked = doc.find_shape(owner, shape)?.path;
        let tags = page_tags(doc, page, &HashSet::from([root]));
        let enabled: Vec<&PageTag> = tags.iter().filter(|tag| !tag.tag.disabled).collect();
        let own: Vec<&PageTag> = enabled.iter().copied().filter(|tag| tag.shape == shape).collect();
        let list: Vec<&PageTag> = if own.is_empty() {
            enabled
                .iter()
                .copied()
                .filter(|tag| doc.find_shape(owner, tag.shape).is_some_and(|at| at.path.len() > asked.len() && at.path.starts_with(&asked)))
                .collect()
        } else {
            own
        };
        let last = self.ui.edit.tags.last_asked.as_ref();
        let after =
            list.iter().position(|tag| last.is_some_and(|(s, r)| *s == Some(tag.shape) && *r == tag.tag.row)).map_or(0, |at| at.saturating_add(1));
        let next = list.get(after.checked_rem(list.len())?)?;
        Some((next.shape, next.tag.row.clone()))
    }
}

/// The box of a shape on the screen.
fn screen_box(cx: &Cx, item: &Item) -> Rect {
    Rect::from_two_pos(cx.screen_at(item.bounds.0), cx.screen_at(item.bounds.1))
}

/// The button where it can be seen and pressed: none for a place that is not finite or out of view, unless the keyboard asked for its tag, which brings it to the edge of the view.
fn in_view(area: Rect, mut button: Button, asked: bool) -> Option<Button> {
    if !button.rect.is_finite() {
        return None;
    }
    if !area.intersects(button.rect) {
        if !asked {
            return None;
        }
        button.rect = within(area, button.rect);
    }
    Some(button)
}

/// `rect` moved to lie within `area`, for the button of a tag that the keyboard asked for and that is scrolled out of view.
fn within(area: Rect, rect: Rect) -> Rect {
    let x = rect.min.x.clamp(area.left(), (area.right() - SIDE).max(area.left()));
    let y = rect.min.y.clamp(area.top(), (area.bottom() - SIDE).max(area.top()));
    Rect::from_min_size(egui::pos2(x, y), vec2(SIDE, SIDE))
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/ui-egui/src/edit/action_tags/kani_proofs.rs"]
mod kani_proofs;
