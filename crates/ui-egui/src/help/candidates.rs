//! What the title bar's search box can list: every ribbon control that does something, on
//! any tab (a hidden or a contextual one too), with the rows of its menus and the dialog launchers, and every registered command no control reaches that a person can run
//! with nothing typed. A control with no command, a query, a command that needs a value and a command for programs alone are not listed. The list is made once, in English;
//! what is shown and compared of a row is looked up in the window's language when it is used.

use std::collections::HashSet;
use std::sync::OnceLock;

use diacraft_engine::command_specs;
use diacraft_i18n::Lang;

use super::generated::runnable;
use crate::commands::label::command_label;
use crate::commands::{known, ui_commands};
use crate::ribbon::spec::{self, Body, Ctl, Group, Kind, Slot, Tab};
use crate::window::i18n::{RIBBON_TAB, ribbon_label_in};

/// The commands of the File view that the window runs for a person, with its own dialogs and views: they are listed though the engine asks for a path.
const FILE_COMMANDS: [&str; 5] = ["file.new", "window.openView", "file.save", "file.save_as", "file.print"];

/// Commands that are not listed though their parameters may be left out: with nothing typed they do nothing a person meant, or they are for programs.
const NOT_LISTED: [&str; 44] = [
    // The window opens files through the Open view (`window.openView`), and a program gives the path.
    "file.open",
    // The window's own AutoCorrect Options (`window.autoCorrectOptions`) is the one a person means.
    "autocorrect.options",
    // Run with nothing, these change nothing or ask for a value (a size, a scale, a colour, cells, shapes, a value of a simulation).
    "page.size",
    "page.scale",
    "page.paper",
    "page.spacing",
    "page.set_routing",
    "page.ruler_grid",
    "page.design_background_color",
    "document.next_format",
    "sheet.set_cells",
    "edit.selectByType",
    "edit.paste_external",
    "simulation.set",
    // For programs and the window's own plumbing.
    "window.settings.set",
    "window.search",
    "window.keyTips",
    "window.templateDetail",
    "window.sheetClose",
    "window.quickAccess",
    "window.simulationPace",
    // They need a value only a program gives: a guide, a dictionary file, masters, a colour, a sample, a style.
    "guide.delete",
    "language.add_dictionary",
    "stencil.copy",
    "window.colorsDialog",
    "window.masterProperties",
    "window.sampleDetail",
    "window.screentipStyle",
    // What they make is for a program: the window shows neither the master nor the stencil.
    "master.new",
    "stencil.new",
    // Run with nothing they change nothing: the window's own dialogs, boxes and fields are what a person means.
    "document.protect",
    "document.set_properties",
    "file.set_print_header_footer",
    "layer.apply",
    "page.alt_text",
    "process.document_set",
    "proofing.options",
    "shape.align_shapes",
    "shapes.search",
    "window.dataField",
    "window.freeformPrecision",
    // They answer the text to a program; `clipboard.copyDrawio` and the like put it on the clipboard.
    "edit.copy_drawio",
    "edit.copy_page_excalidraw",
    "edit.copy_page_mermaid",
];

/// What choosing a candidate runs.
#[derive(Clone, Copy)]
pub(crate) enum What {
    /// A control of the ribbon (or a row of one of its menus), which the window presses as the ribbon would.
    Control { tab: &'static Tab, group: &'static Group, ctl: &'static Ctl },
    /// A command no control reaches.
    Command(&'static str),
}

/// One thing the box can list.
pub(crate) struct Candidate {
    /// The control's id, or the command's: what the list of the last run keeps.
    pub id: &'static str,
    pub label: &'static str,
    /// The tab, the group and the menus it sits in, or the command's menu path.
    pub place: Vec<&'static str>,
    pub keywords: Vec<&'static str>,
    pub description: Option<&'static str>,
    pub what: What,
    /// The menus of the ribbon a control sits in, top down.
    menus: Vec<&'static Ctl>,
    /// The keywords joined by spaces, the English text a catalog gives a row for.
    words: String,
}

impl Candidate {
    /// The label in the window's language.
    pub(crate) fn caption(&'static self) -> &'static str {
        match self.what {
            What::Control { ctl, .. } => ctl.caption(),
            What::Command(_) => command_label(self.label),
        }
    }

    /// [`Candidate::place`] in the window's language.
    pub(crate) fn place_shown(&'static self) -> Vec<&'static str> {
        match self.what {
            What::Control { tab, group, .. } => {
                [ribbon_label_in(RIBBON_TAB, tab.label), group.caption()].into_iter().chain(self.menus.iter().map(|menu| menu.caption())).collect()
            }
            What::Command(_) => self.place.iter().map(|menu| command_label(menu)).collect(),
        }
    }

    /// The words to find it by in the window's language, those of its English keywords where a catalog gives no row for them.
    pub(crate) fn keywords_shown(&'static self) -> Vec<&'static str> {
        if self.words.is_empty() {
            return Vec::new();
        }
        diacraft_i18n::context_text("tip.words", &self.words).split_whitespace().collect()
    }

    /// What it does, in the window's language.
    pub(crate) fn about(&'static self) -> Option<&'static str> {
        self.description.map(|description| diacraft_i18n::context_text("tip", description))
    }
}

/// What the words shown are made from: the catalogs and the language. What is made from them is made again when this changes.
pub(crate) fn language_now() -> (usize, Lang) {
    (std::ptr::from_ref(diacraft_i18n::catalogs()).addr(), diacraft_i18n::current())
}

/// The tips table's row of a control: its own, or its command's where the control runs it with no values of its own.
fn tip(id: &str, command: Option<&str>, args: &str) -> Option<&'static diacraft_help::tables::Tip> {
    let tips = diacraft_help::embedded().tips();
    tips.get(id).or_else(|| command.filter(|_| args.is_empty()).and_then(|c| tips.get(c)))
}

fn keywords_of(row: Option<&'static diacraft_help::tables::Tip>) -> Vec<&'static str> {
    row.map(|tip| tip.keywords.iter().map(String::as_str).collect()).unwrap_or_default()
}

/// Whether a control does anything: it runs a command, or the window makes the rows of its menu, or a row of it does.
fn built(ctl: &Ctl) -> bool {
    ctl.command.is_some_and(known) || ctl.body != Body::None || ctl.items.iter().any(built)
}

/// A control's words without the ellipsis that says it asks for more.
fn bare(label: &str) -> String {
    label.trim_end_matches("...").trim_end().to_ascii_lowercase()
}

/// The controls of a group with the menus each sits in, top down, the dialog launcher too.
fn walk(group: &'static Group, f: &mut impl FnMut(&'static Ctl, &[&'static Ctl])) {
    fn inside(ctl: &'static Ctl, menus: &mut Vec<&'static Ctl>, f: &mut impl FnMut(&'static Ctl, &[&'static Ctl])) {
        f(ctl, menus);
        if !ctl.items.is_empty() {
            menus.push(ctl);
            for item in ctl.items {
                inside(item, menus, f);
            }
            menus.pop();
        }
    }
    let mut menus = Vec::new();
    for slot in group.slots {
        match slot {
            Slot::Big(c) | Slot::Gallery(c) => inside(c, &mut menus, f),
            Slot::Stack(cs) => cs.iter().for_each(|c| inside(c, &mut menus, f)),
            Slot::Rows(rows) => rows.iter().flat_map(|r| r.iter()).for_each(|c| inside(c, &mut menus, f)),
        }
    }
    if let Some(launcher) = &group.launcher {
        inside(launcher, &mut menus, f);
    }
}

/// The ribbon's rows in ribbon order, and the commands they reach.
fn ribbon() -> (Vec<Candidate>, HashSet<&'static str>) {
    let mut out = Vec::new();
    let mut reached: HashSet<&'static str> = HashSet::new();
    // A control that stands in two places (Group on Home and on Developer) is one row, where it comes first.
    let mut seen: HashSet<(&'static str, &'static str, &'static str, usize)> = HashSet::new();
    let mut ids: HashSet<&'static str> = HashSet::new();
    for tab in spec::all_tabs() {
        for group in tab.groups {
            walk(group, &mut |ctl, menus| {
                if ctl.kind == Kind::Heading || !built(ctl) {
                    return;
                }
                if let Some(command) = ctl.command {
                    reached.insert(command);
                }
                if !seen.insert((ctl.label, ctl.command.unwrap_or(""), ctl.args, ctl.items.len())) || !ids.insert(ctl.id) {
                    return;
                }
                let tips = tip(ctl.id, ctl.command, ctl.args);
                let mut place = vec![tab.label, group.label];
                place.extend(menus.iter().map(|menu| menu.label));
                let keywords = keywords_of(tips);
                out.push(Candidate {
                    id: ctl.id,
                    label: ctl.label,
                    place,
                    words: keywords.join(" "),
                    keywords,
                    description: tips.map(|t| t.description.as_str()),
                    what: What::Control { tab, group, ctl },
                    menus: menus.to_vec(),
                });
            });
        }
    }
    (out, reached)
}

/// The commands no control reaches that a person can run: those of the File view first (the File tab comes first on the ribbon), then the others in the registry's order.
fn commands(reached: &HashSet<&'static str>, labels: &HashSet<String>) -> (Vec<Candidate>, Vec<Candidate>) {
    let engine = command_specs().iter().filter(|c| c.journal).map(|c| (c.id, c.label, c.menu, c.params));
    let window = ui_commands().map(|c| (c.id, c.label, c.menu, c.params));
    let (mut files, mut others) = (Vec::new(), Vec::new());
    for (id, label, menu, params) in engine.chain(window) {
        let file = FILE_COMMANDS.contains(&id);
        // An engine command the window runs in its own way (Copy, Group, Reverse Ends) is the window's.
        let stood_in = crate::commands::shortcuts::ENGINE_KEYS_FOR_THE_WINDOW.iter().any(|(engine, ..)| *engine == id);
        if menu.is_empty() || NOT_LISTED.contains(&id) || stood_in || reached.contains(id) || !(file || runnable(params)) {
            continue;
        }
        // The same words as a control of the ribbon: the control is the row.
        if !file && labels.contains(&bare(label)) {
            continue;
        }
        let tips = tip(id, Some(id), "");
        let keywords = keywords_of(tips);
        let candidate = Candidate {
            id,
            label,
            place: menu.to_vec(),
            words: keywords.join(" "),
            keywords,
            description: tips.map(|t| t.description.as_str()),
            what: What::Command(id),
            menus: Vec::new(),
        };
        if file { files.push(candidate) } else { others.push(candidate) }
    }
    files.sort_by_key(|c| FILE_COMMANDS.iter().position(|id| *id == c.id));
    (files, others)
}

/// Every candidate, in the order the host breaks ties in (File, then the ribbon, then the registry).
pub(crate) fn all() -> &'static [Candidate] {
    static ALL: OnceLock<Vec<Candidate>> = OnceLock::new();
    ALL.get_or_init(|| {
        let (controls, reached) = ribbon();
        let labels: HashSet<String> = controls.iter().map(|c| bare(c.label)).collect();
        let (mut files, others) = commands(&reached, &labels);
        files.extend(controls);
        files.extend(others);
        files
    })
}

/// The candidate with this id, if the window still has it.
pub(crate) fn find(id: &str) -> Option<(usize, &'static Candidate)> {
    all().iter().enumerate().find(|(_, c)| c.id == id)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/help/candidates/tests.rs"]
mod tests;
