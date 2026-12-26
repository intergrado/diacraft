//! The Format Shape pane's transparency, gradient, pattern, line and shadow controls.
//!
//! Fill has No fill, Solid fill, Gradient fill and Pattern fill, each with its fields: for Gradient the layout, the angle or the origin, a bar
//! with a handle for each stop, Add stop and Remove stop, and the stop's colour, position and transparency; for Pattern the 23
//! [`PATTERNS`], the colour of the marks and between them, and the transparency. Line follows R13 and the Effects tab's Shadow section R14;
//! Reflection, Glow and Soft Edges are `effect_fields.rs`, and 3-D Format and 3-D Rotation `effect_3d.rs`. Every control sends one command
//! (`format.shape`, `format.gradient`, `format.shadow`) and the page shows it at once; a slider is shown on the page while dragged and is one
//! undo step (`DiacraftApp::live_send`), and a number field sends on Enter (`fields.rs`). The pattern swatches are our own artwork, and the
//! lists' words are ours where says the lists are not described.

mod colour_words;
mod controls;
mod gradient;
mod swatches;
mod words;

pub(in crate::panes) use colour_words::ColourBox;
pub(in crate::panes) use controls::ChoiceList;
use controls::{PercentSlider, TransparencyRow};
use swatches::{paint_bar, paint_pattern};
use words::{ARROW_SIZES, CAPS, COMPOUNDS, DIRECTIONS, KINDS, PATTERNS, PRESET_NAMES, RADIAL_ORIGINS};

use diacraft_engine::formatting::{GradientLook, GradientTarget, SHADOW_PRESETS};
use diacraft_i18n::{filled, nc_, tc, tl};
use egui::{CornerRadius, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::features::format::Mix;
use crate::features::format_fx::PaintKind;
use crate::help::ScreenTips as _;
use crate::panes::fields::{Field, Target, label_column};
use crate::panes::measure::number_text;
use crate::ribbon::controls::Cx;
use crate::ribbon::palette::{WIDTH as PALETTE_WIDTH, colour_menu};
use crate::ribbon::pickers;
use crate::ribbon::spec::{self, Caption, Ctl, Palette};
use crate::stencils::{Kind as StencilKind, MasterInfo, PatternUse};
use crate::window::i18n::{ribbon_label, ribbon_label_in};
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, paint_button_bg};

impl DiacraftApp {
    /// What is under the **Fill** radios for the kind the shapes have.
    pub(super) fn fill_details(&mut self, ui: &mut Ui, t: &Tokens, enabled: bool) {
        match self.fill_kind_mix() {
            Mix::One(PaintKind::Solid) => {
                let what = ("FillColorGallery", "format.shape", ColourBox::Fill, Some(nc_!("ribbon", "No Fill")));
                self.colour_swatch(ui, t, tc!("ribbon", "Color"), "pane.format.fill.colour", enabled, what);
                self.transparency_row(
                    ui,
                    t,
                    TransparencyRow {
                        label: tc!("ribbon", "Transparency"),
                        name: "pane.format.fill.transparency",
                        mix: self.fill_transparency_mix(),
                        enabled,
                        key: "fill_transparency",
                    },
                );
            }
            Mix::One(PaintKind::Gradient) => self.gradient_editor(ui, t, GradientTarget::Fill, enabled),
            Mix::One(PaintKind::Pattern) => self.pattern_editor(ui, t, enabled),
            Mix::Mixed => dim_note(ui, t, tl!("The shapes differ: pick a type to give them all one.")),
            Mix::One(PaintKind::None) | Mix::Nothing => {}
        }
    }

    /// What is under the **Line** radios for the kind the shapes have: the colour (or the gradient) and the transparency.
    pub(super) fn line_details(&mut self, ui: &mut Ui, t: &Tokens, enabled: bool) {
        match self.line_kind_mix() {
            Mix::One(PaintKind::Solid) => {
                let what = ("LineColorGallery", "format.shape", ColourBox::Line, Some(nc_!("ribbon", "No Line")));
                self.colour_swatch(ui, t, tc!("ribbon", "Color"), "pane.format.line.colour", enabled, what);
                self.transparency_row(
                    ui,
                    t,
                    TransparencyRow {
                        label: tc!("ribbon", "Transparency"),
                        name: "pane.format.line.transparency",
                        mix: self.line_transparency_mix(),
                        enabled,
                        key: "line_transparency",
                    },
                );
            }
            Mix::One(PaintKind::Gradient) => self.gradient_editor(ui, t, GradientTarget::Line, enabled),
            Mix::Mixed => dim_note(ui, t, tl!("The shapes differ: pick a type to give them all one.")),
            _ => {}
        }
    }

    /// The line's compound type.
    pub(super) fn compound_type(&mut self, ui: &mut Ui, t: &Tokens, enabled: bool) {
        let compound = match self.compound_mix() {
            Mix::One(n) => COMPOUNDS.get(usize::from(n)).map(|(_, name)| ribbon_label(name).to_owned()),
            _ => None,
        };
        let items: Vec<(String, Value)> = COMPOUNDS.iter().map(|(word, name)| (ribbon_label(name).to_owned(), json!({"compound": word}))).collect();
        self.choice_list(
            ui,
            t,
            ChoiceList {
                label: tl!("Compound type"),
                name: "pane.format.line.compound",
                shown: compound,
                items: &items,
                command: "format.shape",
                enabled,
            },
        );
    }

    /// The line's cap type.
    pub(super) fn cap_type(&mut self, ui: &mut Ui, t: &Tokens, enabled: bool) {
        let cap = match self.cap_mix() {
            Mix::One(n) => CAPS.get(usize::from(n)).map(|(_, name)| ribbon_label_in("line.cap", name).to_owned()),
            _ => None,
        };
        let items: Vec<(String, Value)> =
            CAPS.iter().map(|(word, name)| (ribbon_label_in("line.cap", name).to_owned(), json!({"line_cap": word}))).collect();
        self.choice_list(
            ui,
            t,
            ChoiceList { label: tl!("Cap type"), name: "pane.format.line.cap", shown: cap, items: &items, command: "format.shape", enabled },
        );
    }

    /// Begin Arrow size or End Arrow size: a list of the size classes of a line end, Medium by default.
    pub(super) fn arrow_size(&mut self, ui: &mut Ui, t: &Tokens, enabled: bool, begin: bool) {
        let (label, name, mix, key) = if begin {
            (tl!("Begin Arrow size"), "pane.format.line.begin_size", self.begin_arrow_size_mix(), "begin_arrow_size")
        } else {
            (tl!("End Arrow size"), "pane.format.line.end_size", self.end_arrow_size_mix(), "end_arrow_size")
        };
        let shown = match mix {
            Mix::One(n) => ARROW_SIZES.get(usize::try_from(n).unwrap_or(usize::MAX)).map(|name| ribbon_label(name).to_owned()),
            _ => None,
        };
        let items: Vec<(String, Value)> =
            ARROW_SIZES.iter().enumerate().map(|(n, name)| (ribbon_label(name).to_owned(), json!({ key: n }))).collect();
        self.choice_list(ui, t, ChoiceList { label, name, shown, items: &items, command: "format.shape", enabled });
    }

    // ---------------------------------------------------------------------------------------------------- transparency

    /// The colours of a pane's slider: the rail is the input border's grey and what is passed is the accent, so that both show on the pane's own ground (egui paints the
    /// rail in the fill of an idle widget, which the theme makes the pane's white).
    pub(crate) fn slider_colours(ui: &mut Ui, t: &Tokens) {
        let widgets = &mut ui.visuals_mut().widgets;
        for state in [&mut widgets.inactive, &mut widgets.hovered, &mut widgets.active, &mut widgets.noninteractive] {
            state.bg_fill = t.input_border;
        }
        ui.visuals_mut().selection.bg_fill = t.accent;
    }

    /// What a changed slider sends: while it is dragged, or in the frame the pointer lets go (the last move of a drag can come in it, and egui no
    /// longer calls it dragged), the live preview (`live_send`: one undo step for the drag), else one command of its own.
    pub(super) fn slider_send(&mut self, resp: &egui::Response, name: &str, command: &str, params: &Value) {
        if resp.changed() && (resp.dragged() || resp.drag_stopped()) {
            self.live_send(name, command, params);
        } else if resp.changed() {
            self.live_end();
            if let Err(e) = self.execute(command, params) {
                self.say_failure(&e);
            }
        }
        if resp.drag_stopped() {
            self.live_end();
        }
    }

    // ---------------------------------------------------------------------------------------------------- colours

    /// A colour control: a swatch of the colour the selection has that opens a palette whose choice is sent as `param` of `command`. `home` is the Home tab's control whose
    /// palette it draws again.
    pub(super) fn colour_swatch(
        &mut self,
        ui: &mut Ui,
        t: &Tokens,
        label: &str,
        name: &str,
        enabled: bool,
        what: (&str, &'static str, ColourBox, Option<&'static str>),
    ) {
        let (home, command, colour, none) = what;
        let key = colour.key();
        let Some(ctl) = spec::home_control(home) else { return };
        let mut control: Ctl = *ctl;
        control.command = Some(command);
        // A colour of the theme and Use Default are for the fill and the line (`format.shape`); the colour of a gradient stop, between the marks of a pattern or of a shadow is a fixed one.
        let themed = command == "format.shape" && matches!(key, "fill" | "line");
        control.palette = Some(Palette {
            key,
            none: none.map(|text| Caption { text, confirmed: false }),
            more: Caption { text: nc_!("ribbon", "More Colors..."), confirmed: false },
            default: Caption { text: nc_!("ribbon", "Use Default"), confirmed: false },
            themed,
            keyed: false,
        });
        let Some(palette) = control.palette else { return };
        let current = pickers::bar_colour(self, &control).unwrap_or(Mix::Nothing);
        ui.horizontal(|ui| {
            label_column(ui, t, label, enabled);
            let (rect, resp) = ui.allocate_exact_size(vec2(56.0, 22.0), if enabled { Sense::click() } else { Sense::hover() });
            widgets::name_button(&resp, enabled, &colour.words());
            paint_button_bg(ui, rect, &resp, enabled, false, t, 3);
            let swatch = rect.shrink2(vec2(4.0, 4.0));
            match &current {
                Mix::One(Some(diacraft_engine::formatting::Rgb(r, g, b))) => {
                    ui.painter().rect_filled(swatch, CornerRadius::same(2), theme::document_colour(*r, *g, *b));
                    ui.painter().rect_stroke(swatch, CornerRadius::same(2), Stroke::new(1.0, t.input_border), StrokeKind::Inside);
                }
                other => pickers::paint_bar(ui.painter(), swatch, other, t, enabled),
            }
            self.note(name.to_owned(), rect, enabled);
            let resp = resp.screen_tip(if enabled { tl!("Pick a color") } else { tl!("Not available") });
            let cx = Cx { t: *t, tab: "pane" };
            if enabled {
                egui::Popup::menu(&resp).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
                    ui.set_width(PALETTE_WIDTH);
                    colour_menu(self, ui, cx, &control, palette);
                });
            }
        });
    }

    /// The palette of the colour of the stop `stop` sends `stop_color` (`line_stop_color` for the line's gradient) of `format.gradient`.
    fn stop_colour(&mut self, ui: &mut Ui, t: &Tokens, target: GradientTarget, stop: usize, enabled: bool) {
        let name = match target {
            GradientTarget::Fill => "pane.format.fill.gradient.stop.colour",
            GradientTarget::Line => "pane.format.line.gradient.stop.colour",
        };
        self.colour_swatch(
            ui,
            t,
            tc!("ribbon", "Color"),
            name,
            enabled,
            ("FillColorGallery", "format.gradient", ColourBox::GradientStop(target, stop), None),
        );
    }

    // ---------------------------------------------------------------------------------------------------- lists

    /// Sends `command` (a window `format.*` command) with `params` for the selection and says why it was refused.
    pub(super) fn pane_send(&mut self, command: &str, params: Value) {
        if let Err(e) = self.execute(command, &params) {
            self.say_failure(&e);
        }
    }

    // ---------------------------------------------------------------------------------------------------- gradients

    /// The gradient's controls: layout, angle or origin, the bar with its stops, and the stop selected.
    fn gradient_editor(&mut self, ui: &mut Ui, t: &Tokens, target: GradientTarget, enabled: bool) {
        let held = match self.gradient_mix(target) {
            Mix::One(Some(g)) => g,
            Mix::Mixed => {
                dim_note(ui, t, tl!("The gradients of the shapes differ: change one setting to give them all the same."));
                return;
            }
            _ => return,
        };
        let selected = self.gradient_layout(ui, t, target, &held, enabled);
        self.gradient_add_remove(ui, target, &held, enabled);
        self.gradient_stop_selected(ui, t, target, &held, selected, enabled);
    }

    /// The bar: the gradient as it is painted from the first stop to the last, with a handle under each stop. A press on a handle selects the stop.
    fn gradient_bar(&mut self, ui: &mut Ui, t: &Tokens, target: GradientTarget, g: &GradientLook, enabled: bool) {
        let name = base(target);
        let selected = self.selected_stop(g.stops.len());
        let width = (ui.available_width() - 14.0).max(60.0);
        let (rect, resp) = ui.allocate_exact_size(vec2(width, 40.0), Sense::hover());
        self.note(format!("{name}.bar"), rect, enabled);
        let bar = Rect::from_min_size(rect.min + vec2(6.0, 2.0), vec2(width - 12.0, 20.0));
        paint_bar(ui.painter(), bar, g, t, enabled);
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, enabled, tc!("ribbon", "Gradient")));
        for (n, stop) in g.stops.iter().enumerate() {
            let x = bar.left() + bar.width() * stop.position as f32;
            let handle = Rect::from_center_size(pos2(x, bar.bottom() + 9.0), vec2(14.0, 14.0));
            let id = ui.scope_id().with((name, "stop", n));
            let r = ui.interact(handle, id, if enabled { Sense::click() } else { Sense::hover() });
            let number = (n + 1).to_string();
            // i18n: A stop of a gradient is a point of it that has a colour. {n} is its number.
            widgets::name_toggle(&r, enabled, n == selected, &tl!("Stop {n}").replace("{n}", &number));
            let painter = ui.painter();
            let triangle = vec![pos2(x, bar.bottom() + 1.0), pos2(x - 6.0, bar.bottom() + 8.0), pos2(x + 6.0, bar.bottom() + 8.0)];
            painter.add(egui::Shape::convex_polygon(
                triangle,
                t.input_fill,
                Stroke::new(if n == selected { 2.0 } else { 1.0 }, if n == selected { t.accent } else { t.input_border }),
            ));
            let swatch = Rect::from_center_size(pos2(x, bar.bottom() + 14.5), vec2(11.0, 8.0));
            painter.rect_filled(swatch, CornerRadius::same(1), theme::document_colour(stop.colour.0, stop.colour.1, stop.colour.2));
            painter.rect_stroke(
                swatch,
                CornerRadius::same(1),
                Stroke::new(if n == selected { 2.0 } else { 1.0 }, if n == selected { t.accent } else { t.input_border }),
                StrokeKind::Outside,
            );
            self.note(format!("{name}.stop.{n}"), handle, enabled);
            if r.clicked() && enabled {
                self.ui.panes.format.fx.stop = n;
            }
            // i18n: The tip of a stop of a gradient: its number, and how far along the bar it is.
            let tip = filled(tl!("Stop {n}: {percent}%"), &[("n", &number), ("percent", &number_text(stop.position * 100.0))]);
            r.screen_tip(tip);
        }
    }

    // ---------------------------------------------------------------------------------------------------- patterns

    /// The pattern fill's controls: the grid of patterns, the colour of the marks and the colour between them, and the transparency.
    fn pattern_editor(&mut self, ui: &mut Ui, t: &Tokens, enabled: bool) {
        let now = match self.pattern_fill_mix() {
            Mix::One(n) => Some(n),
            _ => None,
        };
        let fore = match self.fill_mix() {
            Mix::One(Some(rgb)) => rgb,
            _ => diacraft_engine::formatting::Rgb(0, 0, 0),
        };
        let back = match self.background_mix() {
            Mix::One(Some(rgb)) => rgb,
            _ => diacraft_engine::formatting::Rgb(255, 255, 255),
        };
        let columns = 6;
        let cell = 30.0;
        for row in PATTERNS.chunks(columns) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for (number, label) in row {
                    let (rect, resp) = ui.allocate_exact_size(vec2(cell, cell), if enabled { Sense::click() } else { Sense::hover() });
                    let label = ribbon_label_in("ribbon.fill", label);
                    widgets::name_toggle(&resp, enabled, now == Some(u32::from(*number)), label);
                    let marked = now == Some(u32::from(*number));
                    let painter = ui.painter();
                    paint_pattern(painter, rect.shrink(1.0), *number, fore, back, t, enabled);
                    painter.rect_stroke(
                        rect,
                        CornerRadius::same(2),
                        Stroke::new(if marked { 2.0 } else { 1.0 }, if marked { t.accent } else { t.input_border }),
                        StrokeKind::Inside,
                    );
                    self.note(format!("pane.format.fill.pattern.{number}"), rect, enabled);
                    let resp = resp.screen_tip(label);
                    if resp.clicked() && enabled {
                        self.ui.panes.format.fx.pattern = *number;
                        self.pane_send("format.shape", json!({"fill_pattern": number}));
                    }
                }
            });
            ui.add_space(2.0);
        }
        self.pattern_masters(ui, t, enabled, columns, cell);
        let foreground = ("FillColorGallery", "format.shape", ColourBox::PatternForeground, None);
        // i18n: The colour of the marks of a pattern.
        let marks = tl!("Foreground");
        self.colour_swatch(ui, t, marks, "pane.format.fill.colour", enabled, foreground);
        let background = ("FillColorGallery", "format.shape", ColourBox::PatternBackground, None);
        // i18n: The colour between the marks of a pattern.
        let between = tl!("Background");
        self.colour_swatch(ui, t, between, "pane.format.fill.background", enabled, background);
        self.transparency_row(
            ui,
            t,
            TransparencyRow {
                label: tc!("ribbon", "Transparency"),
                name: "pane.format.fill.transparency",
                mix: self.fill_transparency_mix(),
                enabled,
                key: "fill_transparency",
            },
        );
    }

    /// The pattern masters of `kind` of the open stencils of DiaCraft's own, in the order of the Shapes window's list, each once (the Extras specs' S-R7: the patterns of an
    /// open stencil join the end of the list, and leave it when the stencil is closed), and after each stencil's masters its patterns that are no shape to drop (the
    /// garden tiles). A stencil opened from a file is not offered: `format.shape` names a built-in master.
    pub(crate) fn open_patterns(&mut self, kind: PatternUse) -> Vec<MasterInfo> {
        let list = self.stencil_list();
        let mut seen = std::collections::HashSet::new();
        list.iter()
            .filter(|s| s.kind == StencilKind::Normal && s.builtin)
            .flat_map(|s| s.masters.iter().chain(s.patterns.iter()))
            .filter(|m| m.pattern == Some(kind) && m.stencil.is_none() && seen.insert(m.id.clone()))
            .cloned()
            .collect()
    }

    /// The fill patterns of the open stencils, after the grid of numbered ones: a tile for each, drawn from the master, which `format.shape` puts on the shapes by its id.
    /// The tile of the pattern every shape selected has is marked.
    fn pattern_masters(&mut self, ui: &mut Ui, t: &Tokens, enabled: bool, columns: usize, cell: f32) {
        let masters = self.open_patterns(PatternUse::Fill);
        if masters.is_empty() {
            return;
        }
        let now = match self.pattern_master_mix(GradientTarget::Fill) {
            Mix::One(Some(name)) => Some(name),
            _ => None,
        };
        for row in masters.chunks(columns) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for master in row {
                    let (rect, resp) = ui.allocate_exact_size(vec2(cell, cell), if enabled { Sense::click() } else { Sense::hover() });
                    let marked = now.as_deref() == Some(master.name.as_str());
                    widgets::name_toggle(&resp, enabled, marked, &master.name);
                    let art = self.art_of(ui.ctx(), master);
                    let painter = ui.painter();
                    painter.rect_filled(rect.shrink(1.0), CornerRadius::same(2), t.stencil_fill);
                    crate::stencils::shapes_window::paint_art(painter, rect.shrink(1.0), &art, t, enabled);
                    painter.rect_stroke(
                        rect,
                        CornerRadius::same(2),
                        Stroke::new(if marked { 2.0 } else { 1.0 }, if marked { t.accent } else { t.input_border }),
                        StrokeKind::Inside,
                    );
                    self.note(format!("pane.format.fill.pattern.master.{}", master.id), rect, enabled);
                    let resp = resp.screen_tip(&master.name);
                    if resp.clicked() && enabled {
                        self.pane_send("format.shape", json!({"fill_pattern_master": master.id}));
                    }
                }
            });
            ui.add_space(2.0);
        }
    }

    // ---------------------------------------------------------------------------------------------------- shadow

    /// The **Shadow** group of the Effects tab: Presets, Color, Transparency, Size, Blur, Angle and Distance. The fields are quiet while the shapes have no shadow.
    pub(super) fn shadow_section(&mut self, ui: &mut Ui, t: &Tokens, selected: bool) {
        let mix = self.shadow_mix();
        let has = matches!(mix, Mix::One(Some(_)) | Mix::Mixed);
        let items: Vec<(String, Value)> =
            SHADOW_PRESETS.iter().zip(PRESET_NAMES).map(|(word, name)| (ribbon_label(name).to_owned(), json!({"preset": word}))).collect();
        let shown = match &mix {
            Mix::One(None) => Some(tc!("ribbon", "No Shadow").to_owned()),
            Mix::One(Some(s)) => Some(ribbon_label_in("effect.preset", preset_name(s)).to_owned()),
            Mix::Mixed | Mix::Nothing => None,
        };
        let presets = ChoiceList {
            label: tl!("Presets"),
            name: "pane.format.shadow.presets",
            shown,
            items: &items,
            command: "format.shadow",
            enabled: selected,
        };
        self.choice_list(ui, t, presets);
        let enabled = selected && has;
        let shadow = match &mix {
            Mix::One(Some(s)) => Some(s.clone()),
            _ => None,
        };
        let colour = ("FillColorGallery", "format.shadow", ColourBox::Shadow, None);
        self.colour_swatch(ui, t, tc!("ribbon", "Color"), "pane.format.shadow.colour", enabled, colour);
        let shapes = self.format_target();
        let field = |app: &mut DiacraftApp, ui: &mut Ui, label: &str, name: &str, shown: Option<String>| {
            let target = shapes.as_ref().map(|(page, ids)| Target { page: *page, ids });
            app.pane_field(ui, t, Field { label, name, shown, enabled, why_not: Some(tl!("The shapes have no shadow: pick a preset")), target });
        };
        let transparency = shadow.as_ref().map(|s| format!("{}%", number_text(s.transparency)));
        field(self, ui, tc!("ribbon", "Transparency"), "pane.format.shadow.transparency", transparency);
        let mut value = shadow.as_ref().map_or(0.0, |s| s.transparency);
        self.percent_slider(
            ui,
            t,
            PercentSlider {
                name: "pane.format.shadow.transparency.slider",
                value: &mut value,
                enabled,
                command: "format.shadow",
                param: "transparency",
                extra: "",
            },
        );
        field(self, ui, tc!("ribbon", "Size"), "pane.format.shadow.size", shadow.as_ref().map(|s| format!("{}%", number_text(s.size))));
        field(self, ui, tl!("Blur"), "pane.format.shadow.blur", shadow.as_ref().map(|s| format!("{} pt", number_text(s.blur))));
        field(self, ui, tl!("Angle"), "pane.format.shadow.angle", shadow.as_ref().map(|s| format!("{} deg", number_text(s.angle))));
        field(self, ui, tl!("Distance"), "pane.format.shadow.distance", shadow.as_ref().map(|s| format!("{} pt", number_text(s.distance))));
    }
}

fn dim_note(ui: &mut Ui, t: &Tokens, words: &str) {
    ui.add(egui::Label::new(egui::RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
    ui.add_space(2.0);
}

/// The direction a linear gradient at `degrees` runs, or `None` for another angle (the box then says Custom).
fn direction_of(degrees: f64) -> Option<&'static str> {
    if !degrees.is_finite() {
        return None;
    }
    let turned = degrees.rem_euclid(360.0);
    DIRECTIONS
        .iter()
        .find(|(_, set)| (turned - f64::from(*set)).abs() < 0.01 || (turned - f64::from(*set) - 360.0).abs() < 0.01)
        .map(|(text, _)| *text)
}

/// A gradient control's name: `pane.format.fill.gradient` or `pane.format.line.gradient`, and what follows it.
fn base(target: GradientTarget) -> &'static str {
    match target {
        GradientTarget::Fill => "pane.format.fill.gradient",
        GradientTarget::Line => "pane.format.line.gradient",
    }
}

/// The name of the preset a shadow is, or `Custom`: the starting shadow in a direction (`shape.shadow`'s presets), whatever the person has not changed since.
fn preset_name(s: &diacraft_engine::formatting::ShadowLook) -> &'static str {
    let black = s.colour == diacraft_engine::formatting::Rgb(0, 0, 0);
    let plain = black && (s.transparency - 60.0).abs() < 0.01 && (s.size - 100.0).abs() < 0.01 && s.kind == 1;
    for (word, name) in SHADOW_PRESETS.iter().zip(PRESET_NAMES).skip(1) {
        let Some(preset) = diacraft_engine::formatting::shadow_preset(word) else { continue };
        let (angle, distance, blur) = (preset.angle.unwrap_or(0.0), preset.distance.unwrap_or(0.0), preset.blur.unwrap_or(0.0));
        let same_angle = distance == 0.0 && s.distance < 0.01 || (s.angle - angle).abs() < 0.01 && (s.distance - distance).abs() < 0.01;
        if plain && same_angle && (s.blur - blur).abs() < 0.01 {
            return name;
        }
    }
    // i18n: What a list of presets shows for an effect that no preset stands for: a shadow, a reflection, a glow, soft edges, a bevel, a material, a light or a 3-D rotation.
    nc_!("effect.preset", "Custom")
}
