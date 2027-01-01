//! The columns of Layer Properties and the flags of its rows.

use diacraft_i18n::{n_, nc_};

/// The columns of Layer Properties, over the name, the number of shapes and the seven boxes.
pub(super) const COLUMNS: [&str; 9] = [
    nc_!("dialog.layers", "Name"),
    "#",
    nc_!("dialog.layers", "Visible"),
    nc_!("dialog.layers", "Print"),
    nc_!("dialog.layers", "Active"),
    nc_!("dialog.layers", "Lock"),
    nc_!("dialog.layers", "Snap"),
    nc_!("dialog.layers", "Glue"),
    nc_!("dialog.layers", "Color"),
];

/// The flags of a row, each with what a screen reader says of its box.
pub(super) const FLAGS: [(&str, &str); 6] = [
    ("visible", n_!("{layer} visible")),
    ("print", n_!("{layer} print")),
    ("active", n_!("{layer} active")),
    ("lock", n_!("{layer} lock")),
    ("snap", n_!("{layer} snap")),
    ("glue", n_!("{layer} glue")),
];
