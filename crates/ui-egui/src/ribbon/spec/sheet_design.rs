//! The ShapeSheet Design tab, which a focused ShapeSheet window brings.

use diacraft_i18n::n_;

use super::{Body, NONE, PLUS, Slot, Tab, c, g, i};
use crate::window::icons::{Badge, Base};

/// The label of the ShapeSheet Design tab.
pub(crate) const SHEET_DESIGN_TAB: &str = n_!("ShapeSheet Design");

/// The contextual tab of the ShapeSheet window: View, Sections, Rows, Editing and
/// Formula Tracing. It shows while the sheet has the focus. **The ids and the labels are the map's and the spec's** (the April 2025 image names Link and Style Explorer). In this
/// feature View's Formulas, Values and Sections work, and so do the Sections, Rows and Editing groups (Insert and Delete Section and Row, Edit Formula, and Shape
/// Data, Link and Shape Action, which add a row to the sheet); Style Explorer and Formula Tracing are later work: they are drawn quiet, with the tooltip "(not available yet)".
pub(super) static SHEET_DESIGN: Tab = Tab {
    id: "TabShapeSheetDesign",
    label: SHEET_DESIGN_TAB,
    key: "JS",
    groups: &[
        g(
            "GroupShapeSheetView",
            n_!("View"),
            true,
            i(Base::Table),
            &[
                Slot::Stack(&[
                    c("ShapeSheetShowFormulas", i(Base::TextA))
                        .k("F")
                        // i18n: ShapeSheet: each cell shows its formula.
                        .l(n_!("Formulas"))
                        .check()
                        .cmd_with("window.sheetView", r#"{"formulas":true}"#),
                    // i18n: ShapeSheet: each cell shows its value.
                    c("ShapeSheetShowValues", i(Base::Table)).k("V").l(n_!("Values")).check().cmd_with("window.sheetView", r#"{"values":true}"#),
                    c("ShapeSheetShowSections", i(Base::Layers))
                        .k("S")
                        .l(n_!("Sections"))
                        .cmd("window.sheetSections")
                        .menu(NONE)
                        .body(Body::SheetSections),
                ]),
                Slot::Big(c("StyleExplorer", i(Base::Palette)).k("L").l(n_!("Style Explorer")).check()),
            ],
        )
        .k("ZV"),
        g(
            "GroupShapeSheetSections",
            n_!("Sections"),
            true,
            i(Base::Layers),
            &[Slot::Stack(&[
                // i18n: A button that puts a thing in (a section or a row of the ShapeSheet, a control), and the name of a group of such buttons.
                c("ShapeSheetInsertSection", i(Base::Layers).with(PLUS)).k("I").l(n_!("Insert")).cmd("window.sheetInsertSection"),
                c("ShapeSheetDeleteSection", i(Base::Layers).with(Badge::Cross)).k("X").l(n_!("Delete")).cmd("window.sheetDeleteSection"),
            ])],
        )
        .k("ZS"),
        g(
            "GroupShapeSheetRows",
            n_!("Rows"),
            true,
            i(Base::Table),
            &[Slot::Stack(&[
                c("ShapeSheetInsertRow", i(Base::Table).with(PLUS)).k("N").l(n_!("Insert")).cmd_with("window.sheetInsertRow", r#"{"at":"after"}"#),
                c("ShapeSheetDeleteRow", i(Base::Table).with(Badge::Cross)).k("C").l(n_!("Delete")).cmd("window.sheetDeleteRow"),
            ])],
        )
        .k("ZR"),
        g(
            "GroupShapeSheetEditing",
            n_!("Editing"),
            true,
            i(Base::TextA),
            &[
                Slot::Big(c("ShapeSheetEditFormula", i(Base::TextA)).k("E").l(n_!("Edit Formula")).cmd("window.sheetEditFormula")),
                Slot::Stack(&[
                    c("ShapeData", i(Base::Database)).k("D").l(n_!("Shape Data")).cmd_with("window.sheetAddRow", r#"{"section":"Prop"}"#),
                    c("SheetHyperlinkAdd", i(Base::Link)).k("H").l(n_!("Link")).cmd_with("window.sheetAddRow", r#"{"section":"Hyperlink"}"#),
                    c("ShapeSheetShapeAction", i(Base::Gear))
                        .k("A")
                        .l(n_!("Shape Action"))
                        .cmd_with("window.sheetAddRow", r#"{"section":"Actions"}"#),
                ]),
            ],
        )
        .k("ZC"),
        g(
            "GroupShapeSheetFormulaTracing",
            n_!("Formula Tracing"),
            true,
            i(Base::Window),
            &[
                Slot::Big(c("ShowFormulaTracingWindow", i(Base::Window)).k("W").l(n_!("Show Window"))),
                Slot::Stack(&[
                    c("TracePrecedentCells", i(Base::TurnLeft)).k("P").l(n_!("Trace Precedents")),
                    c("TraceDependentCells", i(Base::TurnRight)).k("T").l(n_!("Trace Dependents")),
                ]),
                // i18n: Formula tracing in the ShapeSheet: go back to the cell looked at before.
                Slot::Big(c("TraceBack", i(Base::Undo)).k("B").l(n_!("Back"))),
                // i18n: Formula tracing in the ShapeSheet: go forward again to the cell that Back left.
                Slot::Big(c("TraceForward", i(Base::Redo)).k("O").l(n_!("Forward"))),
            ],
        )
        .k("ZF"),
    ],
};
