//! Containers in the window: the Insert tab's Container gallery, the Container Format tab that shows while a container is selected, the
//! right-click rows that add a shape to the container beneath it and take it out of its container, and the light a container gives when one of its members is selected.
//!
//! `docs/commands/containers.md`, says which containers bring no tab (a UML classifier) and that
//! the commands act on them all the same; `docs/commands/window.md` gives `window.containerAdd` and `window.containerDo`. The window holds
//! no container state of its own: what the tab shows is read with `container.info` for the shapes selected, once for each revision, page
//! and selection ([`DiacraftApp::refresh_container_view`]), and every press is a `container.*` command of the engine, sent by one of the two
//! window commands with what only the window knows: the shapes selected, the page on view and the middle of the view, where an empty
//! container is dropped.

mod choice;
mod pictures;

use choice::Choice;
use pictures::Pictures;

use std::collections::HashSet;

use diacraft_engine::EngineError;
use diacraft_engine::draw::container::{DESIGNS, DesignSpec, Frame, GALLERY, SAMPLE_UNITS, StyleSpec, design_sample};
use diacraft_engine::stencil::Units;
use diacraft_i18n::tc;
use diacraft_render::Renderer;
use egui::{Context, CornerRadius, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, TextureHandle, Ui, pos2, vec2};
use serde_json::{Map, Value, json};

use crate::answer::{id_of, ids_of};
use crate::app::DiacraftApp;
use crate::commands::optional_text;
use crate::edit::Cx as Canvas;
use crate::help::ScreenTips as _;
use crate::ribbon::controls::Cx;
use crate::ribbon::spec::{CONTAINER_MARGIN_ITEMS_METRIC, CONTAINER_MARGIN_ITEMS_US, Ctl, Mark};
use crate::tile_pictures::sample_picture;
use crate::window::theme::Tokens;
use crate::window::widgets;

/// The most shapes the tab asks the engine about at once (a selection of more is not one a container's tab is read for).
const MAX_ASKED: usize = 5_000;

/// The lengths of the Margins menu in a metric drawing, in paper inches, them: each matches the label of the same
/// row of [`CONTAINER_MARGIN_ITEMS_METRIC`].
pub(crate) const MARGIN_PRESETS_METRIC: [(&str, f64); 9] = [
    ("0 mm", 0.0),
    ("2.5 mm", 0.098425),
    ("5 mm", 0.19685),
    ("7.5 mm", 0.295276),
    ("10 mm", 0.393701),
    ("15 mm", 0.590551),
    ("20 mm", 0.787402),
    ("30 mm", 1.181102),
    ("40 mm", 1.574803),
];

/// The lengths of the Margins menu in a drawing of US units, in paper inches: each matches the label of the same row of [`CONTAINER_MARGIN_ITEMS_US`].
pub(crate) const MARGIN_PRESETS_US: [(&str, f64); 9] = [
    ("0 in", 0.0),
    ("0.0625 in", 0.0625),
    ("0.125 in", 0.125),
    ("0.1875 in", 0.1875),
    ("0.25 in", 0.25),
    ("0.375 in", 0.375),
    ("0.5 in", 0.5),
    ("0.75 in", 0.75),
    ("1 in", 1.0),
];

/// Both lists, for the row a container's margin stands for (`Mark::ContainerMargin`).
pub(crate) const MARGIN_PRESETS: [&[(&str, f64)]; 2] = [&MARGIN_PRESETS_METRIC, &MARGIN_PRESETS_US];

/// The size of a tile of the older styles, the room between two, and the tiles in a row.
const TILE: egui::Vec2 = egui::vec2(60.0, 42.0);
const GAP: f32 = 6.0;
const COLUMNS: usize = 4;
/// The size of a design's tile (the shape of the page its picture is) and the designs in a row: three, as the boards show them.
const DESIGN_TILE: egui::Vec2 = egui::vec2(82.0, 47.0);
const DESIGN_COLUMNS: usize = 3;

/// What the engine says of one container selected.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Facts {
    pub id: u32,
    pub style: Option<String>,
    pub heading: String,
    pub resize: String,
    /// In paper inches.
    pub margin: f64,
    pub locked: bool,
    pub members: Vec<u32>,
    /// Whether a design can be put on it.
    pub takes_designs: bool,
    /// Whether its Lock Container is fixed (`container.info`'s `lock_fixed`: a cross-functional flowchart's frame).
    pub lock_fixed: bool,
    /// Whether a selection of it brings the Container Format tab (`container.info`'s `format_tab`): not a container that holds `User.msvSDContainerNoRibbon` TRUE, a cross-functional
    /// flowchart's frame, lane or phase for one, nor a classifier. Its commands act all the same.
    pub tab: bool,
}

/// What the Container Format tab shows of the selection.
#[derive(Debug, Default)]
pub(crate) struct ContainerView {
    /// The drawing's generation and revision, the page and the selection this was read for: a session that is opened starts its revision again, so the revision alone
    /// would match what was read for the drawing it replaced.
    key: Option<(u64, u64, u32, Vec<u32>)>,
    /// The containers among the shapes selected.
    pub(crate) containers: Vec<Facts>,
    /// For a shape selected that is no container, the container that `container.info` names for it: its lane, its sub-process or its plain container.
    pub(crate) held_by: Vec<(u32, u32)>,
    /// The containers of `held_by`, each once: those that are lit.
    lit: Vec<u32>,
    /// Why the rows Add to Underlying Container and Remove from Container are grey, `None` where a row is live.
    add_blocked: Option<String>,
    remove_blocked: Option<String>,
    /// The pictures of the designs' tiles: kept while the selection changes.
    pictures: Pictures,
}

/// One design's tile: the choice it makes, the design, its picture, whether it can be used and whether it is current.
struct DesignTile<'a> {
    choice: &'a Choice<'a>,
    design: &'a DesignSpec,
    picture: Option<TextureHandle>,
    enabled: bool,
    current: bool,
}

impl DiacraftApp {
    /// Reads what the Container Format tab shows, if the drawing, the page or the selection has changed since it was read. Called before the ribbon is drawn.
    pub(crate) fn refresh_container_view(&mut self) {
        let Some(page) = self.current_page() else {
            let pictures = std::mem::take(&mut self.ui.container.pictures);
            self.ui.container = ContainerView { pictures, ..ContainerView::default() };
            return;
        };
        // A selection of very many shapes is asked nothing: no container's tab shows for it.
        let selection: Vec<u32> = if self.is_large_selection() { Vec::new() } else { self.selection().iter().copied().take(MAX_ASKED).collect() };
        let key = (self.ui.generation, self.session.revision(), page, selection.clone());
        if self.ui.container.key.as_ref() == Some(&key) {
            return;
        }
        crate::work::count(|w| w.ribbon_queries += usize::from(!selection.is_empty()));
        let mut view = ContainerView { key: Some(key), ..ContainerView::default() };
        if !selection.is_empty()
            && self.session.document().is_some()
            && let Ok(answer) = self.session.execute("container.info", &json!({"ids": selection, "page": page}))
        {
            for c in answer["containers"].as_array().into_iter().flatten() {
                // A list that asks for no tab, and a classifier, are no container to the window's commands; any other container is, whether or not it brings the tab.
                if c["window_acts"].as_bool() == Some(false) {
                    continue;
                }
                let id = id_of(c, "id").unwrap_or(0);
                view.containers.push(Facts {
                    id,
                    style: c["style"].as_str().map(str::to_owned),
                    heading: c["heading"].as_str().unwrap_or("top").to_owned(),
                    resize: c["resize"].as_str().unwrap_or("expand").to_owned(),
                    margin: c["margin"].as_f64().unwrap_or(0.0),
                    locked: c["locked"].as_bool().unwrap_or(false),
                    members: ids_of(c, "members"),
                    takes_designs: c["takes_designs"].as_bool().unwrap_or(false),
                    lock_fixed: c["lock_fixed"].as_bool().unwrap_or(false),
                    tab: c["format_tab"].as_bool().unwrap_or(true),
                });
            }
            for h in answer["held_by"].as_array().into_iter().flatten() {
                if let (Some(id), Some(named)) = (id_of(h, "id"), id_of(h, "container")) {
                    view.held_by.push((id, named));
                }
            }
            view.add_blocked = answer["add_member_blocked"].as_str().map(str::to_owned);
            view.remove_blocked = answer["remove_member_blocked"].as_str().map(str::to_owned);
        }
        let mut seen = HashSet::new();
        view.lit = view.held_by.iter().map(|(_, named)| *named).filter(|named| seen.insert(*named)).collect();
        view.pictures = std::mem::take(&mut self.ui.container.pictures);
        self.ui.container = view;
    }

    /// The pictures of the designs' tiles at `width` pixels, in the designs' order, drawing those that are not kept.
    fn design_tiles(&mut self, ctx: &Context, width: u32) -> Vec<Option<TextureHandle>> {
        let mut renderer = None;
        DESIGNS
            .iter()
            .map(|d| {
                self.ui.container.pictures.kept.kept_or(width, d.id, || {
                    let name = format!("container-tile-{}-{width}", d.id);
                    sample_picture(ctx, renderer.get_or_insert_with(Renderer::new), design_sample(d.id), SAMPLE_UNITS.0 / 72.0, width, name)
                })
            })
            .collect()
    }

    /// What the window knows of containers, for the window state: the containers among the shapes selected, and for a member selected the one container that holds it.
    pub(crate) fn container_state(&self) -> Value {
        let held: Vec<Value> = self.ui.container.held_by.iter().map(|(id, named)| json!({"id": id, "containers": [named]})).collect();
        json!({"selected": self.ui.container.containers.iter().map(|c| c.id).collect::<Vec<_>>(), "heldBy": held})
    }

    /// Whether a container that brings the Container Format tab is selected: what makes the tab show. A container that holds `User.msvSDContainerNoRibbon` TRUE brings
    /// none, though the commands act on it.
    pub(crate) fn container_selected(&self) -> bool {
        self.ui.container.containers.iter().any(|c| c.tab)
    }

    /// `window.containerAdd`: a container of the gallery's `style` (the default style when `None`) round the shapes selected, or an empty one in the middle of the view; the
    /// container is selected, so that its tab shows.
    pub(crate) fn container_add(&mut self, style: Option<&str>) -> diacraft_engine::Result<()> {
        let params = self.container_add_call(style)?;
        let answer = self.execute("container.add", &params)?;
        if let Some(id) = id_of(&answer, "id") {
            self.select(&[id]);
        }
        Ok(())
    }

    /// The `container.add` params that `window.containerAdd` with `style` sends (the preview of a tile makes the same call).
    pub(crate) fn container_add_call(&mut self, style: Option<&str>) -> diacraft_engine::Result<Value> {
        const ID: &str = "window.containerAdd";
        let page = self.current_page().ok_or_else(|| refused(ID, "no document open"))?;
        let ids: Vec<u32> = self.selection().to_vec();
        let mut params = json!({"page": page});
        if let (Some(map), Some(style)) = (params.as_object_mut(), style) {
            map.insert("style".to_owned(), json!(style));
        }
        if ids.is_empty() {
            let mut middle = (0.0, 0.0);
            self.with_view(|view, _| middle = view.center);
            if let Some(map) = params.as_object_mut() {
                map.insert("x".to_owned(), json!(middle.0));
                map.insert("y".to_owned(), json!(middle.1));
            }
        } else if let Some(map) = params.as_object_mut() {
            map.insert("ids".to_owned(), json!(ids));
        }
        Ok(params)
    }

    /// The `container.style` params that `window.containerDo` with `op: style` sends for the containers selected.
    pub(crate) fn container_style_call(&mut self, style: &str) -> diacraft_engine::Result<Value> {
        const ID: &str = "window.containerDo";
        let page = self.current_page().ok_or_else(|| refused(ID, "no document open"))?;
        let containers: Vec<u32> = self.ui.container.containers.iter().map(|c| c.id).collect();
        if containers.is_empty() {
            return Err(refused(ID, "no container is selected"));
        }
        Ok(json!({"ids": containers, "style": style, "page": page}))
    }

    /// `window.containerDo`: what the Container Format tab and the right-click rows do, to the containers selected (or the shapes, for `add_member` and `remove_member`).
    pub(crate) fn container_do(&mut self, op: &str, value: Option<&str>) -> diacraft_engine::Result<()> {
        const ID: &str = "window.containerDo";
        let page = self.current_page().ok_or_else(|| refused(ID, "no document open"))?;
        let shapes: Vec<u32> = self.selection().to_vec();
        let containers: Vec<u32> = self.ui.container.containers.iter().map(|c| c.id).collect();
        let named = |what: &str| value.ok_or_else(|| refused(ID, &format!("`{op}` needs a `value`: {what}")));
        if !matches!(op, "add_member" | "remove_member") && containers.is_empty() {
            return Err(refused(ID, "no container is selected"));
        }
        match op {
            "style" => {
                let params = self.container_style_call(named("a style of the gallery")?)?;
                self.execute("container.style", &params)?
            }
            "heading" if value == Some("rotate") => self.execute("container.heading", &json!({"ids": containers, "rotate": true, "page": page}))?,
            "heading" => {
                self.execute("container.heading", &json!({"ids": containers, "side": named("top, right, bottom, left or rotate")?, "page": page}))?
            }
            "margin" => {
                let margin = match named("a margin: none, narrow, medium, wide or inches")?.parse::<f64>() {
                    Ok(inches) => json!(inches),
                    Err(_) => json!(value),
                };
                self.execute("container.margin", &json!({"ids": containers, "margin": margin, "page": page}))?
            }
            "fit" => self.execute("container.fit", &json!({"ids": containers, "page": page}))?,
            "auto_resize" => {
                self.execute("container.auto_resize", &json!({"ids": containers, "mode": named("none, expand or fit")?, "page": page}))?
            }
            "lock" => self.execute("container.lock", &json!({"ids": containers, "page": page}))?,
            "disband" => {
                // The shapes the frames held are left selected.
                let held: Vec<u32> = self.ui.container.containers.iter().flat_map(|c| c.members.iter().copied()).collect();
                let answer = self.execute("container.disband", &json!({"ids": containers, "page": page}))?;
                self.select(&held);
                answer
            }
            "select_contents" => {
                let answer = self.execute("container.select_contents", &json!({"ids": containers, "page": page}))?;
                self.select(&ids_of(&answer, "ids"));
                answer
            }
            "add_member" | "remove_member" => {
                if shapes.is_empty() {
                    return Err(refused(ID, "nothing is selected"));
                }
                self.execute(
                    if op == "add_member" { "container.add_member" } else { "container.remove_member" },
                    &json!({"ids": shapes, "page": page}),
                )?
            }
            other => {
                return Err(refused(
                    ID,
                    &format!(
                        "no operation `{other}`: style, heading, margin, fit, auto_resize, lock, disband, select_contents, add_member or remove_member"
                    ),
                ));
            }
        };
        Ok(())
    }

    /// `window.containerDo` and `window.containerAdd` from a map of parameters.
    pub(crate) fn container_window_command(&mut self, id: &str, p: &Map<String, Value>) -> diacraft_engine::Result<()> {
        if id == "window.containerAdd" {
            return self.container_add(optional_text(id, p, "style")?);
        }
        let op = optional_text(id, p, "op")?.ok_or_else(|| refused(id, "missing `op`"))?;
        self.container_do(op, optional_text(id, p, "value")?)
    }

    /// Whether every container selected is locked (what Lock Container shows pressed).
    pub(crate) fn container_locked(&self) -> bool {
        let c = &self.ui.container.containers;
        !c.is_empty() && c.iter().all(|f| f.locked)
    }

    /// Whether the control `ctl` of `window.containerDo` can be used now, and if not why. Fit to Contents and Select Contents
    /// need a container that holds a shape, and Lock Container none whose lock is fixed, a cross-functional flowchart's frame;
    /// every operation but adding and removing a member needs a container selected. The right-click menu's Container row, which holds
    /// those two, opens for any shape selected: each of the two says its own reason.
    pub(crate) fn container_verdict_for(&self, ctl: &Ctl) -> std::result::Result<(), String> {
        let op = operation_of(ctl);
        self.command_enabled("window.containerDo")?;
        if op.as_deref() == Some("lock")
            && let Some(frame) = self.ui.container.containers.iter().find(|c| c.lock_fixed)
        {
            return Err(format!("container {} is the frame of a cross-functional flowchart, whose Lock Container is fixed", frame.id));
        }
        let blocked = match op.as_deref() {
            Some("add_member") => self.ui.container.add_blocked.as_ref(),
            Some("remove_member") => self.ui.container.remove_blocked.as_ref(),
            _ => None,
        };
        if let Some(why) = blocked {
            return Err(why.clone());
        }
        let containers = &self.ui.container.containers;
        // Adding and removing a member work on the shapes selected; every other operation is of a container selected.
        if containers.is_empty() && !is_of_members(ctl) && !ctl.items.iter().any(is_of_members) {
            return Err("no container is selected".to_owned());
        }
        if matches!(op.as_deref(), Some("fit" | "select_contents")) && containers.iter().all(|c| c.members.is_empty()) {
            return Err("the container holds no shapes".to_owned());
        }
        Ok(())
    }

    /// Whether the row of a menu that names a setting of the containers selected is the setting they all have.
    pub(crate) fn container_mark_is_current(&self, mark: Mark) -> bool {
        let c = &self.ui.container.containers;
        if c.is_empty() {
            return false;
        }
        match mark {
            Mark::ContainerResize(word) => c.iter().all(|f| f.resize == word),
            Mark::ContainerHeading(word) => c.iter().all(|f| f.heading == word),
            Mark::ContainerMargin(label) => MARGIN_PRESETS
                .iter()
                .flat_map(|p| p.iter())
                .find(|(name, _)| *name == label)
                .is_some_and(|(_, inches)| c.iter().all(|f| (f.margin - inches).abs() < 1.0e-6)),
            _ => false,
        }
    }

    /// The light a container gives while one of its members is selected: its frame in the edit colour, over the picture.
    pub(crate) fn paint_container_glow(&self, painter: &Painter, t: &Tokens, cx: &Canvas) {
        if self.ui.edit.scene().is_none_or(|s| s.page != cx.page) {
            return;
        }
        for c in &self.ui.container.lit {
            if let Some(corners) = self.scene_corners(*c) {
                let corners: Vec<Pos2> = corners.iter().map(|p| cx.screen_at(*p)).collect();
                painter.add(Shape::closed_line(corners, Stroke::new(3.0, t.edit_line)));
            }
        }
    }
}

/// The operation a control of `window.containerDo` asks for, `None` for one that only opens a menu.
fn operation_of(ctl: &Ctl) -> Option<String> {
    serde_json::from_str::<Value>(ctl.args).ok().and_then(|v| v.get("op").and_then(Value::as_str).map(str::to_owned))
}

/// Whether the control works on the shapes selected, a container among them or not: it adds a member or removes one.
fn is_of_members(ctl: &Ctl) -> bool {
    matches!(operation_of(ctl).as_deref(), Some("add_member" | "remove_member"))
}

fn refused(cmd: &str, msg: &str) -> EngineError {
    EngineError::BadParams { cmd: cmd.to_owned(), msg: msg.to_owned() }
}

// ---- the tiles ---------------------------------------------------------------------------------------------------------------------------------

/// The rings of a tile: the accent round the look the container has or the one under the pointer, a quiet line otherwise, and inside the tile the keyboard's focus is on a pair of rings (the accent
/// and the colour that stands on it) that no picture on the tile can be taken for, and that the mark of the look the container has does not hide.
fn rings(painter: &Painter, t: &Tokens, r: Rect, current: bool, hovered: bool, focused: bool) {
    let ring = if current {
        Stroke::new(2.0, t.accent)
    } else if hovered {
        Stroke::new(1.5, t.accent_hover)
    } else {
        Stroke::new(1.0, t.input_border)
    };
    painter.rect_stroke(r, CornerRadius::same(3), ring, StrokeKind::Inside);
    if focused {
        painter.rect_stroke(r.shrink(2.0), CornerRadius::same(2), Stroke::new(2.0, t.accent), StrokeKind::Inside);
        painter.rect_stroke(r.shrink(4.0), CornerRadius::same(1), Stroke::new(1.0, t.accent_text), StrokeKind::Inside);
    }
}

/// Draws the tile of `style` in `r`: the frame, the strip with its divider and the mark where the heading goes, in the theme's ink.
fn paint_style(painter: &Painter, t: &Tokens, r: Rect, style: &StyleSpec, enabled: bool) {
    let ink = if enabled { t.icon_ink } else { t.icon_ink_disabled };
    painter.rect_filled(r, CornerRadius::same(3), t.input_fill);
    let inner = r.shrink2(vec2(7.0, 6.0));
    if style.tint {
        painter.rect_filled(inner, 0.0, t.edit_fill);
    }
    let weight = if style.frame == Frame::Heavy { 2.2 } else { 1.0 };
    let stroke = Stroke::new(weight, ink);
    let corners = [inner.left_top(), inner.right_top(), inner.right_bottom(), inner.left_bottom()];
    match style.frame {
        Frame::Plain | Frame::Heavy => {
            painter.rect_stroke(inner, 0.0, stroke, StrokeKind::Inside);
        }
        Frame::Dashed => {
            let mut line = corners.to_vec();
            line.push(corners[0]);
            painter.extend(crate::edit::overlay::paint::clipped_dashes(painter.clip_rect(), &line, Stroke::new(1.0, ink), 3.0, 2.0));
        }
        Frame::Brackets => {
            let arm = 7.0;
            for (corner, dx, dy) in [(corners[0], 1.0, 1.0), (corners[1], -1.0, 1.0), (corners[2], -1.0, -1.0), (corners[3], 1.0, -1.0)] {
                painter.line_segment([corner + vec2(dx * arm, 0.0), corner], stroke);
                painter.line_segment([corner, corner + vec2(0.0, dy * arm)], stroke);
            }
        }
        // The gallery has no style with only an edge (that look is the phase's of a cross-functional flowchart).
        Frame::Open | Frame::Edge => {}
    }
    let band = 8.0;
    if style.strip {
        let y = inner.top() + band;
        painter.line_segment([pos2(inner.left(), y), pos2(inner.right(), y)], Stroke::new(1.0, ink));
    }
    // The heading: a short bar in the strip's place, at the left or in the middle.
    let bar = vec2(16.0, 2.5);
    let at_y = inner.top() + band / 2.0 - bar.y / 2.0 + if style.strip { 0.0 } else { 1.5 };
    let x = if style.centred { inner.center().x - bar.x / 2.0 } else { inner.left() + 4.0 };
    painter.rect_filled(Rect::from_min_size(pos2(x, at_y), bar), 1.0, ink);
}

/// A tile's place and response: pressed by the pointer or by Enter while it can be used.
fn allocate(ui: &mut Ui, size: egui::Vec2, enabled: bool, current: bool, name: &str) -> (Rect, egui::Response) {
    let (r, resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    widgets::name_toggle(&resp, enabled, current, name);
    (r, resp)
}

/// The rows of the Margins menu for a page of `units`: the nine lengths the spec gives, in millimetres or in inches.
fn margin_items(units: Units) -> &'static [Ctl] {
    match units {
        Units::Metric => CONTAINER_MARGIN_ITEMS_METRIC,
        Units::Us => CONTAINER_MARGIN_ITEMS_US,
    }
}

/// The units of the page on view, which choose the lengths the Margins menu lists; US with no page.
fn page_units(app: &DiacraftApp) -> Units {
    app.session.document().map_or(Units::Us, |doc| app.page_on_view().map_or(Units::Us, |page| Units::of_page(doc, page)))
}

/// The Margins menu of the Container Format tab: the nine lengths of the page's units, the one every container selected has marked.
pub(crate) fn margins_menu(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx) {
    for item in margin_items(page_units(app)) {
        crate::ribbon::controls::menu_row(app, ui, cx, item);
    }
}

/// The gallery's tiles in a menu, under a control: a press on one sends the control's command with its style. The Insert tab's control adds a container (`window.containerAdd`); the
/// Container Format tab's changes the look of the containers selected (`window.containerDo`), and marks the one they have. The older styles come first, then the designs.
///
/// The older styles' tiles are drawn here in the theme's colours from the engine's table (`diacraft_engine::draw::container::GALLERY`); the
/// designs' tiles are pictures of the designs themselves, drawn by the renderer from `draw::container::design_sample` when the gallery first
/// opens at a screen's scale and then kept. No picture file is in the program. The keyboard walks the tiles (the menu's arrows), and Enter
/// chooses the one that has the focus.
pub(crate) fn style_menu(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, ctl: &Ctl) {
    let adds = ctl.command == Some("window.containerAdd");
    let enabled = ctl.command.is_some_and(|c| app.command_enabled(c).is_ok());
    let current: Option<String> = if adds {
        None
    } else {
        app.ui.container.containers.first().filter(|_| app.ui.container.containers.len() == 1).and_then(|f| f.style.clone())
    };
    let designs_enabled = enabled && (adds || app.ui.container.containers.iter().all(|f| f.takes_designs));
    let choice = Choice { ctl, adds };
    widgets::dim_heading(ui, &cx.t, tc!("ribbon", "Styles"));
    for row in GALLERY.chunks(COLUMNS) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for style in row {
                let marked = current.as_deref() == Some(style.id);
                let (r, resp) = allocate(ui, TILE, enabled, marked, style.name);
                paint_style(ui.painter(), &cx.t, r, style, enabled);
                rings(ui.painter(), &cx.t, r, marked || (resp.hovered() && enabled), false, resp.has_focus());
                app.note(format!("menu.container.{}", style.id), r, enabled);
                let resp = resp.menu_tip(style.name);
                choice.offer(app, ui, &resp, enabled, style.id);
                if resp.clicked() && enabled {
                    choice.press(app, ui, style.id);
                }
            }
        });
        ui.add_space(GAP / 2.0);
    }
    ui.add_space(2.0);
    widgets::dim_heading(ui, &cx.t, tc!("ribbon", "Designs"));
    // The pixels a tile takes on this screen, so that a picture is as sharp as the screen is.
    let pixels = (DESIGN_TILE.x * ui.ctx().pixels_per_point()).round().clamp(32.0, 512.0) as u32;
    let pictures = app.design_tiles(ui.ctx(), pixels);
    let mut tiles = DESIGNS.iter().zip(pictures).peekable();
    while tiles.peek().is_some() {
        let row: Vec<(&DesignSpec, Option<TextureHandle>)> = tiles.by_ref().take(DESIGN_COLUMNS).collect();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for (design, picture) in row {
                let tile = DesignTile { choice: &choice, design, picture, enabled: designs_enabled, current: current.as_deref() == Some(design.id) };
                design_tile(app, ui, cx, tile);
            }
        });
        ui.add_space(GAP / 2.0);
    }
}

/// One design's tile: its picture, quiet when a design cannot be put on what is selected.
fn design_tile(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, tile: DesignTile<'_>) {
    let DesignTile { choice, design, picture, enabled, current } = tile;
    let (r, resp) = allocate(ui, DESIGN_TILE, enabled, current, design.name);
    let t = &cx.t;
    ui.painter().rect_filled(r, CornerRadius::same(3), t.input_fill);
    let inner = r.shrink(1.0);
    match picture {
        Some(picture) if enabled => {
            ui.painter().image(picture.id(), inner, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), t.picture_tint);
        }
        // A quiet tile shows no design, only the quiet fill, as the Themes tiles do.
        _ => {
            ui.painter().rect_filled(inner, CornerRadius::same(2), t.icon_fill_disabled);
        }
    }
    rings(ui.painter(), t, r, current, resp.hovered() && enabled, resp.has_focus());
    app.note(format!("menu.container.{}", design.id), r, enabled);
    let words = if enabled { design.name.to_owned() } else { tc!("ribbon", "{name} (not for the shape selected)").replace("{name}", design.name) };
    let resp = resp.menu_tip(words);
    choice.offer(app, ui, &resp, enabled, design.id);
    if resp.clicked() && enabled {
        choice.press(app, ui, design.id);
    }
}

/// The width the gallery's menu needs, in points.
pub(crate) const fn menu_width() -> f32 {
    let older = COLUMNS as f32 * TILE.x + (COLUMNS as f32 - 1.0) * GAP;
    let designs = DESIGN_COLUMNS as f32 * DESIGN_TILE.x + (DESIGN_COLUMNS as f32 - 1.0) * GAP;
    (if older > designs { older } else { designs }) + 16.0
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/features/container/tests.rs"]
mod tests;
