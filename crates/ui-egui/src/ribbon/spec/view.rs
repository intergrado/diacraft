//! The View tab.

use diacraft_i18n::n_;

use super::home::ADD_ONS_ITEMS;
use super::{Body, Ctl, PLUS, Slot, Tab, c, g, i};
use crate::window::icons::{Badge, Base};

const TASK_PANES: &[Ctl] = &[
    c("ShapesWindow", i(Base::Window)).k("S").l(n_!("Shapes")).check().cmd("window.shapes"),
    c("ShapeDataWindowShowHide", i(Base::Window)).k("H").l(n_!("Shape Data")).check().cmd_with("window.pane", r#"{"pane":"shape_data"}"#),
    c("PanAndZoomWindow", i(Base::Window)).k("P").l(n_!("Pan & Zoom")).check().cmd_with("window.pane", r#"{"pane":"pan_zoom"}"#),
    c("SizeAndPositionWindow", i(Base::Window)).k("O").l(n_!("Size & Position")).check().cmd_with("window.pane", r#"{"pane":"size_position"}"#),
    c("DiagramNavigationPane", i(Base::Window)).k("N").l(n_!("Navigation")).check(),
];
/// The rows under the list of windows in Switch Windows: Close Window is DiaCraft's, for closing the window in front without a pointer.
const SWITCH_WINDOWS: &[Ctl] =
    &[c("WindowsMenuLine", i(Base::Line)).separator(), c("WindowCloseWindow", i(Base::Window)).g(n_!("Close Window")).cmd("window.closeView")];

pub(super) static VIEW: Tab = Tab {
    id: "TabView",
    label: n_!("View"),
    key: "W",
    groups: &[
        // The map gives this group the one control, PowerPoint. Picture is ours (no id of the map, a caption of ours): it opens the same
        // dialog as Export in the File view and writes the page on view as a PNG, an SVG or a PDF.
        g(
            "GroupViewExport",
            n_!("Export"),
            true,
            i(Base::Save),
            &[
                Slot::Big(c("ExportPicture", i(Base::Picture).with(Badge::Arrow)).k("PI").g(n_!("Picture")).cmd("file.export")),
                // i18n: PowerPoint is the name of another program and stays as it is.
                Slot::Big(c("ExportToPowerPoint", i(Base::Page).with(Badge::Arrow)).k("PP").g(n_!("PowerPoint"))),
            ],
        )
        .k("ZE"),
        // Presentation Mode (`presentation.rs`): the drawing's pages one at a time, full screen, F5. Full Screen is ours: the browser
        // version's own full screen, which asks the browser for the keys it keeps (`page_host.rs`); the map has no such control, and it is another thing than Presentation Mode:
        // neither starts the other. On the desktop the Full Screen control cannot run, and says why.
        g(
            "GroupDocumentViews",
            n_!("Views"),
            true,
            i(Base::Play),
            &[
                Slot::Big(c("ViewFullScreenView", i(Base::Play)).k("S").l(n_!("Presentation Mode")).cmd("window.presentation")),
                Slot::Stack(&[c("BrowserFullScreen", i(Base::Resize)).k("U").g(n_!("Full Screen")).check().cmd("window.fullScreen")]),
            ],
        )
        .k("ZV"),
        g(
            "GroupViewShowHide",
            // i18n: The name of the group of check boxes that show the ruler, the grid, the guides and the like.
            n_!("Show"),
            true,
            i(Base::Eye),
            &[
                Slot::Stack(&[
                    c("ShowRuler", i(Base::Ruler)).k("R").l(n_!("Ruler")).check().cmd("view.rulers"),
                    // i18n: The grid of the page: a check box shows it, and a menu of the page sets it.
                    c("ShowGrid", i(Base::Grid)).k("G").l(n_!("Grid")).check().cmd("view.grid"),
                    c("ShowPageBreaks", i(Base::Page)).k("B").l(n_!("Page Breaks")).check().cmd("view.pageBreaks"),
                ]),
                Slot::Stack(&[
                    c("ShowGuides", i(Base::Line)).k("H").l(n_!("Guides")).check().cmd("view.guides"),
                    c("TaskPanesMenu", i(Base::Window)).k("V").l(n_!("Task Panes")).menu(TASK_PANES),
                ]),
            ],
        )
        .k("ZS")
        // The launcher opens the Ruler & Grid dialog (`dialogs/ruler_grid.rs`).
        .launch(c("RulerAndGridDialog", i(Base::Ruler)).k("L").l(n_!("Ruler & Grid")).cmd("window.rulerGrid")),
        g(
            "GroupZoom",
            n_!("Zoom"),
            true,
            i(Base::Magnifier),
            &[
                // Opens the Zoom dialog (`dialogs/zoom.rs`).
                Slot::Big(c("ZoomDialog", i(Base::Magnifier)).k("Q").l(n_!("Zoom")).cmd("window.zoomDialog")),
                Slot::Big(c("ZoomFitToWindow", i(Base::Fit)).k("F").g(n_!("Fit to Window")).cmd("view.fitPage")),
                Slot::Big(c("ZoomPageWidth", i(Base::Resize)).k("I").g(n_!("Page Width")).cmd("view.fitWidth")),
            ],
        )
        .k("ZZ"),
        // Dynamic Grid is the document's `dynamic_grid` (`snap.set`; a press sends the option the other way from how the document has it, so
        // the `true` here only names the option); AutoConnect is the drawing's box (`autoconnect.set`: the arrows on a shape the pointer rests on); Connection Points is
        // the window's own (`view.connectionPoints`, read from the file's drawing window); the launcher opens the Snap & Glue dialog.
        // The second column is **DiaCraft's own addition, beside the dialog** (the desktop reference application has no Snap box on its View tab, only its
        // web application does): Snap is the dialog's Snap switch and Snap to Grid its Snap to > Grid box, each the document's own option
        // (`snap`, `grid`) read and sent the same way Dynamic Grid is. The ids are the map's names of the commands that are off its ribbon (`SnapToggle`,
        // `SnapToGrid`); the captions are ours.
        g(
            "GroupVisualAids",
            n_!("Visual Aids"),
            true,
            i(Base::Magnet),
            &[
                Slot::Stack(&[
                    c("DynamicGrid", i(Base::Grid)).k("D").l(n_!("Dynamic Grid")).check().cmd_with("snap.set", r#"{"dynamic_grid":true}"#),
                    c("AutoConnect", i(Base::Connector)).k("C").l(n_!("AutoConnect")).check().cmd("view.autoConnect"),
                    c("ConnectionPoints", i(Base::Dot)).k("T").l(n_!("Connection Points")).check().cmd("view.connectionPoints"),
                ]),
                Slot::Stack(&[
                    // i18n: A check box: a shape that is moved is pulled to the grid, the guides and other shapes.
                    c("SnapToggle", i(Base::Magnet)).k("M").g(n_!("Snap")).check().cmd_with("snap.set", r#"{"snap":true}"#),
                    c("SnapToGrid", i(Base::Grid)).k("X").g(n_!("Snap to Grid")).check().cmd_with("snap.set", r#"{"grid":true}"#),
                ]),
            ],
        )
        .k("ZA")
        .launch(c("SnapAndGlueDialog", i(Base::Magnet)).k("K").l(n_!("Snap & Glue")).cmd_with("window.snapGlue", r#"{"tab":"General"}"#)),
        g(
            "GroupWindow",
            n_!("Window"),
            true,
            i(Base::Window),
            &[
                Slot::Big(c("WindowNew", i(Base::Window).with(PLUS)).k("N").l(n_!("New Window")).cmd("window.newView")),
                Slot::Big(c("WindowsArrangeAll", i(Base::Window)).k("A").l(n_!("Arrange All")).cmd("window.arrangeAll")),
                Slot::Big(c("WindowsCascade", i(Base::Pages)).k("E").l(n_!("Cascade")).cmd("window.cascade")),
                Slot::Big(
                    c("WindowSwitchWindowsMenuWord", i(Base::Window))
                        .k("W")
                        .l(n_!("Switch Windows"))
                        .cmd("window.showView")
                        .menu(SWITCH_WINDOWS)
                        .body(Body::Windows),
                ),
            ],
        )
        .k("ZW"),
        g(
            "GroupMacros",
            n_!("Macros"),
            true,
            i(Base::Play),
            &[
                Slot::Big(c("MacroPlay", i(Base::Play)).k("PM").g(n_!("Macros"))),
                Slot::Big(c("AddOnsMenu", i(Base::Gear)).k("O").l(n_!("Add-Ons")).menu(ADD_ONS_ITEMS)),
            ],
        )
        .k("ZM"),
    ],
};
