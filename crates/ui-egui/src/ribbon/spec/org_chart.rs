//! The Org Chart tab, which a drawing with an org chart brings.

use diacraft_i18n::n_;

use super::design::ORG_FAMILY_ITEMS;
use super::{Body, Ctl, Mark, NONE, PLUS, Slot, Tab, c, g, i};
use crate::window::icons::{Badge, Base};

/// The Layout gallery of the Org Chart tab: the six layouts of a whole chart (`orgchart.layout`, `draw/relayout/org.rs`), a menu of rows.
const ORG_LAYOUT_ITEMS: &[Ctl] = &[
    c("OrgChartLayoutTopToBottom", i(Base::TextBottom))
        .g(n_!("Top to Bottom"))
        .cmd_with("window.orgChartDo", r#"{"op":"layout","value":"top_to_bottom"}"#)
        .mark(Mark::OrgLayout("top_to_bottom")),
    c("OrgChartLayoutBottomToTop", i(Base::TextTop))
        .g(n_!("Bottom to Top"))
        .cmd_with("window.orgChartDo", r#"{"op":"layout","value":"bottom_to_top"}"#)
        .mark(Mark::OrgLayout("bottom_to_top")),
    c("OrgChartLayoutLeftToRight", i(Base::ArrowRight))
        .g(n_!("Left to Right"))
        .cmd_with("window.orgChartDo", r#"{"op":"layout","value":"left_to_right"}"#)
        .mark(Mark::OrgLayout("left_to_right")),
    c("OrgChartLayoutRightToLeft", i(Base::ArrowLeft))
        .g(n_!("Right to Left"))
        .cmd_with("window.orgChartDo", r#"{"op":"layout","value":"right_to_left"}"#)
        .mark(Mark::OrgLayout("right_to_left")),
    c("OrgChartLayoutHangingRight", i(Base::Align))
        .g(n_!("Hanging, to the Right"))
        .cmd_with("window.orgChartDo", r#"{"op":"layout","value":"hanging_right"}"#)
        .mark(Mark::OrgLayout("hanging_right")),
    c("OrgChartLayoutHangingLeft", i(Base::Align))
        .g(n_!("Hanging, to the Left"))
        .cmd_with("window.orgChartDo", r#"{"op":"layout","value":"hanging_left"}"#)
        .mark(Mark::OrgLayout("hanging_left")),
];

/// The menu of Arrange Subordinates: how the reports of the position selected sit (`orgchart.arrange`).
const ORG_ARRANGE_ITEMS: &[Ctl] = &[
    c("OrgChartArrangeHorizontal", i(Base::TextBottom))
        .g(n_!("Horizontal"))
        .cmd_with("window.orgChartDo", r#"{"op":"arrange","value":"horizontal"}"#)
        .mark(Mark::OrgArrangement("horizontal")),
    c("OrgChartArrangeVerticalRight", i(Base::Align))
        .g(n_!("Vertical, to the Right"))
        .cmd_with("window.orgChartDo", r#"{"op":"arrange","value":"vertical_right"}"#)
        .mark(Mark::OrgArrangement("vertical_right")),
    c("OrgChartArrangeVerticalLeft", i(Base::Align))
        .g(n_!("Vertical, to the Left"))
        .cmd_with("window.orgChartDo", r#"{"op":"arrange","value":"vertical_left"}"#)
        .mark(Mark::OrgArrangement("vertical_left")),
    c("OrgChartArrangeInherit", i(Base::Swap))
        .g(n_!("Same as the Chart"))
        .cmd_with("window.orgChartDo", r#"{"op":"arrange","value":"inherit"}"#)
        .mark(Mark::OrgArrangement("inherit")),
];

/// Insert Picture's menu: one picture for the position selected, or the pictures of a folder for the people of the page.
const ORG_PICTURE_ITEMS: &[Ctl] = &[
    c("OrgChartPictureInsertOne", i(Base::Picture)).g(n_!("Picture...")).cmd_with("window.orgChartDo", r#"{"op":"picture"}"#),
    c("OrgChartPictureInsertMultiple", i(Base::Picture)).k("M").g(n_!("Multiple Pictures...")).cmd_with("window.orgChartDo", r#"{"op":"pictures"}"#),
];

pub(super) static ORG_CHART: Tab = Tab {
    id: "TabOrgChart",
    label: n_!("Org Chart"),
    key: "O",
    groups: &[
        g(
            "GroupOrgChartLayout",
            n_!("Layout"),
            true,
            i(Base::Connector),
            &[
                Slot::Big(c("OrgChartLayoutGallery", i(Base::Connector)).k("V").g(n_!("Layout")).menu(ORG_LAYOUT_ITEMS)),
                Slot::Stack(&[
                    c("OrgChartRelayout", i(Base::Swap)).k("R").g(n_!("Re-Layout")).cmd_with("window.orgChartDo", r#"{"op":"relayout"}"#),
                    c("OrgChartFitToPage", i(Base::Fit)).k("B").g(n_!("Fit to Page")),
                    c("OrgChartSynchronize", i(Base::Refresh)).k("Y").g(n_!("Synchronize")).menu(NONE),
                ]),
                Slot::Big(c("OrgChartArrangeSubordinates", i(Base::Align)).k("LA").g(n_!("Arrange Subordinates")).menu(ORG_ARRANGE_ITEMS)),
            ],
        )
        .k("Z1"),
        g(
            "GroupOrgChartArrange",
            n_!("Arrange"),
            true,
            i(Base::Move),
            &[
                Slot::Stack(&[
                    c("OrgChartReportMoveFurther", i(Base::Move)).k("P").g(n_!("Move Further")),
                    c("OrgChartReportMoveCloser", i(Base::Move)).k("O").g(n_!("Move Closer")),
                    c("Move", i(Base::Move)).g(n_!("Move")),
                ]),
                Slot::Stack(&[
                    c("OrgChartReportMoveLeft", i(Base::ArrowLeft)).k("Q").g(n_!("Move Left")),
                    c("OrgChartReportMoveRight", i(Base::ArrowRight)).k("W").g(n_!("Move Right")),
                    c("OrgChartSubordinatesShowHide", i(Base::Eye)).k("U").g(n_!("Show/Hide Subordinates")),
                ]),
            ],
        )
        .k("Z2"),
        g(
            "GroupOrgChartShapes",
            n_!("Shapes"),
            true,
            i(Base::Rect),
            &[
                // Change Style is the gallery of the families, as the reference's; the twelve styles are Card Styles, a label and an id of
                // DiaCraft's own (no specification names them).
                Slot::Big(
                    c("OrgChartChangeStyle", i(Base::Rect))
                        .k("T")
                        .g(n_!("Change Style"))
                        .cmd("orgchart.change_family")
                        .menu(ORG_FAMILY_ITEMS)
                        .body(Body::OrgFamilies),
                ),
                Slot::Big(
                    c("OrgChartCardStyles", i(Base::Rect)).k("C").g(n_!("Card Styles")).cmd("orgchart.change_style").menu(NONE).body(Body::OrgStyles),
                ),
                Slot::Stack(&[
                    c("OrgChartShapeHeight", i(Base::Resize)).g(n_!("Height")),
                    c("OrgChartShapeWidth", i(Base::Resize)).g(n_!("Width")),
                    c("OrgChartPositionTypeChange", i(Base::Move)).k("N").g(n_!("Position Type")),
                ]),
            ],
        )
        .k("Z3"),
        g(
            "GroupOrgChartPicture",
            n_!("Picture"),
            true,
            i(Base::Picture),
            &[
                Slot::Big(c("OrgChartPictureInsert", i(Base::Picture).with(PLUS)).k("I").g(n_!("Insert Picture")).menu(ORG_PICTURE_ITEMS)),
                Slot::Stack(&[
                    c("OrgChartPictureChange", i(Base::Picture)).k("A").g(n_!("Change Picture")).cmd_with("window.orgChartDo", r#"{"op":"picture"}"#),
                    c("OrgChartPictureDelete", i(Base::Picture).with(Badge::Cross))
                        .k("D")
                        .g(n_!("Delete Picture"))
                        .cmd_with("window.orgChartDo", r#"{"op":"picture_delete"}"#),
                    c("OrgChartPictureHide", i(Base::Eye))
                        .k("SX")
                        .g(n_!("Hide Picture"))
                        .cmd_with("window.orgChartDo", r#"{"op":"picture_hide"}"#)
                        .check(),
                ]),
            ],
        )
        .k("Z4"),
        g(
            "GroupOrgChartOrganizationData",
            n_!("Organization Data"),
            true,
            i(Base::Database),
            &[Slot::Stack(&[
                c("OrgChartDataImport", i(Base::FolderOpen)).k("M").g(n_!("Import")).cmd("orgchart.import"),
                c("OrgChartDataExport", i(Base::Save)).k("X").g(n_!("Export")).cmd_with("window.orgChartDo", r#"{"op":"export"}"#),
                // i18n: A button that compares the organization data of two drawings, and the name of the group that compares two drawings.
                c("OrgChartDataCompare", i(Base::Swap)).k("E").g(n_!("Compare")).cmd_with("window.compareDrawings", r#"{"scope":"org"}"#),
            ])],
        )
        .k("Z5"),
    ],
};
