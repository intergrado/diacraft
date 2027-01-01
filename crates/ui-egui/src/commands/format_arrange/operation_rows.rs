//! The rows of the shape operations in the window's command table.

use crate::commands::UiCommand;

/// The shape operations.
pub(in crate::commands) const OPERATION_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "operations.union",
        label: "Union the Selected Shapes",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "drop_pictures: true or false, optional (default false). With true the pictures of the shapes selected go with them, and without it a person is asked first while a program is refused in words",
    },
    UiCommand {
        id: "operations.combine",
        label: "Combine the Selected Shapes",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "drop_pictures: true or false, optional (default false). With true the pictures of the shapes selected go with them, and without it a person is asked first while a program is refused in words",
    },
    UiCommand {
        id: "operations.fragment",
        label: "Fragment the Selected Shapes",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "drop_pictures: true or false, optional (default false). With true the pictures of the shapes selected go with them, and without it a person is asked first while a program is refused in words",
    },
    UiCommand {
        id: "operations.intersect",
        label: "Intersect the Selected Shapes",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "drop_pictures: true or false, optional (default false). With true the pictures of the shapes selected go with them, and without it a person is asked first while a program is refused in words",
    },
    UiCommand {
        id: "operations.subtract",
        label: "Subtract the Selected Shapes",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "drop_pictures: true or false, optional (default false). With true the pictures of the shapes selected go with them, and without it a person is asked first while a program is refused in words",
    },
    UiCommand {
        id: "operations.join",
        label: "Join the Selected Shapes",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "drop_pictures: true or false, optional (default false). With true the pictures of the shapes selected go with them, and without it a person is asked first while a program is refused in words",
    },
    UiCommand {
        id: "operations.trim",
        label: "Trim the Selected Shapes",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "drop_pictures: true or false, optional (default false). With true the pictures of the shapes selected go with them, and without it a person is asked first while a program is refused in words",
    },
    UiCommand {
        id: "operations.offset",
        label: "Offset the Selected Shapes",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "distance: number above 0, at least 0.0001, in the cells' own units like the engine's (`shape.offset`). \
                 For each path of each shape selected, it makes two shapes, one on each side, and the originals stay",
    },
    UiCommand {
        id: "operations.offsetDialog",
        label: "Offset",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "close: true to close the Offset dialog without changing anything, and without it the dialog opens with the last distance used (0 until \
                 one was), selected. OK runs `operations.offset` with the distance typed in the page's measurement unit, and Cancel changes nothing",
    },
    UiCommand {
        id: "operations.fitCurve",
        label: "Fit Curve the Selected Shapes",
        menu: &["Draw", "Shape Operations", "Operations"],
        shortcut: None,
        params: "tolerance: number of 0 or more, in the cells' own units like the engine's (`shape.fit_curve`); flags: whole number, optional, 0 or a sum of 1 (periodic splines), \
                 2 (circular arcs) and 4 (break at abrupt changes). Each shape selected stays the same shape, and its paths are made of fewer segments within the tolerance",
    },
    UiCommand {
        id: "operations.updateAlignmentBox",
        label: "Update Alignment Box",
        menu: &["Developer", "Shape Design", "Operations"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "operations.fitCurveDialog",
        label: "Fit Curve",
        menu: &["Draw", "Shape Operations", "Operations"],
        shortcut: None,
        params: "close: true to close the Fit Curve dialog without changing anything, and without it the dialog opens on a tolerance of a hundredth of an inch (a quarter of a millimetre on \
                 a metric page) with no box ticked. OK runs `operations.fitCurve` with the tolerance typed in the page's measurement unit and the flags the boxes say. Cancel changes nothing",
    },
];
