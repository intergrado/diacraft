//! The words of the items of a shape's own in the window's language, where they are those of a built-in master (`i18n/app/shape-menu.txt`). An item of another program or of a person shows as the
//! drawing has it. An English word that means one thing in one menu and another in the next has a row of its own for the second: the items around it tell which menu it is in.

use diacraft_i18n::{catalogs, current, nc_};

/// The context of the rows that the list of the shapes' items makes.
const SHAPE_MENU: &str = "shape.menu";

const APART: [Apart; 11] = [
    Apart {
        context: "shape.menu.position-type",
        // i18n: An employee's position in an organization chart, beside Executive and Manager, and not a place.
        item: nc_!("shape.menu.position-type", "Position"),
        beside: &[nc_!("shape.menu", "Change Position Type")],
    },
    Apart {
        context: "shape.menu.workflow",
        // i18n: The variable of a workflow, which has a name and a value. In the other menus the word says that a part can be changed.
        item: nc_!("shape.menu.workflow", "Variable"),
        beside: &[nc_!("shape.menu", "Value")],
    },
    Apart {
        context: "shape.menu.form",
        // i18n: The form of a post or of a button, beside Round and Rounded: an adjective.
        item: nc_!("shape.menu.form", "Square"),
        beside: &[nc_!("shape.menu", "Round"), nc_!("shape.menu", "Rounded")],
    },
    Apart {
        context: "shape.menu.road",
        // i18n: A road of a width of its own, beside Thin Road and Thick Road.
        item: nc_!("shape.menu.road", "Custom"),
        beside: &[nc_!("shape.menu", "Standard Road")],
    },
    Apart {
        context: "shape.menu.direction",
        // i18n: No direction: the arrows of an association in a process diagram.
        item: nc_!("shape.menu.direction", "None"),
        beside: &[DIRECTION],
    },
    Apart {
        context: "shape.menu.direction",
        // i18n: One direction: the arrows of an association in a process diagram.
        item: nc_!("shape.menu.direction", "One"),
        beside: &[DIRECTION],
    },
    Apart {
        context: "shape.menu.direction",
        // i18n: Both directions: the arrows of an association in a process diagram.
        item: nc_!("shape.menu.direction", "Both"),
        beside: &[DIRECTION],
    },
    Apart {
        context: "shape.menu.arrowhead",
        // i18n: No arrowhead on a timeline, or no arrow on a shaft.
        item: nc_!("shape.menu.arrowhead", "None"),
        beside: &[ARROWHEAD, nc_!("shape.menu", "Both Arrows")],
    },
    Apart {
        context: "shape.menu.arrowhead",
        // i18n: Where a timeline has an arrowhead: at its start.
        item: nc_!("shape.menu.arrowhead", "Start"),
        beside: &[ARROWHEAD],
    },
    Apart {
        context: "shape.menu.arrowhead",
        // i18n: Where a timeline has an arrowhead: at its end.
        item: nc_!("shape.menu.arrowhead", "End"),
        beside: &[ARROWHEAD],
    },
    Apart {
        context: "shape.menu.arrowhead",
        // i18n: Where a timeline has an arrowhead: at both of its ends.
        item: nc_!("shape.menu.arrowhead", "Both"),
        beside: &[ARROWHEAD],
    },
];

const DIRECTION: &str = nc_!("shape.menu", "Direction");
const ARROWHEAD: &str = nc_!("shape.menu", "Arrowhead");

/// An item that has a row of its own beside certain items.
struct Apart {
    context: &'static str,
    item: &'static str,
    /// What tells its meaning: the item whose submenu it is in, or another item of its menu.
    beside: &'static [&'static str],
}

/// The words of the item `english` of the menu `menu`, which is the submenu of the item `under` or, where that is empty, the menu itself.
pub(super) fn item_words<'a>(english: &'a str, under: &str, menu: &[String]) -> &'a str {
    let near = |apart: &&Apart| apart.beside.iter().any(|item| *item == under || menu.iter().any(|other| other == item));
    let own = APART.iter().filter(|apart| apart.item == english).filter(near);
    own.map(|apart| apart.context).chain([SHAPE_MENU]).find_map(|context| catalogs().get(current(), context, english)).unwrap_or(english)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/ribbon/shape_actions/item_words/tests.rs"]
mod tests;
