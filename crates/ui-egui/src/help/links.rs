//! What a link to a ribbon control or to a command says, and showing where a control is: the label and the key are the window's own, so a
//! link follows them when they change. A click on a control of the ribbon opens its tab and outlines it for two seconds, and a click on a row of a right-click
//! menu says in the status bar which menu it is on. It never runs the command.

use diacraft_engine::command_specs;
use diacraft_help::chord::{Chord, Platform};
use diacraft_i18n::{n_, tl};
use egui::os::OperatingSystem;
use egui::{Context, CornerRadius, Id, LayerId, Order, Stroke, StrokeKind};

use super::{OUTLINE, Outline};
use crate::app::DiacraftApp;
use crate::commands::{find_ui_command, known};
use crate::ribbon::context_menus::{self, ContextMenu};
use crate::ribbon::spec::{self, Ctl, Group, Slot, Tab};
use crate::window::i18n::{RIBBON_TAB, ribbon_label, ribbon_label_in};
use crate::window::theme::Tokens;

/// What a link to a control finds: a control of the ribbon, or a row of a right-click menu that no tab holds.
pub(super) enum Found {
    Tab(OnTab),
    Menu { menu: &'static ContextMenu, ctl: &'static Ctl },
}

/// A control of the ribbon, where it is.
pub(super) struct OnTab {
    pub(super) tab: &'static Tab,
    pub(super) group: &'static Group,
    /// The control of the group's row that holds `ctl` (`ctl` itself, unless it is a row of a menu).
    pub(super) top: &'static Ctl,
    pub(super) ctl: &'static Ctl,
}

impl Found {
    /// The control the link reads: its label and its key.
    pub(super) fn ctl(&self) -> &'static Ctl {
        match self {
            Found::Tab(on_tab) => on_tab.ctl,
            Found::Menu { ctl, .. } => ctl,
        }
    }
}

impl DiacraftApp {
    /// A click on a link to a control: its tab opens and the control is outlined for two seconds, or, for a row of a right-click menu, the status bar says which menu
    /// it is on. Nothing runs.
    pub(crate) fn help_show_control(&mut self, id: &str) {
        match control(id) {
            Some(Found::Tab(found)) => self.help_outline_control(&found),
            Some(Found::Menu { menu, ctl }) => {
                // i18n: {menu} is the name of a menu with its article, as "the right-click menu of a shape".
                let said = tl!("{control} is on {menu}.").replace("{control}", ctl.caption());
                self.set_notice(&said.replace("{menu}", ribbon_label(menu.name)));
            }
            None => {}
        }
    }

    /// Opens the tab of a control and outlines it. A tab that is not showing now (a contextual tab with nothing of its own selected, the Developer tab while it is
    /// off) is said in the status bar.
    fn help_outline_control(&mut self, found: &OnTab) {
        if !spec::visible_tabs(self.tab_context()).iter().any(|t| t.id == found.tab.id) {
            // Where the control is, and why its tab is not showing.
            let said = tl!("{control} is on the {tab} tab, {why}.").replace("{control}", found.ctl.caption());
            let said = said.replace("{tab}", ribbon_label_in(RIBBON_TAB, found.tab.label));
            self.set_notice(&said.replace("{why}", diacraft_i18n::text(why_hidden(found.tab.id))));
            return;
        }
        if self.execute("window.tab", &serde_json::json!({ "tab": found.tab.label })).is_err() {
            return;
        }
        let until = self.clock.now().saturating_add(OUTLINE);
        self.ui.help.outline = Some(Outline {
            element: format!("ribbon.{}.{}", found.tab.label, found.top.id),
            fold: format!("ribbon.{}.fold.{}", found.tab.label, found.group.id),
            until,
        });
    }

    /// Draws the outline of a control a link pointed at, over what this frame drew, until its time is up.
    pub(crate) fn help_paint_outline(&mut self, ctx: &Context, t: &Tokens) {
        let Some(outline) = &self.ui.help.outline else { return };
        let now = self.clock.now();
        if now >= outline.until {
            self.ui.help.outline = None;
            return;
        }
        let rect = self.drawn_element(&outline.element).or_else(|| self.drawn_element(&outline.fold));
        let left = outline.until.saturating_sub(now);
        // The ribbon draws the tab on the next frame: ask for it, and for the one that takes the outline away.
        ctx.request_repaint_after(left);
        let Some(rect) = rect else { return };
        let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::unique("help_outline")));
        painter.rect_stroke(rect.expand(2.0), CornerRadius::same(4), Stroke::new(2.0, t.accent), StrokeKind::Outside);
        self.note("help.outline", rect.expand(2.0), true);
    }
}

/// The system as the help's keys name it.
fn platform(os: OperatingSystem) -> Platform {
    match os {
        OperatingSystem::Mac => Platform::Mac,
        OperatingSystem::Windows => Platform::Windows,
        _ => Platform::Linux,
    }
}

/// The controls of a group with the control of its row each is in, the rows of menus too, and the launcher.
pub(super) fn controls_of(group: &'static Group) -> Vec<(&'static Ctl, &'static Ctl)> {
    fn inside(top: &'static Ctl, ctl: &'static Ctl, out: &mut Vec<(&'static Ctl, &'static Ctl)>) {
        out.push((top, ctl));
        for item in ctl.items {
            inside(top, item, out);
        }
    }
    let mut out = Vec::new();
    for slot in group.slots {
        match slot {
            Slot::Big(c) | Slot::Gallery(c) => inside(c, c, &mut out),
            Slot::Stack(cs) => cs.iter().for_each(|c| inside(c, c, &mut out)),
            Slot::Rows(rows) => rows.iter().flat_map(|r| r.iter()).for_each(|c| inside(c, c, &mut out)),
        }
    }
    if let Some(launcher) = &group.launcher {
        inside(launcher, launcher, &mut out);
    }
    out
}

/// The control of the ribbon with this id, the first in the order of the tabs.
fn on_tab(id: &str) -> Option<OnTab> {
    for tab in spec::all_tabs() {
        for group in tab.groups {
            if let Some((top, ctl)) = controls_of(group).into_iter().find(|(_, c)| c.id == id) {
                return Some(OnTab { tab, group, top, ctl });
            }
        }
    }
    None
}

/// The control with this id: one of the ribbon, else a row of a right-click menu.
pub(super) fn control(id: &str) -> Option<Found> {
    on_tab(id).map(Found::Tab).or_else(|| context_menus::row(id).map(|(menu, ctl)| Found::Menu { menu, ctl }))
}

/// The name a `ctl:` link to `id` reads as, or `None` where the link finds nothing and reads as plain words.
pub fn link_label(id: &str) -> Option<&'static str> {
    control(id).map(|found| found.ctl().label)
}

/// A key written as the window writes keys everywhere else (`Ctrl+Shift+Z`; on a Mac the signs where the faces have them, else `Shift+Cmd+Z`), from the
/// registry's way of writing it.
pub(super) fn key_text(ctx: &Context, key: &str) -> String {
    match crate::commands::shortcuts::parse(key) {
        Some(shortcut) => crate::commands::shortcuts::shown_key(ctx, &shortcut),
        None => Chord::parse(key).map_or_else(|| key.to_owned(), |chord| chord.display(platform(ctx.os()))),
    }
}

fn with_key(ctx: &Context, label: &str, key: Option<&str>) -> String {
    match key {
        Some(key) => format!("{label} ({})", key_text(ctx, key)),
        None => label.to_owned(),
    }
}

/// What a link to the control `ctl` says: its label, and its key in brackets.
pub(super) fn control_text(ctx: &Context, web: bool, ctl: &Ctl) -> String {
    let key = ctl.command.and_then(|command| crate::commands::shortcuts::key_for(ctx.os(), web, command, ctl.args));
    with_key(ctx, ctl.caption(), key)
}

/// The label of the command `id`, engine's or window's, in the window's language.
pub(super) fn command_label(id: &str) -> Option<&'static str> {
    let label = match find_ui_command(id) {
        Some(command) => Some(command.label),
        None => command_specs().iter().find(|c| c.id == id).map(|c| c.label),
    };
    label.map(crate::commands::label::command_label)
}

/// What a link to the command `id` says.
pub(super) fn command_text(ctx: &Context, web: bool, id: &str) -> Option<String> {
    if !known(id) {
        return None;
    }
    let label = command_label(id)?;
    Some(with_key(ctx, label, crate::commands::shortcuts::key_for(ctx.os(), web, id, "")))
}

/// Why the tab `id` is not on the tab row.
fn why_hidden(id: &str) -> &'static str {
    match id {
        "TabDeveloper" => n_!("which is turned off (File, Options, Customize Ribbon turns it on)"),
        "TabOrgChart" => n_!("which shows while the drawing holds an organization chart"),
        "TabCrossFunctionalFlowchart" => n_!("which shows while the page has swimlanes"),
        "TabFormat" => n_!("which shows while a container is selected"),
        "TabShapeSheetDesign" => n_!("which shows while a ShapeSheet window has the focus"),
        _ => n_!("which is not showing now"),
    }
}
