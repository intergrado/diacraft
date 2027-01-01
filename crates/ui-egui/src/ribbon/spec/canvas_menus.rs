//! The menus a right click opens: the drawing area's, a shape's, a lane's, a phase's, a connector's and the ribbon's.

use diacraft_i18n::n_;

use super::ctl::REROUTE_ITEMS;
use super::home::{BACK_ITEMS, FRONT_ITEMS, GROUP_ITEMS};
use super::{COPY_DRAWIO, COPY_EXCALIDRAW, COPY_MERMAID, COPY_PAGE_EXCALIDRAW, COPY_PAGE_MERMAID, Ctl, Mark, PLUS, Press, c, heading, i};
use crate::window::icons::{Badge, Base};

/// The rows of the menu of a part of a cross-functional flowchart that has one of its own, a lane or a phase: the rows of [`CANVAS_MENU`] (but Connection Points) and the Swimlane submenu
/// with `$insert` and its dividers after the clipboard rows.
macro_rules! swimlane_part_menu {
    ($($insert:expr),*) => {
        &[
            CANVAS_CUT,
            CANVAS_COPY,
            CANVAS_PASTE,
            c("CanvasCopyDrawio", i(Base::Pages)).g(COPY_DRAWIO).cmd("clipboard.copyDrawio"),
            c("CanvasCopyExcalidraw", i(Base::Pages)).g(COPY_EXCALIDRAW).cmd("clipboard.copyExcalidraw"),
            c("CanvasCopyMermaid", i(Base::Pages)).g(COPY_MERMAID).cmd("clipboard.copyMermaid"),
            c("CanvasDuplicate", i(Base::Pages)).g(n_!("Duplicate")).cmd("clipboard.duplicate"),
            $($insert,)*
            c("CanvasGroupMenu", i(Base::Group)).l(n_!("Group")).menu(CANVAS_GROUP_ITEMS),
            c("CanvasSwimlane", i(Base::Table)).g(n_!("Swimlane")).cmd("window.swimlaneDo").menu(SWIMLANE_MENU_ITEMS),
            c("CanvasContainer", i(Base::Container)).l(n_!("Container")).cmd("window.containerDo").menu(CONTAINER_MENU_ITEMS),
            c("CanvasHyperlink", i(Base::Link)).l(n_!("Hyperlink...")).cmd("window.hyperlinks"),
            c("CanvasAddComment", i(Base::Bubble).with(PLUS)).l(n_!("Add Comment")).cmd("window.newComment"),
            c("CanvasEditText", i(Base::TextBlock)).l(n_!("Edit Text")).cmd("window.editText"),
            c("CanvasData", i(Base::Table)).l(n_!("Data")).menu(CANVAS_DATA_ITEMS),
            c("CanvasFormatShape", i(Base::Swatches)).g(n_!("Format Shape")).cmd_with("window.pane", r#"{"pane":"format_shape","shown":true}"#),
            c("CanvasAltText", i(Base::Eye)).g(n_!("Edit Alt Text...")).cmd("window.altText"),
        ]
    };
}

/// The rows of the Group submenu of the right-click menu: the Home tab's, and after Group and Ungroup **Open** with the name of the group selected, which opens it in a window of its own.
const CANVAS_GROUP_ITEMS: &[Ctl] = &[
    GROUP_ITEMS[0],
    GROUP_ITEMS[1],
    c("ObjectsOpenGroup", i(Base::Window)).l(n_!("Open")).cmd("window.openGroup"),
    GROUP_ITEMS[2],
    GROUP_ITEMS[3],
    GROUP_ITEMS[4],
];

/// The rows of the Container submenu of the right-click menu: Add to Underlying Container is the one the specifications name.
const CONTAINER_MENU_ITEMS: &[Ctl] = &[
    c("ContainerAddToNew", i(Base::Container).with(PLUS)).l(n_!("Add to New Container")).cmd("window.containerAdd"),
    c("ContainerAddToUnderlying", i(Base::Container).with(PLUS))
        .l(n_!("Add to Underlying Container"))
        .cmd_with("window.containerDo", r#"{"op":"add_member"}"#),
    c("ContainerRemoveFromContainer", i(Base::Container).with(Badge::Minus))
        .l(n_!("Remove from Container"))
        .cmd_with("window.containerDo", r#"{"op":"remove_member"}"#),
];

/// The rows of the Swimlane button's menu on the Cross-Functional Flowchart tab (Insert a swimlane: "a new lane can be added before or after an existing one").
/// **Their ids are ours.**
pub(super) const SWIMLANE_INSERT_ITEMS: &[Ctl] = &[
    c("SwimlaneInsertBefore", i(Base::Table).with(PLUS))
        .g(n_!("Insert Swimlane Before"))
        .cmd_with("window.swimlaneDo", r#"{"op":"insert","value":"before"}"#),
    c("SwimlaneInsertAfter", i(Base::Table).with(PLUS))
        .g(n_!("Insert Swimlane After"))
        .cmd_with("window.swimlaneDo", r#"{"op":"insert","value":"after"}"#),
];

/// The two rows of its own that a lane's menu holds, **Insert 'Swimlane' Before** and **Insert 'Swimlane' After**, in a group of their own between the dividers
/// [`CANVAS_SWIMLANE_DIVIDE_BEFORE`] and [`CANVAS_SWIMLANE_DIVIDE_AFTER`]. **Their ids are ours.**
const CANVAS_SWIMLANE_DIVIDE_BEFORE: Ctl = c("CanvasSwimlaneDivideBefore", i(Base::Line)).separator();

const CANVAS_SWIMLANE_BEFORE: Ctl = c("CanvasSwimlaneBefore", i(Base::Table).with(PLUS))
    .g(n_!("Insert 'Swimlane' Before"))
    .cmd_with("window.swimlaneDo", r#"{"op":"insert","value":"before"}"#);

const CANVAS_SWIMLANE_AFTER: Ctl = c("CanvasSwimlaneAfter", i(Base::Table).with(PLUS))
    .g(n_!("Insert 'Swimlane' After"))
    .cmd_with("window.swimlaneDo", r#"{"op":"insert","value":"after"}"#);

const CANVAS_SWIMLANE_DIVIDE_AFTER: Ctl = c("CanvasSwimlaneDivideAfter", i(Base::Line)).separator();

/// The Swimlane rows of a lane or phase menu: **DiaCraft's own deliberate addition**, which the reference's lane and phase menus lack. **Ids ours.**
const SWIMLANE_MENU_ITEMS: &[Ctl] = &[
    c("CanvasSwimlaneSeparator", i(Base::Line).with(PLUS)).g(n_!("Insert Separator")).cmd_with("window.swimlaneDo", r#"{"op":"separator"}"#),
    c("CanvasSwimlaneRotate", i(Base::TextTurn)).l(n_!("Rotate Lane Label")).cmd_with("window.swimlaneDo", r#"{"op":"rotate_label"}"#),
];

/// The rows of the Orientation menu of the Cross-Functional Flowchart tab: the lanes lie one under the next, or side by side. The captions are ours (the map names the tab's Insert and Design groups
/// and not what the page of the tab does for the orientation).
pub(super) const SWIMLANE_ORIENTATION_ITEMS: &[Ctl] = &[
    c("SwimlaneHorizontal", i(Base::Swap))
        .l(n_!("Horizontal"))
        .cmd_with("window.swimlaneDo", r#"{"op":"orientation","value":"horizontal"}"#)
        .mark(Mark::SwimlaneOrientation("horizontal")),
    c("SwimlaneVertical", i(Base::Swap))
        .l(n_!("Vertical"))
        .cmd_with("window.swimlaneDo", r#"{"op":"orientation","value":"vertical"}"#)
        .mark(Mark::SwimlaneOrientation("vertical")),
];

/// The rows of the Direction menu of the Cross-Functional Flowchart tab (a menu of two fixed choices, the structure's marked).
/// **The captions are the spec's, and the ids ours.**
pub(super) const SWIMLANE_DIRECTION_ITEMS: &[Ctl] = &[
    c("SwimlaneLeftToRight", i(Base::ArrowRight))
        .l(n_!("Left to Right"))
        .cmd_with("window.swimlaneDo", r#"{"op":"direction","value":"left_to_right"}"#)
        .mark(Mark::SwimlaneDirection("left_to_right")),
    c("SwimlaneRightToLeft", i(Base::ArrowLeft))
        .l(n_!("Right to Left"))
        .cmd_with("window.swimlaneDo", r#"{"op":"direction","value":"right_to_left"}"#)
        .mark(Mark::SwimlaneDirection("right_to_left")),
];

/// The rows of the menu of Home, Tools, Connection Point. **Their ids are ours**, and so are the words: a DiaCraft extra beyond the reference app. They act
/// on every edge of the shapes selected, and are greyed when that would change nothing (`edit/connectors/conn_edges.rs`). The control has no command of its own, since the Connection Point tool is not built;
/// when it is, the control becomes a split button, the tool on its face and these rows on its arrow.
pub(super) const CONNECTION_POINT_ITEMS: &[Ctl] = &[
    c("ConnectionPointsDouble", i(Base::Dot).with(PLUS))
        .g(n_!("Double Connection Points"))
        .cmd_with("window.connectionPointsDo", r#"{"action":"double","target":"all"}"#),
    c("ConnectionPointsHalve", i(Base::Dot).with(Badge::Minus))
        .g(n_!("Halve Connection Points"))
        .cmd_with("window.connectionPointsDo", r#"{"action":"halve","target":"all"}"#),
];

/// The rows of the Connection Points submenu of the shape's right-click menu. **Their ids and words are ours.** They act on
/// the edge at the click that opened the menu, and on every edge of the shapes selected when the click is on none, and are greyed when that would change nothing.
const CANVAS_CONNECTION_POINT_ITEMS: &[Ctl] = &[
    c("CanvasConnectionPointsDouble", i(Base::Dot).with(PLUS))
        .g(n_!("Double Connection Points"))
        .cmd_with("window.connectionPointsDo", r#"{"action":"double","target":"menu"}"#),
    c("CanvasConnectionPointsHalve", i(Base::Dot).with(Badge::Minus))
        .g(n_!("Halve Connection Points"))
        .cmd_with("window.connectionPointsDo", r#"{"action":"halve","target":"menu"}"#),
];

/// The rows of the Auto Connect submenu of a shape's right-click menu: each runs `connector.autoconnect` from the shape right-clicked on that side, joining the shape beside it or
/// making a copy of it, as Alt with an arrow key does. **Their ids are ours**; the four words for a side are the catalogue's.
const CANVAS_AUTO_CONNECT_ITEMS: &[Ctl] = &[
    c("CanvasAutoConnectLeft", i(Base::ArrowLeft)).g(n_!("Left")).cmd_with("connector.autoconnect", r#"{"direction":"left"}"#),
    c("CanvasAutoConnectRight", i(Base::ArrowRight)).g(n_!("Right")).cmd_with("connector.autoconnect", r#"{"direction":"right"}"#),
    c("CanvasAutoConnectTop", i(Base::Arrow)).g(n_!("Top")).cmd_with("connector.autoconnect", r#"{"direction":"up"}"#),
    c("CanvasAutoConnectBottom", i(Base::Arrow)).g(n_!("Bottom")).cmd_with("connector.autoconnect", r#"{"direction":"down"}"#),
];

/// Cut, Copy and Paste of the drawing's menus: the clipboard rows each menu of the drawing starts with, an open text's too (`TEXT_MENU`).
const CANVAS_CUT: Ctl = c("CanvasCut", i(Base::Scissors)).l(n_!("Cut")).cmd("clipboard.cut");
const CANVAS_COPY: Ctl = c("CanvasCopy", i(Base::Pages)).l(n_!("Copy")).cmd("clipboard.copy");
const CANVAS_PASTE: Ctl = c("CanvasPaste", i(Base::Clipboard)).l(n_!("Paste")).cmd("clipboard.paste");

/// The menu of an open text, which a right click on it or Shift+F10 in it opens: the clipboard rows, the Text dialog's Font and Paragraph pages, Bullets and the
/// Field dialog, and the two rows DiaCraft has no command for, greyed. Cut, Copy and Paste act on the words of the box (`edit/typing/text_menu.rs`). **The ids of the new rows are ours**; the words are the
/// spec's.
pub(crate) const TEXT_MENU: &[Ctl] = &[
    CANVAS_CUT,
    CANVAS_COPY,
    CANVAS_PASTE,
    c("TextFont", i(Base::TextA)).l(n_!("Font...")).cmd_with("window.textDialog", r#"{"tab":"Font"}"#),
    c("TextParagraph", i(Base::TextLeft)).l(n_!("Paragraph...")).cmd_with("window.textDialog", r#"{"tab":"Paragraph"}"#),
    c("TextBullets", i(Base::Bullets)).l(n_!("Bullets")).cmd_with("format.toggle", r#"{"what":"bullets"}"#).press(Press::Bullets),
    c("TextInsertField", i(Base::Mark)).l(n_!("Insert Field...")).cmd("window.field"),
    c("TextSpelling", i(Base::Spelling)).l(n_!("Spelling")).cmd("window.spelling"),
    c("TextRuler", i(Base::Ruler)).l(n_!("Text Ruler")),
    // i18n: A command of an input method for East Asian text: turn the selected text back into what was typed, to choose other characters.
    c("TextReconvert", i(Base::Swap)).l(n_!("Reconvert")),
];

/// The rows of the menu a right click on the drawing area opens. **Their ids are ours**; the words are the map's (and its note that
/// "Cut" and "Copy" are the words of a right-click menu), except Duplicate, which is ours, **Connection Points**, after Container and before Format Shape, **Data**, before Format Shape as the spec has it, and **Edit Alt Text...**, whose place after Format Shape is ours too: the menu of a
/// shape has no such row, and the specification's route to the section is Format Shape, then the Alt Text section. **Group** is one submenu of the Home tab's five rows and Open, in place of the separate Group and Ungroup rows, and
/// **Hyperlink...** and **Add Comment**, after Container, are the spec's rows, running the window commands DiaCraft has for them, and so is
/// **Edit Text** after them, which opens the text of the shape right-clicked as F2 and a double click do (`window.editText`).
pub const CANVAS_MENU: &[Ctl] = &[
    CANVAS_CUT,
    CANVAS_COPY,
    CANVAS_PASTE,
    c("CanvasCopyDrawio", i(Base::Pages)).g(COPY_DRAWIO).cmd("clipboard.copyDrawio"),
    c("CanvasCopyExcalidraw", i(Base::Pages)).g(COPY_EXCALIDRAW).cmd("clipboard.copyExcalidraw"),
    c("CanvasCopyMermaid", i(Base::Pages)).g(COPY_MERMAID).cmd("clipboard.copyMermaid"),
    c("CanvasAutoConnect", i(Base::Connector)).g(n_!("Auto Connect")).menu(CANVAS_AUTO_CONNECT_ITEMS),
    c("CanvasDuplicate", i(Base::Pages)).g(n_!("Duplicate")).cmd("clipboard.duplicate"),
    c("CanvasGroupMenu", i(Base::Group)).l(n_!("Group")).menu(CANVAS_GROUP_ITEMS),
    c("CanvasContainer", i(Base::Container)).l(n_!("Container")).cmd("window.containerDo").menu(CONTAINER_MENU_ITEMS),
    c("CanvasHyperlink", i(Base::Link)).l(n_!("Hyperlink...")).cmd("window.hyperlinks"),
    c("CanvasAddComment", i(Base::Bubble).with(PLUS)).l(n_!("Add Comment")).cmd("window.newComment"),
    c("CanvasEditText", i(Base::TextBlock)).l(n_!("Edit Text")).cmd("window.editText"),
    c("CanvasConnectionPoints", i(Base::Dot)).g(n_!("Connection Points")).menu(CANVAS_CONNECTION_POINT_ITEMS),
    CANVAS_RESOURCES,
    c("CanvasData", i(Base::Table)).l(n_!("Data")).menu(CANVAS_DATA_ITEMS),
    c("CanvasFormatShape", i(Base::Swatches)).g(n_!("Format Shape")).cmd_with("window.pane", r#"{"pane":"format_shape","shown":true}"#),
    c("CanvasAltText", i(Base::Eye)).g(n_!("Edit Alt Text...")).cmd("window.altText"),
];

/// **Resources...**, who does what on the activities selected: the menu of a shape has it when every shape selected is an activity. Its id, its words and its place are ours: it stands above Data,
/// which the spec has immediately before Format Shape.
const CANVAS_RESOURCES: Ctl = c("CanvasResources", i(Base::Person)).g(n_!("Resources...")).cmd("window.resources");

/// The **Paste Special...** row of a right-click menu: on an empty part of the page ([`EMPTY_CANVAS_MENU`]) and on a picture, after Paste, where
/// `controls.rs` puts it, as the spec gives them; a plain shape's menu has none.
pub(crate) const CANVAS_PASTE_SPECIAL: Ctl = c("CanvasPasteSpecial", i(Base::Clipboard)).l(n_!("Paste Special...")).cmd("window.pasteSpecial");

/// **Hyperlink...** in the menu of a shape with links: **Edit Hyperlinks...**, after the links listed by name (`link_rows.rs`; item 6).
pub(crate) const CANVAS_EDIT_HYPERLINKS: Ctl = c("CanvasHyperlink", i(Base::Link)).l(n_!("Edit Hyperlinks...")).cmd("window.hyperlinks");

/// **Hyperlink...** in the menu of a connector with links: **Edit Hyperlinks...**, after the links listed by name (`link_rows.rs`; item 6).
pub(crate) const CONNECTOR_EDIT_HYPERLINKS: Ctl = c("ConnectorHyperlink", i(Base::Link)).l(n_!("Edit Hyperlinks...")).cmd("window.hyperlinks");

/// Shortcuts to the existing drawing grid controls, without opening the View tab: Show Grid and Snap to Grid, which are the View tab's boxes, and
/// Grid Settings..., which opens the Ruler & Grid dialog on the page on view. **Their ids and words are ours**, as the submenu's are.
const CANVAS_GRID_ITEMS: &[Ctl] = &[
    c("CanvasShowGrid", i(Base::Grid)).g(n_!("Show Grid")).check().cmd("view.grid"),
    c("CanvasSnapToGrid", i(Base::Magnet)).g(n_!("Snap to Grid")).check().cmd_with("snap.set", r#"{"grid":true}"#),
    c("CanvasGridSettings", i(Base::Ruler)).g(n_!("Grid Settings...")).cmd("window.rulerGrid"),
];

/// The short menu a right click on no shape opens: Cut, Copy, Paste, Copy Page as Excalidraw, Copy Page as Mermaid, Paste Special...,
/// Hyperlink... and Add Comment, and nothing of a shape. **Paste Special...** opens the Paste Special dialog.
/// **Grid, the first row, is DiaCraft's own addition**: the reference has no Grid entry on this menu, and the submenu stays as a
/// deliberate difference from the reference menu.
pub const EMPTY_CANVAS_MENU: &[Ctl] = &[
    c("CanvasGridMenu", i(Base::Grid)).g(n_!("Grid")).menu(CANVAS_GRID_ITEMS),
    CANVAS_CUT,
    CANVAS_COPY,
    CANVAS_PASTE,
    c("CanvasCopyPageExcalidraw", i(Base::Pages)).g(COPY_PAGE_EXCALIDRAW).cmd("clipboard.copyPageExcalidraw"),
    c("CanvasCopyPageMermaid", i(Base::Pages)).g(COPY_PAGE_MERMAID).cmd("clipboard.copyPageMermaid"),
    CANVAS_PASTE_SPECIAL,
    c("CanvasHyperlink", i(Base::Link)).l(n_!("Hyperlink...")).cmd("window.hyperlinks"),
    c("CanvasAddComment", i(Base::Bubble).with(PLUS)).l(n_!("Add Comment")).cmd("window.newComment"),
];

/// **Process Properties...**, the last row of the menu of an empty part of a BPMN page. Its id and words are ours.
const CANVAS_PROCESS_PROPERTIES: Ctl =
    c("CanvasProcessProperties", i(Base::TextBlock)).g(n_!("Process Properties...")).cmd("window.processProperties");

/// [`EMPTY_CANVAS_MENU`] as a BPMN page has it.
pub const EMPTY_BPMN_CANVAS_MENU: &[Ctl] = &with_last::<{ EMPTY_CANVAS_MENU.len() + 1 }>(EMPTY_CANVAS_MENU, CANVAS_PROCESS_PROPERTIES);

/// What the row that moves the toolbar says while it stands below the ribbon, and the one that hides it while it is hidden. The arrow's menu has the shorter words.
pub(crate) const QUICK_ACCESS_ABOVE: &str = n_!("Show Quick Access Toolbar Above the Ribbon");
pub(crate) const QUICK_ACCESS_ABOVE_SHORT: &str = n_!("Show Above the Ribbon");
pub(crate) const QUICK_ACCESS_SHOW: &str = n_!("Show Quick Access Toolbar");

/// The menu a right click on the ribbon opens. **Their ids are ours.** Add puts the control right-clicked on the Quick Access
/// Toolbar. Customize Quick Access Toolbar... opens the page of Options, greyed until it is built.
/// Toolbar. Customize Quick Access Toolbar... opens its page of Options. The rows about the toolbar's place and its hiding have no command yet, so they are drawn greyed.
pub(crate) const RIBBON_MENU: &[Ctl] = &[
    c("RibbonAddToQuickAccess", i(Base::Star)).g(n_!("Add to Quick Access Toolbar")).cmd("window.quickAccess"),
    c("RibbonCustomizeQuickAccess", i(Base::Gear))
        .g(n_!("Customize Quick Access Toolbar..."))
        .cmd_with("window.options", r#"{"tab":"Quick Access Toolbar"}"#),
    c("RibbonCustomize", i(Base::Gear)).g(n_!("Customize the Ribbon...")).cmd_with("window.options", r#"{"tab":"Customize Ribbon"}"#),
    c("RibbonCollapse", i(Base::Collapse)).g(n_!("Collapse the Ribbon")).cmd_with("window.ribbon", r#"{"collapsed":true}"#),
    c("RibbonHideQuickAccess", i(Base::Eye)).g(n_!("Hide Quick Access Toolbar")).cmd("window.quickAccess"),
    place_row(c("RibbonQuickAccessBelow", i(Base::Collapse)), n_!("Show Quick Access Toolbar Below the Ribbon")),
];

/// The menu a right click on the Quick Access Toolbar, or beside it, opens. **Their ids are ours.** Remove is greyed beside the buttons.
pub(crate) const QUICK_ACCESS_MENU: &[Ctl] = &[
    c("QuickAccessRemove", i(Base::Star)).g(n_!("Remove from Quick Access Toolbar")).cmd("window.quickAccess"),
    c("QuickAccessCustomize", i(Base::Gear))
        .g(n_!("Customize Quick Access Toolbar..."))
        .cmd_with("window.options", r#"{"tab":"Quick Access Toolbar"}"#),
    place_row(c("QuickAccessBelow", i(Base::Collapse)), n_!("Show Quick Access Toolbar Below the Ribbon")),
    c("QuickAccessCustomizeRibbon", i(Base::Gear)).g(n_!("Customize the Ribbon...")).cmd_with("window.options", r#"{"tab":"Customize Ribbon"}"#),
    c("QuickAccessHide", i(Base::Eye)).g(n_!("Hide Quick Access Toolbar")).cmd("window.quickAccess"),
];

/// The menu of the arrow after the Quick Access Toolbar: the commands of the list, each with its tick, More Commands..., the place row and Hide.
/// **Their ids are ours.**
pub(crate) const QUICK_ACCESS_ARROW_MENU: &[Ctl] = &[
    heading("QuickAccessListHeading", n_!("Customize Quick Access Toolbar")),
    listed_row(c("QuickAccessNew", i(Base::Square)), n_!("New"), r#"{"add":"file.new"}"#),
    listed_row(c("QuickAccessOpen", i(Base::Square)), n_!("Open"), r#"{"add":"window.openView"}"#),
    listed_row(c("QuickAccessSave", i(Base::Square)), n_!("Save"), r#"{"add":"file.save"}"#),
    listed_row(c("QuickAccessPrint", i(Base::Square)), n_!("Print"), r#"{"add":"file.print"}"#),
    listed_row(c("QuickAccessUndo", i(Base::Square)), n_!("Undo"), r#"{"add":"edit.undo"}"#),
    listed_row(c("QuickAccessRedo", i(Base::Square)), n_!("Redo"), r#"{"add":"edit.redo"}"#),
    listed_row(c("QuickAccessSpelling", i(Base::Square)), n_!("Spelling"), r#"{"add":"Spelling"}"#),
    listed_row(c("QuickAccessFind", i(Base::Square)), n_!("Find"), r#"{"add":"FindDialog"}"#),
    c("QuickAccessListDivideMore", i(Base::Line)).separator(),
    c("QuickAccessMore", i(Base::Gear)).g(n_!("More Commands...")).cmd_with("window.options", r#"{"tab":"Quick Access Toolbar"}"#),
    c("QuickAccessListDividePlace", i(Base::Line)).separator(),
    place_row(c("QuickAccessListBelow", i(Base::Collapse)), n_!("Show Below the Ribbon")),
    c("QuickAccessListHide", i(Base::Eye)).g(n_!("Hide Quick Access Toolbar")).cmd("window.quickAccess"),
];

/// The menu a right click on a lane opens: the rows of a phase's menu, with Insert 'Swimlane' Before and Insert 'Swimlane' After after the clipboard rows, in a group of their own
/// between two dividers.
pub const LANE_MENU: &[Ctl] =
    swimlane_part_menu!(CANVAS_SWIMLANE_DIVIDE_BEFORE, CANVAS_SWIMLANE_BEFORE, CANVAS_SWIMLANE_AFTER, CANVAS_SWIMLANE_DIVIDE_AFTER);

/// The menu a right click on a phase opens: the shape's rows and DiaCraft's own Swimlane submenu, with no Insert row.
pub const PHASE_MENU: &[Ctl] = swimlane_part_menu!();

/// The rows of the Data submenu of a shape's right-click menu (row 9: Shape Data... opens the Shape Data pane, Define Shape Data... the dialog, and Edit Data Graphic... the
/// dialog of the data graphic the shape has), Show Linked Row, which goes to the shape's row in the External Data window (greyed for a shape linked to none, and a list of the data sets for one linked to rows of several), and Unlink from
/// Row, which takes the shapes' links to rows away (`link-data.md`; greyed while no shape selected has one). The places of these two under the other two are ours. **Their
/// ids are ours.**
const CANVAS_DATA_ITEMS: &[Ctl] = &[
    c("CanvasShapeData", i(Base::Window)).g(n_!("Shape Data...")).cmd_with("window.pane", r#"{"pane":"shape_data","shown":true}"#),
    c("CanvasDefineShapeData", i(Base::Table)).g(n_!("Define Shape Data...")).cmd("window.defineShapeData"),
    c("CanvasDataGraphicFields", i(Base::Window)).l(n_!("Data Graphic Fields")).check().cmd_with("window.pane", r#"{"pane":"data_graphic_fields"}"#),
    c("CanvasEditDataGraphic", i(Base::Chart)).g(n_!("Edit Data Graphic...")).cmd("window.editDataGraphic"),
    c("CanvasRemoveDataGraphic", i(Base::Chart).with(Badge::Cross)).l(n_!("Remove Data Graphic")).cmd("data_graphic.remove"),
    c("CanvasShowLinkedRow", i(Base::Link)).g(n_!("Show Linked Row")).cmd("window.showLinkedRow"),
    c("CanvasUnlinkRow", i(Base::Link).with(Badge::Cross)).g(n_!("Unlink from Row")).cmd("window.unlinkFromRow"),
];

/// The Data submenu of a shape whose selection takes rows of a simulation: the rows of [`CANVAS_DATA_ITEMS`] and **Add Simulation Rows**, which adds the rows of Shape Data that a run reads,
/// empty, to the activities and sequence flows selected. The menu has it in place of the plain Data when one of them is selected (`ribbon/controls/selection_rows.rs`). Its id and words
/// are ours.
pub(crate) const CANVAS_DATA_WITH_ROWS: Ctl = c("CanvasData", i(Base::Table)).l(n_!("Data")).menu(CANVAS_DATA_ITEMS_AND_ROWS);

const CANVAS_DATA_ITEMS_AND_ROWS: &[Ctl] = &with_last::<{ CANVAS_DATA_ITEMS.len() + 1 }>(CANVAS_DATA_ITEMS, CANVAS_SIMULATION_ROWS);

const CANVAS_SIMULATION_ROWS: Ctl = c("CanvasSimulationRows", i(Base::Table)).g(n_!("Add Simulation Rows")).cmd("simulation.rows_add");

/// The Data submenu of a connector's menu, which a sequence flow selected adds to it (`ribbon/controls/selection_rows.rs`). Its rows are the shape's `Data` rows and **Add Simulation
/// Rows**, which adds the rows of Shape Data that a run reads, empty, to the activities and sequence flows selected. Its id is ours.
pub(crate) const CONNECTOR_DATA: Ctl = c("ConnectorData", i(Base::Table)).l(n_!("Data")).menu(CONNECTOR_DATA_ITEMS);

const CONNECTOR_DATA_ITEMS: &[Ctl] = &with_last::<{ CANVAS_DATA_ITEMS.len() + 1 }>(CANVAS_DATA_ITEMS, CONNECTOR_SIMULATION_ROWS);

const CONNECTOR_SIMULATION_ROWS: Ctl = c("ConnectorSimulationRows", i(Base::Table)).g(n_!("Add Simulation Rows")).cmd("simulation.rows_add");

/// The rows of the menu a right click on a connector opens (Cut, Copy, Paste, Delete, **Edit Text**, Bring to Front and Send to Back are the rows the one-dimensional
/// shape's menu pictures, in its order; Edit Text opens the text of the connector right-clicked as F2 and a double click do, `window.editText`), and the rows of a connector's own: **Right-Angle Connector**, **Straight Connector** and
/// **Curved Connector** (each sends `connector.style` with the connectors selected, which routes them again; their place above Reset Connector and their words are ours,
/// the design call), **Reset Connector**, which "is on a connector's right-click menu", and the Reroute choices, which the
/// specifications give no menu of their own; they are put here, where Reset Connector is. **Their ids are ours.**
pub const CONNECTOR_MENU: &[Ctl] = &[
    c("ConnectorCut", i(Base::Scissors)).l(n_!("Cut")).cmd("clipboard.cut"),
    c("ConnectorCopy", i(Base::Pages)).l(n_!("Copy")).cmd("clipboard.copy"),
    c("ConnectorPaste", i(Base::Clipboard)).l(n_!("Paste")).cmd("clipboard.paste"),
    c("ConnectorCopyDrawio", i(Base::Pages)).g(COPY_DRAWIO).cmd("clipboard.copyDrawio"),
    c("ConnectorCopyExcalidraw", i(Base::Pages)).g(COPY_EXCALIDRAW).cmd("clipboard.copyExcalidraw"),
    c("ConnectorCopyMermaid", i(Base::Pages)).g(COPY_MERMAID).cmd("clipboard.copyMermaid"),
    c("ConnectorDelete", i(Base::Page).with(Badge::Cross)).l(n_!("Delete")).cmd("shape.delete"),
    c("ConnectorGroupMenu", i(Base::Group)).l(n_!("Group")).menu(CANVAS_GROUP_ITEMS),
    c("ConnectorContainer", i(Base::Container)).l(n_!("Container")).cmd("window.containerDo").menu(CONTAINER_MENU_ITEMS),
    c("ConnectorHyperlink", i(Base::Link)).l(n_!("Hyperlink...")).cmd("window.hyperlinks"),
    c("ConnectorAddComment", i(Base::Bubble).with(PLUS)).l(n_!("Add Comment")).cmd("window.newComment"),
    c("ConnectorEditText", i(Base::TextBlock)).l(n_!("Edit Text")).cmd("window.editText"),
    c("ConnectorData", i(Base::Table)).l(n_!("Data")).menu(CANVAS_DATA_ITEMS),
    c("ConnectorFormatShape", i(Base::Swatches)).g(n_!("Format Shape")).cmd_with("window.pane", r#"{"pane":"format_shape","shown":true}"#),
    c("ConnectorBringToFront", i(Base::Front)).l(n_!("Bring to Front")).menu(FRONT_ITEMS),
    c("ConnectorSendToBack", i(Base::Back)).l(n_!("Send to Back")).menu(BACK_ITEMS),
    c("ConnectorRightAngleConnector", i(Base::Connector)).g(n_!("Right-Angle Connector")).cmd_with("connector.style", r#"{"style":"right_angle"}"#),
    c("ConnectorStraightConnector", i(Base::Line)).g(n_!("Straight Connector")).cmd_with("connector.style", r#"{"style":"straight"}"#),
    c("ConnectorCurvedConnector", i(Base::Arc)).g(n_!("Curved Connector")).cmd_with("connector.style", r#"{"style":"curved"}"#),
    c("ConnectorReverseEnds", i(Base::Swap)).g(n_!("Reverse Ends")).cmd("arrange.reverseEnds"),
    c("ConnectorResetConnector", i(Base::Refresh)).l(n_!("Reset Connector")).cmd("connector.reset"),
    c("ConnectorReroute", i(Base::Connector)).g(n_!("Reroute")).menu(REROUTE_ITEMS),
];

/// The rows of the menu at the right of the Connector button of Home, Tools: the three routing styles for the connectors selected, as the connector's right-click menu
/// has them (`connector.style`), and **Reverse Ends**. **Their ids and captions are ours**: the map gives the button no menu, and the
/// button itself still picks the Connector tool.
pub(super) const CONNECTOR_TOOL_ITEMS: &[Ctl] = &[
    c("ConnectorToolRightAngle", i(Base::Connector)).g(n_!("Right-Angle Connector")).cmd_with("connector.style", r#"{"style":"right_angle"}"#),
    c("ConnectorToolStraight", i(Base::Line)).g(n_!("Straight Connector")).cmd_with("connector.style", r#"{"style":"straight"}"#),
    c("ConnectorToolCurved", i(Base::Arc)).g(n_!("Curved Connector")).cmd_with("connector.style", r#"{"style":"curved"}"#),
    c("ConnectorToolReverseEnds", i(Base::Swap)).g(n_!("Reverse Ends")).cmd("arrange.reverseEnds"),
];

/// The rows that move the toolbar below the ribbon and hide it, whose words and parameters follow where the toolbar is (`window/title_bar/quick_access/rows.rs`).
/// A row is written as `c("..", ..)` where it is made: the help check finds the ids of the controls by that text.
const fn place_row(row: Ctl, label: &'static str) -> Ctl {
    row.g(label).cmd("window.quickAccess")
}

/// A command the arrow's menu ticks, sending `add` while it is not on the toolbar.
const fn listed_row(row: Ctl, label: &'static str, add: &'static str) -> Ctl {
    row.g(label).cmd_with("window.quickAccess", add).check()
}

/// `rows` with `last` after them.
const fn with_last<const N: usize>(rows: &[Ctl], last: Ctl) -> [Ctl; N] {
    let mut all = [last; N];
    let mut at = 0;
    while at < rows.len() {
        all[at] = rows[at];
        at += 1;
    }
    all
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/ribbon/spec/canvas_menus/tests.rs"]
mod tests;
