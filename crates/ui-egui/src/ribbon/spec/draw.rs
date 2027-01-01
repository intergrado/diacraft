//! The Draw tab.

use diacraft_i18n::n_;

use super::developer::DRAW_OPERATIONS;
use super::{NONE, Slot, Tab, c, g, i};
use crate::window::icons::{Badge, Base};

pub(super) static DRAW: Tab = Tab {
    id: "TabDrawInk",
    // i18n: The name of the tab for drawing by hand with a pen.
    label: n_!("Draw"),
    key: "JI",
    groups: &[
        g(
            "GroupWrite",
            n_!("Tools"),
            true,
            i(Base::Pencil),
            &[
                Slot::Big(c("DrawSelectTool", i(Base::Select)).k("P").l(n_!("Select"))),
                Slot::Stack(&[
                    c("FingerPaintingMode", i(Base::Pointer)).k("W").l(n_!("Draw with Touch")),
                    c("InkEraser", i(Base::Pencil).with(Badge::Cross)).k("E").l(n_!("Stroke Eraser")),
                    c("LassoSelect", i(Base::Select)).k("L").l(n_!("Lasso Select")).cmd("tool.lasso_select"),
                ]),
            ],
        )
        .k("ZT"),
        g(
            "GroupPens",
            n_!("Pens"),
            true,
            i(Base::PenLine),
            &[
                Slot::Big(
                    c("PensGallery", i(Base::Pencil))
                        .k("G")
                        .l(n_!("Pens"))
                        .menu(&[c("PenAddFavorite", i(Base::Star)).k("A").l(n_!("Add Current Pen to Favorite Pens"))]),
                ),
                Slot::Stack(&[
                    c("InkColorPicker", i(Base::Palette)).k("C").l(n_!("Color")).menu(NONE),
                    c("LineThickness", i(Base::PenLine))
                        .k("T1")
                        .l(n_!("Thickness"))
                        .menu(&[c("PenPressure", i(Base::PenLine)).k("P").l(n_!("Pen Pressure"))]),
                ]),
            ],
        )
        .k("ZP"),
        g(
            "GroupDrawCreate",
            n_!("Create"),
            false,
            i(Base::Rect),
            &[Slot::Stack(&[
                c("InkShapeClose", i(Base::Freeform)).k("S").g(n_!("Close Shape")).cmd("draw.closeShape"),
                c("InkAutoCreateShapes", i(Base::Rect)).k("A").g(n_!("Auto-Create Shapes")),
                c("DrawConvertInkToGeometry", i(Base::Freeform).with(Badge::Arrow)).k("I").g(n_!("Ink to Shape")),
            ])],
        )
        .k("ZC"),
        g(
            "GroupDrawConvert",
            n_!("Convert"),
            true,
            i(Base::TextA),
            &[Slot::Big(c("DrawConvertInkToText", i(Base::TextA).with(Badge::Arrow)).k("T2").l(n_!("Ink to Text")))],
        )
        .k("ZO"),
        // **A DiaCraft extra beyond the map**: the shape operations are hard to find under Developer, Shape Design, so the Draw tab has a
        // menu of the same items ([`DRAW_OPERATIONS`]: the Developer menu's and Fit Curve), in a group of its own after Convert: it is the last group, so the row gives it up first when the
        // window is narrow. The control has an id of its own (`DrawShapeOperations`); Developer keeps `OperationsMenu`, as the map has it.
        g(
            "GroupDrawShapeOperations",
            n_!("Shape Operations"),
            false,
            i(Base::Rect),
            &[Slot::Big(c("DrawShapeOperations", i(Base::Rect)).k("O").g(n_!("Operations")).menu(DRAW_OPERATIONS))],
        )
        .k("ZS"),
    ],
};
