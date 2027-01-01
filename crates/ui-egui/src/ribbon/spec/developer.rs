//! The Developer tab, and the Show ShapeSheet and Operations menus.

use diacraft_i18n::n_;

use super::home::{DRAWING_TOOLS, GROUP_ITEMS};
use super::{Ctl, NONE, PLUS, Slot, Tab, c, g, i};
use crate::window::icons::Base;

/// The rows of the Shape Operations menus: the commands of the shapes' outlines, with `$extra` before the last, Update Alignment Box.
macro_rules! operations_menu {
    ($($extra:expr),*) => {
        &[
            // i18n: Shape operation: one shape with the outline of all the shapes selected.
            c("ShapesObjectUnion", i(Base::Rect)).g(n_!("Union")).cmd("operations.union"),
            // i18n: Shape operation: one shape of the shapes selected, with a hole where they overlap.
            c("ShapesObjectCombine", i(Base::Rect)).g(n_!("Combine")).cmd("operations.combine"),
            // i18n: Shape operation: cut the shapes selected into the pieces their outlines make.
            c("ShapesObjectFragment", i(Base::Rect)).g(n_!("Fragment")).cmd("operations.fragment"),
            // i18n: Shape operation: keep only the part that all the shapes selected share.
            c("ShapesObjectIntersect", i(Base::Rect)).g(n_!("Intersect")).cmd("operations.intersect"),
            // i18n: Shape operation: take the other shapes selected away from the first one.
            c("ShapesObjectSubtract", i(Base::Rect)).g(n_!("Subtract")).cmd("operations.subtract"),
            // i18n: Shape operation: join the lines selected end to end into one path.
            c("ShapesObjectJoin", i(Base::Rect)).g(n_!("Join")).cmd("operations.join"),
            // i18n: Shape operation: cut the lines selected where they cross.
            c("ShapesObjectTrim", i(Base::Rect)).l(n_!("Trim")).cmd("operations.trim"),
            // i18n: Shape operation: draw outlines at a distance from the shape selected.
            c("ShapesObjectOffset", i(Base::Rect)).g(n_!("Offset")).cmd("operations.offsetDialog"),
            $($extra,)*
            c("ShapesObjectUpdateAlignmentBox", i(Base::Rect)).g(n_!("Update Alignment Box")).cmd("operations.updateAlignmentBox"),
        ]
    };
}

/// The three items of Show ShapeSheet's menu: the sheet of the shape selected, of the page on view and of the document. Shape needs a shape selected (`sheet_open_verdict`).
const SHEET_ITEMS: &[Ctl] = &[
    // i18n: A row of Show ShapeSheet: the sheet of the shape selected.
    c("ShowShapeSheetShape", i(Base::Table)).l(n_!("Shape")).cmd_with("window.shapesheet", r#"{"of":"shape"}"#),
    // i18n: A row of Show ShapeSheet, the sheet of the page; also the button that adds a page.
    c("ShowShapeSheetPage", i(Base::Table)).l(n_!("Page")).cmd_with("window.shapesheet", r#"{"of":"page"}"#),
    // i18n: A row of Show ShapeSheet: the sheet of the document.
    c("ShowShapeSheetDocument", i(Base::Table)).l(n_!("Document")).cmd_with("window.shapesheet", r#"{"of":"document"}"#),
];

/// The first row of the right-click menus of a shape and of the page while the Developer tab is on: the sheet of the shape under the
/// pointer, or the page's when the click was on no shape. **The id is ours.**
pub(crate) const CANVAS_SHOW_SHEET: Ctl = c("CanvasShowShapeSheet", i(Base::Table)).l(n_!("Show ShapeSheet")).cmd_with("window.shapesheet", "{}");
/// The Operations menu: Union, Combine, Fragment, Intersect, Subtract, Join, Trim and Offset run the window's `operations.*` commands on the shapes selected
/// (Offset's row opens its dialog, `operations.offsetDialog`) and are enabled when the engine says the operation can run on them (`operations.rs`); Update Alignment Box runs
/// `operations.updateAlignmentBox` and is enabled with a shape selected. **The Developer tab's menu has the nine items the map lists** (`OperationsMenu`): Fit Curve is not among
/// them (R200 lists `FitCurve` and `FitCurveDialog` as commands that are not on the ribbon), so the tab that is ours, Draw, is where it is ([`DRAW_OPERATIONS`]).
const OPERATIONS: &[Ctl] = operations_menu!();

/// The Draw tab's Shape Operations menu (ours): the items of [`OPERATIONS`] with **Fit Curve** (`FitCurveDialog`, which opens the dialog,
/// `operations.fitCurveDialog`), a DiaCraft extra that the reference app's ribbon does not have. Both menus run the same commands and are enabled alike.
pub(super) const DRAW_OPERATIONS: &[Ctl] = operations_menu!(c("FitCurveDialog", i(Base::Rect)).g(n_!("Fit Curve")).cmd("operations.fitCurveDialog"));

/// The label of the Developer tab.
pub(crate) const DEVELOPER_TAB: &str = n_!("Developer");

pub(super) static DEVELOPER: Tab = Tab {
    id: "TabDeveloper",
    label: DEVELOPER_TAB,
    key: "L",
    groups: &[
        g(
            "GroupCode",
            // i18n: The name of the Developer tab's group for macros and program code.
            n_!("Code"),
            true,
            i(Base::Gear),
            &[
                Slot::Big(c("VisualBasic", i(Base::Gear)).k("V").g(n_!("Visual Basic"))),
                Slot::Big(c("MacroPlayDeveloper", i(Base::Play)).k("PM").g(n_!("Macros"))),
                Slot::Stack(&[
                    c("MacroRecord", i(Base::Play)).k("R").l(n_!("Record Macro")),
                    c("MacroRecorderPause", i(Base::Play)).k("S").g(n_!("Pause Recording")),
                    c("MacroSecurity", i(Base::Gear)).k("AS").l(n_!("Macro Security")),
                ]),
                Slot::Stack(&[
                    c("RecorderStop", i(Base::Play)).g(n_!("Stop Recording")),
                    c("RecorderResume", i(Base::Play)).g(n_!("Resume Recording")),
                ]),
            ],
        )
        .k("ZC"),
        g("GroupAddins", n_!("Add-ins"), true, i(Base::Gear), &[Slot::Big(c("ComAddInsDialog", i(Base::Gear)).k("J").l(n_!("COM Add-ins")))]).k("ZA"),
        g(
            "GroupControls",
            n_!("Controls"),
            true,
            i(Base::Window),
            &[
                Slot::Big(c("ControlsGallery", i(Base::Window)).g(n_!("Insert")).menu(NONE)),
                Slot::Stack(&[
                    c("DesignMode", i(Base::Pencil)).k("DM").g(n_!("Design Mode")),
                    c("ControlProperties", i(Base::Table)).k("L").g(n_!("Properties")),
                    c("ViewVisualBasicCode", i(Base::Page)).k("C").g(n_!("View Code")),
                ]),
            ],
        )
        .k("ZN"),
        g(
            "GroupShapeDesign",
            n_!("Shape Design"),
            true,
            i(Base::Table),
            &[
                Slot::Big(
                    c("ShowShapeSheet", i(Base::Table)).k("H").l(n_!("Show ShapeSheet")).cmd_with("window.shapesheet", "{}").split(SHEET_ITEMS),
                ),
                Slot::Stack(&[
                    c("DeveloperDrawingTools", i(Base::Rect)).k("T").g(n_!("Drawing Tools")).split(DRAWING_TOOLS).cmd("tool.rectangle"),
                    c("OperationsMenu", i(Base::Rect)).k("O").l(n_!("Operations")).menu(OPERATIONS),
                    c("ObjectsGroupMenu", i(Base::Group)).k("AG").l(n_!("Group")).menu(GROUP_ITEMS),
                ]),
                Slot::Stack(&[
                    c("ShapeName", i(Base::TextA)).k("N").l(n_!("Shape Name")),
                    c("ShapeBehavior", i(Base::Gear)).k("B").l(n_!("Behavior")).cmd("window.behavior"),
                    c("ShapeProtection", i(Base::Gear)).k("PR").l(n_!("Protection")).cmd("window.protection"),
                ]),
            ],
        )
        .k("ZD"),
        g(
            "GroupNewStencil",
            n_!("Stencil"),
            true,
            i(Base::Pages),
            &[
                Slot::Big(
                    c("NewBlankStencilUS", i(Base::Pages).with(PLUS))
                        .k("F")
                        .l(n_!("New Stencil (US Units)"))
                        .cmd_with("stencil.new", r#"{"units":"us"}"#),
                ),
                Slot::Big(
                    c("NewBlankStencilMetric", i(Base::Pages).with(PLUS))
                        .k("E")
                        .l(n_!("New Stencil (Metric)"))
                        .cmd_with("stencil.new", r#"{"units":"metric"}"#),
                ),
            ],
        )
        .k("ZS"),
        g(
            "GroupShowHideDeveloper",
            n_!("Show/Hide"),
            true,
            i(Base::Eye),
            &[Slot::Stack(&[
                c("DocumentStencil", i(Base::Pages)).k("U").l(n_!("Document Stencil")).check().cmd("window.documentStencil"),
                c("DrawingExplorer", i(Base::Window))
                    .k("W")
                    .l(n_!("Drawing Explorer"))
                    .check()
                    .cmd_with("window.pane", r#"{"pane":"drawing_explorer"}"#),
                c("MasterExplorer", i(Base::Window))
                    .k("M")
                    .l(n_!("Master Explorer"))
                    .check()
                    .cmd_with("window.pane", r#"{"pane":"master_explorer"}"#),
            ])],
        )
        .k("ZH"),
        g(
            "GroupSdkTools",
            n_!("Tools"),
            true,
            i(Base::Gear),
            &[Slot::Stack(&[
                c("EventMonitor", i(Base::Eye)).k("K").g(n_!("Event Monitor")),
                c("PersistentEvents", i(Base::Gear)).k("Q").g(n_!("Persistent Events")),
                c("PrintShapeSheet", i(Base::Table)).k("X").g(n_!("Print ShapeSheet")),
            ])],
        )
        .k("ZT"),
    ],
};

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/ribbon/spec/developer/tests.rs"]
mod tests;
