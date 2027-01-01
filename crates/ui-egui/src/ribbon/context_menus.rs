//! Every menu a right click opens and the menu of the Quick Access Toolbar's arrow, listed once, the mini toolbar's two strips too: what a help link, F1 and the help map read as the rows of a menu. The window draws each menu from the
//! same tables (`controls::canvas_menu_rows`, `quick_access/menu.rs`, `mini_toolbar.rs`).

use diacraft_i18n::n_;

use super::mini_strip::{self, Place};
use super::spec::{self, Ctl};

/// The menus, in the order in which a row that is on several finds the first.
pub(crate) const CONTEXT_MENUS: &[ContextMenu] = &[
    ContextMenu {
        id: "MenuShape",
        // i18n: Where a button is, in the middle of a sentence: "Cut is on the right-click menu of a shape."
        name: n_!("the right-click menu of a shape"),
        rows: || spec::CANVAS_MENU.iter().chain([&spec::CANVAS_SHOW_SHEET, &spec::CANVAS_PASTE_SPECIAL, &spec::CANVAS_DATA_WITH_ROWS]).collect(),
    },
    ContextMenu {
        id: "MenuEmptyPage",
        name: n_!("the right-click menu of an empty part of the page"),
        rows: || spec::EMPTY_BPMN_CANVAS_MENU.iter().collect(),
    },
    ContextMenu {
        id: "MenuConnector",
        name: n_!("the right-click menu of a connector"),
        rows: || spec::CONNECTOR_MENU.iter().chain([&spec::CONNECTOR_DATA]).collect(),
    },
    ContextMenu { id: "MenuLane", name: n_!("the right-click menu of a lane"), rows: || spec::LANE_MENU.iter().collect() },
    ContextMenu { id: "MenuPhase", name: n_!("the right-click menu of a phase"), rows: || spec::PHASE_MENU.iter().collect() },
    ContextMenu { id: "MenuText", name: n_!("the right-click menu of open text"), rows: || spec::TEXT_MENU.iter().collect() },
    ContextMenu { id: "MenuRibbon", name: n_!("the right-click menu of the ribbon"), rows: || spec::RIBBON_MENU.iter().collect() },
    ContextMenu {
        id: "MenuQuickAccess",
        name: n_!("the right-click menu of the Quick Access Toolbar"),
        rows: || spec::QUICK_ACCESS_MENU.iter().collect(),
    },
    ContextMenu {
        id: "MenuQuickAccessArrow",
        name: n_!("the menu of the arrow after the Quick Access Toolbar"),
        rows: || spec::QUICK_ACCESS_ARROW_MENU.iter().collect(),
    },
    ContextMenu { id: "MiniToolbarShape", name: n_!("the mini toolbar of a shape"), rows: || strip(mini_strip::shape_strip()) },
    ContextMenu { id: "MiniToolbarText", name: n_!("the mini toolbar of open text"), rows: || strip(mini_strip::text_strip()) },
];

/// A menu that a right click opens.
pub(crate) struct ContextMenu {
    /// The name the help map gives the menu as a group of rows (`group:MenuShape`).
    pub(crate) id: &'static str,
    /// The menu as a person reads it.
    pub(crate) name: &'static str,
    /// Its rows, without those of their submenus.
    rows: fn() -> Vec<&'static Ctl>,
}

impl ContextMenu {
    /// Every row of the menu, with the rows of its submenus, the outer ones first.
    pub(crate) fn controls(&self) -> Vec<&'static Ctl> {
        fn inside(ctl: &'static Ctl, out: &mut Vec<&'static Ctl>) {
            out.push(ctl);
            ctl.items.iter().for_each(|item| inside(item, out));
        }
        let mut out = Vec::new();
        (self.rows)().into_iter().for_each(|ctl| inside(ctl, &mut out));
        out
    }
}

fn strip(places: &'static [Place]) -> Vec<&'static Ctl> {
    places.iter().map(|place| &place.ctl).collect()
}

/// The first menu with a row of this id, and the row.
pub(crate) fn row(id: &str) -> Option<(&'static ContextMenu, &'static Ctl)> {
    CONTEXT_MENUS.iter().find_map(|menu| menu.controls().into_iter().find(|ctl| ctl.id == id).map(|ctl| (menu, ctl)))
}
