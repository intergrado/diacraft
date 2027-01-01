//! The Arrange rows of the window's command table: layout, layers, grouping and the clipboard.

use crate::commands::UiCommand;

/// Layout, distribution and the page breaks.
pub(in crate::commands) const LAYOUT_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "window.relayout",
        label: "Re-Layout Page",
        menu: &["Design", "Layout"],
        shortcut: None,
        params: "style: text, optional, flowchart, hierarchy, compact_tree, radial or circular; direction: text, optional, the direction of the style (page.relayout); alignment: text, optional, \
                 for a hierarchy; spacing: number, optional. It is in paper inches; connector_style: text, optional; appearance: text, optional; apply_routing: true or false, optional; \
                 enlarge_page: true or false, optional. It runs `page.relayout` for the shapes selected on the page on view, or for the whole page when none is, and what is selected stays selected",
    },
    UiCommand {
        id: "window.relayoutOptions",
        label: "More Layout Options",
        menu: &["Design", "Layout"],
        shortcut: None,
        params: "close: true to close the Configure Layout dialog without sending anything, and without it the dialog opens with what the page's layout cells say (Apply and OK run `page.relayout`)",
    },
    UiCommand { id: "window.autoSpace", label: "Auto Space", menu: &["Home", "Arrange", "Position"], shortcut: None, params: "none" },
    UiCommand { id: "window.autoAlign", label: "Auto Align", menu: &["Home", "Arrange", "Align"], shortcut: None, params: "none" },
    UiCommand { id: "window.autoAlignAndSpace", label: "Auto Align & Space", menu: &["Home", "Arrange", "Position"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.spacingOptions",
        label: "Spacing Options",
        menu: &["Home", "Arrange", "Position"],
        shortcut: None,
        params: "close: true to close the Spacing Options dialog without sending anything, and without it the dialog opens with the page's two spaces (OK runs `page.spacing`)",
    },
    UiCommand {
        id: "arrange.distribute",
        label: "Distribute Shapes",
        menu: &["Home", "Arrange", "Position"],
        shortcut: None,
        params: "how: text, what is made even for three or more shapes selected. Across the page: space_across (the gaps between them), left, center or right. Down it: space_down, top, middle or bottom. The undo step is Distribute Horizontal Spacing for space_across, \
                 Distribute Vertical Spacing for space_down and Distribute Shapes for the others; guides: true or false, optional. True glues each shape to a guide of its own, so moving the first or last guide spaces the others again (`shape.distribute` with `guides`)",
    },
    UiCommand {
        id: "arrange.array_shapes",
        label: "Array Shapes",
        menu: &["Home", "Arrange", "Position"],
        shortcut: None,
        params: "close: true to close the Array Shapes dialog without sending anything, and without it the dialog opens on the shapes selected, offering the size of their box, or with none selected Rows 3 in and Columns 2 in (OK runs `shape.array`, and is refused in words with nothing selected)",
    },
    UiCommand {
        id: "arrange.move_shapes",
        label: "Move Shapes",
        menu: &["Home", "Arrange", "Position"],
        shortcut: None,
        params: "close: true to close the Move Shapes dialog without sending anything, and without it the dialog opens on the shapes selected, offering the width and height of their box, or with none selected 2 in across and 3 in up (Apply and OK run `shape.move_by`, and are refused in words with nothing selected)",
    },
    UiCommand {
        id: "window.distributeShapes",
        label: "More Distribute Options",
        menu: &["Home", "Arrange", "Position"],
        shortcut: None,
        params: "close: true to close the Distribute Shapes dialog without sending anything, and without it the dialog opens. It opens with Horizontal Space pressed, and one of its eight buttons is pressed at a time (OK runs `shape.distribute`, with `guides` when its box is ticked)",
    },
    UiCommand {
        id: "arrange.moveOffPageBreaks",
        label: "Move off Page Breaks",
        menu: &["Home", "Arrange", "Position"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "arrange.avoidPageBreaks",
        label: "Avoid Page Breaks",
        menu: &["Home", "Arrange", "Position"],
        shortcut: None,
        params: "on: true or false, and without it the page's box is toggled (`page.avoid_page_breaks`)",
    },
    UiCommand {
        id: "arrange.rotate_diagram",
        label: "Rotate Diagram",
        menu: &["Home", "Arrange", "Position"],
        shortcut: None,
        params: "how: text, rotate_right, rotate_left, flip_horizontal or flip_vertical: `shape.rotate_diagram` of the shapes selected, or of every joined set of the page when none is",
    },
];

/// Layer Properties.
pub(in crate::commands) const LAYER_PROPERTIES_ROWS: &[UiCommand] = &[UiCommand {
    id: "window.layerProperties",
    label: "Layer Properties",
    menu: &["Home", "Editing", "Layers"],
    shortcut: None,
    params: "close: true to close the Layer Properties dialog without sending anything, and without it the dialog opens on the layers of the page \
                 on view. OK and Apply send one `layer.apply` of the layers removed, changed and made, and Cancel nothing",
}];

/// Assign to Layer.
pub(in crate::commands) const ASSIGN_LAYER_ROWS: &[UiCommand] = &[UiCommand {
    id: "window.assignLayer",
    label: "Assign to Layer",
    menu: &["Home", "Editing", "Layers"],
    shortcut: None,
    params: "close: true to close the Assign to Layer dialog without sending anything, and without it the dialog opens for the shapes selected. Each layer is ticked, \
                 clear or mixed by how many of them are on it. OK makes the new layers (`layer.apply`) and sends the assignments (`layer.assign`) as one undo step, and Cancel nothing",
}];

/// Protection and Behavior.
pub(in crate::commands) const SHAPE_DESIGN_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "window.protectDocument",
        label: "Protect Document",
        menu: &["Developer", "Show/Hide"],
        shortcut: None,
        params: "close: true to close the dialog without writing, and without it the Protect Document dialog opens on the drawing's boxes: Styles, Shapes, Preview, Backgrounds and \
                 Master shapes. OK sends one document.protect with the boxes that changed",
    },
    UiCommand {
        id: "window.defineStyles",
        label: "Define Styles",
        menu: &["Developer", "Show/Hide"],
        shortcut: None,
        params: "style: whole number, optional, the id of the style shown, by default the line style of the first shape selected, else No Style; close: true to close the dialog \
                 without writing",
    },
    UiCommand {
        id: "window.protection",
        label: "Protection",
        menu: &["Developer", "Shape Design"],
        shortcut: None,
        params: "close: true to close the dialog without writing, and without it the Protection dialog opens on the shapes selected. Under Protect, it has the boxes Width, \
                 Height, Aspect ratio, X position, Y position, Rotation, Begin point, End point, Text and Format. Then come From selection, From deletion, From group formatting, \
                 From replacement, From theme colors, From theme effects, From theme fonts, From theme connectors and From theme index. Each is ticked, clear or mixed as the \
                 shapes' locks say (`shape.protection`), with All and None. OK sends one `shape.protect` with the boxes that changed, Cancel and Escape write nothing",
    },
    UiCommand {
        id: "window.behavior",
        label: "Behavior",
        menu: &["Developer", "Shape Design"],
        shortcut: None,
        params: "close: true to close the dialog without writing, and without it the Behavior dialog opens on the shapes selected, on its Behavior tab. It has Interaction style (greyed), Selection highlighting, \
                 Resize behavior, Connector splitting, Miscellaneous and Group behavior. Each box is ticked, clear or mixed as the shapes' cells say (`shape.behavior`), and greyed when it fits none of the shapes. OK \
                 sends the boxes that changed to the shapes they fit in one `shape.set_behavior`, or one `command.batch` of them, named Behavior Properties. Cancel and Escape write nothing. The Double-Click tab is greyed",
    },
];

/// Close Shape.
pub(in crate::commands) const CLOSE_SHAPE_ROWS: &[UiCommand] =
    &[UiCommand { id: "draw.closeShape", label: "Close Shape", menu: &["Draw", "Create"], shortcut: None, params: "none" }];

/// Copy Page as Picture.
pub(in crate::commands) const COPY_PICTURE_ROWS: &[UiCommand] = &[UiCommand {
    id: "window.copyPagePicture",
    label: "Copy Page as Picture",
    menu: &["Page"],
    shortcut: None,
    params: "page: whole number, optional, the id of the page to copy (the page on view when left out, a background page and a page with no shapes too). The whole page on its paper, with its backgrounds behind it, goes on the system clipboard as pictures alone, whatever is selected, and the shapes do not go. The drawing does not change and the call is no undo step",
}];

/// Rotate, flip, order and align.
pub(in crate::commands) const ARRANGE_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "arrange.rotate",
        label: "Rotate Selected Shapes",
        menu: &["Home", "Arrange", "Position"],
        shortcut: None,
        params: "by: number, degrees counterclockwise: 90 is Rotate Left and -90 is Rotate Right",
    },
    UiCommand {
        id: "arrange.flip",
        label: "Flip Selected Shapes",
        menu: &["Home", "Arrange", "Position"],
        shortcut: None,
        params: "axis: text, horizontal (left to right) or vertical (top to bottom)",
    },
    UiCommand { id: "arrange.reverseEnds", label: "Reverse Ends of Selected Connectors", menu: &["Home", "Tools"], shortcut: None, params: "none" },
    UiCommand {
        id: "arrange.order",
        label: "Change the Drawing Order of Selected Shapes",
        menu: &["Home", "Arrange"],
        shortcut: None,
        params: "to: text, front, back, forward or backward",
    },
    UiCommand {
        id: "window.alignShapes",
        label: "Align Shapes",
        menu: &["Home", "Arrange", "Align"],
        shortcut: Some("F8"),
        params: "close: true to close the Align Shapes dialog without sending anything, and without it the dialog opens. Both directions begin with None and the box Create guide and glue shapes to it is clear (OK runs `shape.align_shapes`, and with None twice closes with no step)",
    },
    UiCommand {
        id: "arrange.align",
        label: "Align Selected Shapes",
        menu: &["Home", "Arrange"],
        shortcut: None,
        params: "how: text, left, center, right, top, middle or bottom: the shapes selected after the first move to the first",
    },
];

/// Copy, cut, paste and duplicate.
pub(in crate::commands) const CLIPBOARD_ROWS: &[UiCommand] = &[
    UiCommand { id: "clipboard.copy", label: "Copy", menu: &["Home", "Clipboard"], shortcut: None, params: "none" },
    UiCommand {
        id: "clipboard.copyDrawio",
        label: diacraft_engine::cmd::COPY_DRAWIO_LABEL,
        menu: &["Home", "Clipboard"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "clipboard.copyExcalidraw",
        label: diacraft_engine::cmd::COPY_EXCALIDRAW_LABEL,
        menu: &["Home", "Clipboard"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "clipboard.copyPageExcalidraw",
        label: diacraft_engine::cmd::COPY_PAGE_EXCALIDRAW_LABEL,
        menu: &["Home", "Clipboard"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "clipboard.copyMermaid",
        label: diacraft_engine::cmd::COPY_MERMAID_LABEL,
        menu: &["Home", "Clipboard"],
        shortcut: None,
        params: "none",
    },
    UiCommand {
        id: "clipboard.copyPageMermaid",
        label: diacraft_engine::cmd::COPY_PAGE_MERMAID_LABEL,
        menu: &["Home", "Clipboard"],
        shortcut: None,
        params: "none",
    },
    UiCommand { id: "clipboard.cut", label: "Cut", menu: &["Home", "Clipboard"], shortcut: None, params: "none" },
    UiCommand {
        id: "clipboard.paste",
        label: "Paste",
        menu: &["Home", "Clipboard"],
        shortcut: None,
        params: "x: number, optional, the paper inch of the page where the middle of the copies goes; y: number, optional, the same up the page. Give both or neither: with neither the copies land a step of 3% of the page's longer side right and down, or, after a click of the person on empty paper with nothing selected, at the click",
    },
    UiCommand {
        id: "window.pasteSpecial",
        label: "Paste Special",
        menu: &["Home", "Clipboard", "Paste"],
        shortcut: Some("Cmd+Alt+V"),
        params: "format: text, optional, one of shapes, svg, emf, wmf, png, bitmap, bmp, tiff, jpeg, gif, html, rtf, excalidraw, text or files. That format alone is \
                 read from the system clipboard and pasted as one undo step with no dialog (with the dialog open it is the dialog's OK); x: number, optional. The \
                 paper inch of the page where the paste goes; y: number, optional, the same up the page (give both or neither); close: true to close the dialog and \
                 paste nothing. Without format and close it opens the Paste Special dialog, which lists the formats the system clipboard holds that DiaCraft reads",
    },
    UiCommand { id: "window.pasteAsHyperlink", label: "Paste as Hyperlink", menu: &["Home", "Clipboard", "Paste"], shortcut: None, params: "none" },
    UiCommand {
        id: "clipboard.duplicate",
        label: "Duplicate",
        menu: &["Home", "Clipboard"],
        shortcut: None,
        params: "dx: number, optional, inches to the right of the originals, 3% of the page's longer side by default; dy: number, optional, inches up from the originals, 3% of the page's longer side down by default",
    },
];

/// Change Shape and grouping.
pub(in crate::commands) const GROUP_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "arrange.changeShape",
        label: "Change Shape",
        menu: &["Home", "Editing"],
        shortcut: None,
        params: "master: text, the id or the name of the master the selected shapes are changed to (`shape.change`); stencil: text, optional, the id of the stencil it is in (the built-in stencils are searched when it is left out)",
    },
    UiCommand {
        id: "arrange.group",
        label: "Group",
        menu: &["Home", "Arrange", "Group"],
        shortcut: None,
        params: "break_master: true or false, optional (default false), taken and not needed, as one part of a shape made from a master leaves it with no question and the shape keeps its master",
    },
    UiCommand {
        id: "arrange.ungroup",
        label: "Ungroup",
        menu: &["Home", "Arrange", "Group"],
        shortcut: None,
        params: "break_master: true or false, optional (default false), true takes apart a shape or a picture made from a master and breaks its link to it, and without it a person is asked first while a program is refused in words",
    },
    UiCommand {
        id: "arrange.convert_to_group",
        label: "Convert to Group",
        menu: &["Home", "Arrange", "Group"],
        shortcut: None,
        params: "break_master: true or false, optional (default false), true converts a whole shape made from a master and breaks its link to it, and without it a person is asked first while a program is refused in words, and a part of such a shape keeps its link with no question",
    },
    UiCommand { id: "arrange.add_to_group", label: "Add to Group", menu: &["Home", "Arrange", "Group"], shortcut: None, params: "none" },
    UiCommand {
        id: "arrange.remove_from_group",
        label: "Remove from Group",
        menu: &["Home", "Arrange", "Group"],
        shortcut: None,
        params: "break_master: true or false, optional (default false), true takes a part out of a shape made from a master too and breaks the link of the whole shape to it, and without it a person is asked first while a program is refused in words",
    },
];
