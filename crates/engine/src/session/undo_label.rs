//! What each step of the undo history is called (`docs/commands/app.md`).
//!
//! One row for each gesture whose name a command chooses. The first block holds the names the reference app was read to give them, written as it writes them, letter case included. The second
//! holds the names of the gestures it was not read for: DiaCraft's own, until a follow-up writes the reference's here, and nowhere else. A step whose name is not in
//! this table (Delete, Cut, Paste and the rest) is named by its command as it is. The names are fixed English words.
//!
//! A step is named after the edit has run (`crate::Session::edit_named`), so a result can choose the name: `by_list_change` is the one rule that does.

// ---- read from the reference --------------------------------------------------------------------------------------------------------------------------

/// A master dropped on the page that joins no list, and an AutoConnect that names a master.
pub(crate) const DROP_ON_PAGE: &str = "Drop On Page";
/// A shape dropped or moved so that it joins a classifier's list.
const INSERT_INTO_LIST: &str = "Insert into List";
/// An item moved out of its list.
const REMOVE_FROM_LIST: &str = "Remove from List";
/// One shape dragged, no list changed (and a program's move).
pub(crate) const MOVE_OBJECT: &str = "Move Object";
/// Several shapes dragged, an arrow key on one shape or several, and a program's move of several.
pub(crate) const MOVE_OBJECTS: &str = "Move Objects";
/// A control handle dragged.
pub(crate) const MODIFY_CONTROL: &str = "Modify Control";
/// A connector's leg dragged.
pub(crate) const MANUAL_EDIT: &str = "Manual Edit";
/// Shapes sized by their handles (`shape.resize`), the line behind a phase of a flowchart dragged, a phase or a lane sized by a handle (`swimlane.resize`), and the end of a connector or of a drawn line
/// dragged (`connector.reconnect`).
pub(crate) const SIZE_OBJECT: &str = "Size Object";
/// Several shapes sized as one by the box round them (`shape.resize` with `ids`).
pub(crate) const SIZE_OBJECTS: &str = "Size Objects";
/// Text typed into a shape and committed.
pub(crate) const SET_TEXT: &str = "Set Text";
/// A correction of AutoCorrect, a step of its own above the text's [`SET_TEXT`].
pub(crate) const AUTOCORRECT: &str = "AutoCorrect";
/// The page on view changed (`Session::note_page_shown`).
pub(crate) const GO_TO_PAGE: &str = "Go To Page";
/// The page on view changed by the keys that turn to the next tab or the one before (Ctrl+Page Down and Ctrl+Page Up).
pub const NEXT_PAGE: &str = "Next Page";
pub const PREVIOUS_PAGE: &str = "Previous Page";
/// The Align items of Home, one for each side and middle.
pub(crate) const ALIGN_LEFT: &str = "Align Left";
pub(crate) const ALIGN_CENTER: &str = "Align Center";
pub(crate) const ALIGN_RIGHT: &str = "Align Right";
pub(crate) const ALIGN_TOP: &str = "Align Top";
pub(crate) const ALIGN_MIDDLE: &str = "Align Middle";
pub(crate) const ALIGN_BOTTOM: &str = "Align Bottom";
/// A ruler's zero moved by hand or put back, and the Ruler and Grid dialog.
pub(crate) const RULER_AND_GRID: &str = "Ruler & Grid";
/// The Text dialog's OK.
pub const CHARACTER_PROPERTIES: &str = "Character Properties";
/// Ctrl+D.
pub(crate) const DUPLICATE: &str = "Duplicate";
/// The OK of Paste Special, and a format of the clipboard pasted by its name (the window's `label`).
pub const PASTE_SPECIAL: &str = "Paste Special";
/// Home, Change Shape.
pub(crate) const CHANGE_SHAPE: &str = "Change Shape";
/// Every turn of shapes that the caller does not name: the quarter turns of Ctrl+R and Ctrl+L, the rotation handle and `shape.rotate`.
pub(crate) const ROTATE_SHAPE: &str = "Rotate Shape";
/// A flip.
pub(crate) const FLIP_SHAPE: &str = "Flip Shape";
/// The Shape Name dialog's OK, and `shape.rename`.
pub(crate) const SPECIAL_PROPERTIES: &str = "Special Properties";
/// Edit Points: a vertex dragged or nudged, a segment bent or straightened, a curve's mark dragged, an arc's eccentricity set.
pub(crate) const EDIT_SEGMENT: &str = "Edit Segment";
/// Edit Points: a Ctrl+click or Insert adds a vertex.
pub(crate) const ADD_VERTEX: &str = "Add Vertex";
/// Edit Points: the vertex selected taken out.
pub(crate) const DELETE_VERTEX: &str = DELETE;
/// New Pattern, and a pattern deleted. Its properties are [`MASTER_PROPERTIES`].
pub(crate) const NEW_PATTERN: &str = "New Custom Pattern";
pub(crate) const CLEAR: &str = "Clear";
/// Bring Forward and Send Backward, of the Bring to Front and Send to Back menus.
pub const BRING_FORWARD: &str = "Bring Forward";
pub const SEND_BACKWARD: &str = "Send Backward";
/// A page's edge dragged with Ctrl held: the window's batch.
pub const CHANGE_PAGE_DIMENSIONS: &str = "Change Page Dimensions";
/// Reverse Ends: the ends of a connector swapped.
pub(crate) const SWAP_ENDS: &str = "Swap Ends";
/// Right Angle, Straight and Curved on connectors, of the Connectors menu and of a connector's own.
pub(crate) const RIGHT_ANGLE_CONNECTOR: &str = "Right-Angle Connector";
pub(crate) const STRAIGHT_CONNECTOR: &str = "Straight Connector";
pub(crate) const CURVED_CONNECTOR: &str = "Curved Connector";
/// Reset Connector.
pub(crate) const REROUTE_CONNECTOR: &str = "Reroute Connector";
pub const BRING_TO_FRONT: &str = "Bring to Front";
pub const SEND_TO_BACK: &str = "Send to Back";
/// A shape's context command that runs a behaviour of its master.
pub(crate) const SHAPE_ACTION: &str = "Shape Action";
/// A value typed in the Shape Data window.
pub(crate) const SHAPE_DATA: &str = "Shape Data";
/// A scenario of the simulation added.
pub(crate) const NEW_SCENARIO: &str = "New Scenario";
/// The settings of a scenario changed.
pub(crate) const SCENARIO_SETTINGS: &str = "Scenario Settings";
/// A scenario of the simulation deleted.
pub(crate) const DELETE_SCENARIO: &str = "Delete Scenario";
/// Values given to shapes or resources in a scenario.
pub(crate) const SIMULATION_VALUES: &str = "Simulation Values";
/// An edit of the drawing's list of roles and entities, with what it changes on the activities.
pub(crate) const RESOURCES: &str = "Resources";
/// Shape data sets applied to shapes.
pub(crate) const APPLY_SET: &str = "Apply set";
/// A comment's text committed (a new comment with its text is one step, named so too).
pub(crate) const MODIFY_COMMENT_TEXT: &str = "Modify Comment Text";
/// Insert, Swimlane, and the Swimlane tile dropped on a lane.
pub(crate) const INSERT_SWIMLANE: &str = "Insert Swimlane";
/// The Hyperlinks dialog's OK.
pub const INSERT_HYPERLINKS: &str = "Insert Hyperlinks";
pub(crate) const INSERT_PICTURE: &str = "Insert Picture";
pub(crate) const HIDE_PICTURE: &str = "Hide Picture";
pub(crate) const SHOW_PICTURE: &str = "Show Picture";
pub(crate) const DELETE_PICTURE: &str = "Delete Picture";
/// Home, Shape Styles, Quick Styles, Allow Themes, cleared (and ticked again).
pub(crate) const ALLOW_THEMES: &str = "Allow Themes";
/// Home, Shape Styles, Quick Styles, Remove Theme.
pub(crate) const REMOVE_THEME: &str = "Remove Theme";
/// Design, Variants, More, Colors, Effects or Connectors, a choice for the page.
pub(crate) const APPLY_THEME_TO_PAGE: &str = "Apply Theme to Page";
/// Group on one member of a group.
pub const GROUP: &str = "Group";
/// No Data Graphic.
pub(crate) const REMOVE_DATA_GRAPHIC: &str = "Remove Data Graphic";
/// A tile of the Data Graphics gallery clicked with a field highlighted.
pub(crate) const APPLY_CALLOUT: &str = "Apply Callout for Recordset field";
/// Apply after Linking Data to Shapes turned on or off (the caption of the menu item).
pub(crate) const APPLY_AFTER_LINK: &str = "Apply after Linking Data to Shapes";
/// Data, Display Data, Insert Legend.
pub(crate) const INSERT_LEGEND: &str = "Insert Legend";
/// A guide dragged out of a ruler, or a guide point out of the corner where the rulers meet.
pub(crate) const ADD_GUIDE: &str = "Add Guide";
/// Delete of the selected guides, points and lines (the Undo caption of a point, of a line and of several together).
pub const DELETE: &str = "Delete";
/// A line guide dragged to another place (the Undo caption was Set Pin); a guide point's move is [`MOVE_OBJECTS`].
pub(crate) const SET_PIN: &str = "Set Pin";
/// Ungroup, of one group or of several (also of a shape whose only members are its data graphic's, which is left as it is).
pub(crate) const UNGROUP: &str = "Ungroup";
/// Insert, Container, with shapes selected and with none.
pub(crate) const DROP_CONTAINER: &str = "Drop Container";
/// What the Format Shape pane changes of a fill, and a program's change of a fill's transparency or pattern.
pub const FILL_EFFECTS: &str = "Fill Effects";
/// What the Format Shape pane changes of a line, and a program's change of a line's transparency, cap, compound type, rounding or arrow size.
pub const LINE_STYLE: &str = "Line Style";
/// A tile of the Quick Styles gallery, of the ribbon or of the mini toolbar.
pub(crate) const APPLY_QUICK_STYLES: &str = "Apply Quick Styles";
/// An ellipse or a circle drawn with the Ellipse tool.
pub(crate) const ADD_OVAL: &str = "Add Oval";
/// A stroke of the Freeform tool, with two ends or closed.
pub(crate) const DRAW_SHAPE: &str = "Draw Shape";
/// A rectangle drawn with the Rectangle tool.
pub(crate) const ADD_RECTANGLE: &str = "Add Rectangle";
/// A line, an arc, or a pencil or freeform stroke drawn as one segment: a 1-D shape.
pub(crate) const ADD_ONE_D_SHAPE: &str = "Add 1-D Shape";
/// A path carried on from either end of a drawn shape, with every tool that goes on.
pub(crate) const ADD_SEGMENT: &str = "Add Segment";
/// Two-dimensional shapes placed, sized or turned with Size & Position.
pub const SIZE_POSITION_TWO_D: &str = "Size & Position 2-D";
/// Lines and connectors, the fields of a line: its ends, its length, its height and its angle.
pub const SIZE_POSITION_ONE_D: &str = "Size & Position 1-D";
/// Lines and two-dimensional shapes changed together in Size & Position, and a guide moved or turned there.
pub const SIZE_POSITION: &str = "Size & Position";
/// A page that is not a background added: the page tabs' plus, Shift+F11, Insert, New Page and Blank Page.
pub const NEW_PAGE: &str = "New Page";
/// A page tab's right click, Insert, then OK in Page Setup (the window's batch around `page.add`).
pub const INSERT_PAGE: &str = "Insert Page";
/// Insert, New Page, Duplicate This Page, and the page tab's Duplicate (`page.duplicate`).
pub(crate) const DUPLICATE_PAGE: &str = "Duplicate Page";
/// Process, Subprocess, Create New (`process.create_subprocess`).
pub(crate) const NEW_SUB_PROCESS: &str = "New Sub-Process";
/// Process, Subprocess, Create from Selection (`process.move_to_subprocess`).
pub(crate) const MOVE_TO_SUB_PROCESS: &str = "Move to Sub-Process";

// ---- not read yet: DiaCraft's own names -----------------------------------------------------------------------------------------------------

/// `shape.distribute`, and the Distribute Shapes dialog's OK, with or without guides.
pub(crate) const DISTRIBUTE_SHAPES: &str = "Distribute Shapes";
/// `shape.align_shapes`, and the Align Shapes dialog's OK, with or without its guide.
pub(crate) const ALIGN_SHAPES: &str = "Align Shapes";
/// Home, Arrange, Position, Distribute Horizontally, with or without guides.
pub const DISTRIBUTE_HORIZONTAL_SPACING: &str = "Distribute Horizontal Spacing";
/// Home, Arrange, Position, Distribute Vertically, with or without guides.
pub const DISTRIBUTE_VERTICAL_SPACING: &str = "Distribute Vertical Spacing";
/// Home, Arrange, Position, Array Shapes... (`shape.array`).
pub(crate) const ARRAY_SHAPES: &str = "Arraying Selection";
/// Home, Arrange, Position, Move Shapes... (`shape.move_by`), with or without a copy.
pub(crate) const MOVE_SHAPES_BY: &str = "Moving Selection";
pub(crate) const GROUP_SHAPES: &str = "Group";
/// Connectors, with nothing selected (a page's style for its new connectors), and a routing style that the menu does not have.
pub(crate) const CONNECTOR_STYLE: &str = "Connector style";
/// The ribbon's Fill, Line, and the Format Shape pane.
pub(crate) const FORMAT_SHAPES: &str = "Format shapes";
/// The ribbon's Font Size and Bold, and the Text dialog's Font and Paragraph tabs.
pub(crate) const FORMAT_TEXT: &str = "Format text";
/// A formula entered in a ShapeSheet cell; a cell cleared is "Clear formula".
pub(crate) const ENTER_FORMULA: &str = "Set Formula or Name";
/// An AutoConnect that names no master: a copy, or a join of two shapes.
pub const AUTOCONNECT: &str = "AutoConnect";
/// The Org Chart's Card Styles gallery.
pub(crate) const CHANGE_ORG_CHART_STYLE: &str = "Change Org Chart Style";
/// The Shape Data Sets window's Add, Rename, Define and Delete: a set added any way is the step Define Shape Data, as one defined is, and a Delete is Data Set Delete. A Rename keeps DiaCraft's own name.
pub(crate) const ADD_SHAPE_DATA_SET: &str = "Define Shape Data";
pub(crate) const RENAME_SHAPE_DATA_SET: &str = "Rename Shape Data Set";
pub(crate) const DEFINE_SHAPE_DATA_SET: &str = "Define Shape Data";
pub(crate) const DELETE_SHAPE_DATA_SET: &str = "Data Set Delete";
/// Shapes dropped on another page's tab, or `shape.transfer_page`: moved there, or with Ctrl (`copy`) copied there.
pub(crate) const MOVE_TO_PAGE: &str = "Move Shapes to Page";
pub(crate) const COPY_TO_PAGE: &str = "Copy Shapes to Page";
/// The Delete Master command of a stencil's or the drawing's master list.
pub(crate) const DELETE_MASTER: &str = "Delete Master";
/// The Drawing Explorer's rename of a style: DiaCraft's own name.
pub(crate) const RENAME_STYLE: &str = "Rename Style";
/// A style made, changed, deleted or given to shapes, from Define Styles, Drawing Explorer or a program.
pub const DEFINE_STYLES: &str = "Define Styles";
/// The boxes of Protect Document.
pub(crate) const PROTECT_DOCUMENT: &str = "Protect Document";
/// The Update of a master window.
pub(crate) const MASTER_CHANGES: &str = "Master Changes";
/// Master Properties, and a master renamed.
pub(crate) const MASTER_PROPERTIES: &str = "Master Properties";
/// A master's icon drawn from its shapes, and one set by hand.
pub(crate) const UPDATE_ICON: &str = "Update Icon";
pub(crate) const EDIT_ICON: &str = "Edit Icon";
/// New Master, the masters that page shapes or other masters are dropped onto a stencil as, Cut and Paste of masters and Move Master.
pub(crate) const NEW_MASTER: &str = "New Master";
pub(crate) const DROP_ON_STENCIL: &str = "Drop On Stencil";
pub(crate) const CUT_MASTER: &str = "Cut";
pub(crate) const PASTE_MASTER: &str = "Paste";
pub(crate) const MOVE_MASTER: &str = "Move Master";
pub(crate) const ADD_TO_MY_SHAPES: &str = "Add to My Shapes";
/// The drawing's language set (`document.language`): DiaCraft's own name.
pub(crate) const SET_DOCUMENT_LANGUAGE: &str = "Set Document Language";
/// The Spelling command's Change, Change All, Delete and Delete All.
pub(crate) const CHANGE_SPELLING: &str = "Change Spelling";
pub(crate) const CHANGE_ALL_SPELLING: &str = "Change All";
pub(crate) const DELETE_REPEATED_WORD: &str = "Delete Repeated Word";
pub(crate) const DELETE_ALL_REPEATED: &str = "Delete All Repeated Words";
/// The language, or Do not check spelling, of text set in the Language window.
pub const SET_LANGUAGE: &str = "Language";
/// Process, Subprocess, Link to Existing (`process.link_subprocess`): DiaCraft's own name.
pub(crate) const LINK_TO_SUB_PROCESS: &str = "Link to Sub-Process";

// ---- the rules that let a result, or the kinds of the shapes, choose -------------------------------------------------------------------------------

/// The classifier lists each of some shapes was an item of, before a step and after it (`draw::container::classifier_lists_held`), the shapes in the same order both times.
pub(crate) type ListsHeld = Vec<Vec<u32>>;

/// The name a step of Size & Position takes from the shapes it changes, `true` for one that is a line or a connector: [`SIZE_POSITION_TWO_D`] when all are two-dimensional,
/// [`SIZE_POSITION_ONE_D`] when all are one-dimensional, [`SIZE_POSITION`] for shapes of both kinds or none.
#[must_use]
pub fn size_position(one_d: impl IntoIterator<Item = bool>) -> &'static str {
    let (mut two, mut one) = (false, false);
    for is_line in one_d {
        one |= is_line;
        two |= !is_line;
    }
    match (two, one) {
        (true, false) => SIZE_POSITION_TWO_D,
        (false, true) => SIZE_POSITION_ONE_D,
        _ => SIZE_POSITION,
    }
}

/// The name a change of the lists gives a step: [`INSERT_INTO_LIST`] when one of the shapes is in a list it was not in before, else [`REMOVE_FROM_LIST`] when one left a list it was in, else
/// `None`, which keeps the command's own name. `was` and `now` are the lists of the same shapes in the same order; a shape the step made held none before.
pub(crate) fn by_list_change(was: &ListsHeld, now: &ListsHeld) -> Option<&'static str> {
    let none: Vec<u32> = Vec::new();
    let held = |lists: &ListsHeld, at: usize| lists.get(at).unwrap_or(&none).iter().copied().collect::<std::collections::HashSet<u32>>();
    let mut left = false;
    for at in 0..now.len().max(was.len()) {
        let (before, after) = (held(was, at), held(now, at));
        if after.iter().any(|list| !before.contains(list)) {
            return Some(INSERT_INTO_LIST);
        }
        left |= before.iter().any(|list| !after.contains(list));
    }
    left.then_some(REMOVE_FROM_LIST)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/session/undo_label/tests.rs"]
mod tests;
