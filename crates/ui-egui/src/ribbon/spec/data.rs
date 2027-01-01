//! The Data tab.

use diacraft_i18n::{n_, nc_};

use super::{Body, Ctl, PLUS, Slot, Tab, c, g, i};
use crate::window::icons::{Badge, Base};

/// The menu of Refresh All: Refresh All, Refresh Data... and the check item Autolink After Refresh (the caption the spec gives; its id is ours).
const REFRESH_ITEMS: &[Ctl] = &[
    c("DataRefreshAllDialog", i(Base::Refresh)).g(n_!("Refresh All")).cmd("window.refreshAll"),
    c("DataRefreshDialog", i(Base::Refresh)).k("D").l(n_!("Refresh Data...")).cmd("window.refreshData"),
    c("DataAutolinkAfterRefresh", i(Base::Refresh)).k("L").g(n_!("Autolink After Refresh")).check().cmd("window.autolinkAfterRefresh"),
];
/// Insert Legend (`data-graphics.md`): Horizontal lays the field containers of the legend side by side and Vertical one under the next (`data_graphic.legend`). The KeyTips are the spec's.
const LEGEND_ITEMS: &[Ctl] = &[
    c("LegendInsertHorizontal", i(Base::Table)).k("H").g(n_!("Horizontal")).cmd_with("data_graphic.legend", r#"{"direction":"horizontal"}"#),
    c("LegendInsertVertical", i(Base::Table)).k("V").g(n_!("Vertical")).cmd_with("data_graphic.legend", r#"{"direction":"vertical"}"#),
];
/// The rows of Advanced Data Graphics under the gallery's tiles: the two dialogs and the drawing's own Apply after Linking Data to Shapes (`data_graphic.after_link`).
/// The captions are the spec's.
const ADV_GRAPHICS: &[Ctl] = &[
    c("DataGraphicCreateNew", i(Base::Chart).with(PLUS)).k("C").l(n_!("Create New Data Graphic...")).cmd("window.newDataGraphic"),
    c("DataGraphicEdit", i(Base::Chart)).k("E").l(n_!("Edit Data Graphic...")).cmd("window.editDataGraphic"),
    c("DataGraphicApplyAfterLinkingData", i(Base::Chart)).k("A").l(n_!("Apply after Linking Data to Shapes")).check().cmd("data_graphic.after_link"),
];

/// The choices of Position (`data-graphics.md`): the six presets, then the submenus Horizontal and Vertical (`POSITION_HORIZONTAL`, `POSITION_VERTICAL`). Each choice
/// moves the items of the field highlighted in Data Graphic Fields (`window.dataGraphicPosition`, `panes/data_graphic_fields.rs`). The ids are ours. A preset gives both sides of
/// the item's own position at once.
const DATA_POSITION_ITEMS: &[Ctl] = &[
    c("DataGraphicPositionAboveLeft", i(Base::Move))
        .g(n_!("Above shape, left"))
        .cmd_with("window.dataGraphicPosition", r#"{"horizontal":"left","vertical":"above"}"#),
    c("DataGraphicPositionBelowLeft", i(Base::Move))
        .g(n_!("Below shape, left"))
        .cmd_with("window.dataGraphicPosition", r#"{"horizontal":"left","vertical":"below"}"#),
    c("DataGraphicPositionTopFarRight", i(Base::Move))
        .g(n_!("Top, far right"))
        .cmd_with("window.dataGraphicPosition", r#"{"horizontal":"far_right","vertical":"top"}"#),
    c("DataGraphicPositionBottomFarRight", i(Base::Move))
        .g(n_!("Bottom, far right"))
        .cmd_with("window.dataGraphicPosition", r#"{"horizontal":"far_right","vertical":"bottom"}"#),
    c("DataGraphicPositionTopLeft", i(Base::Move))
        .g(n_!("Top, left"))
        .cmd_with("window.dataGraphicPosition", r#"{"horizontal":"left","vertical":"top"}"#),
    c("DataGraphicPositionTopRight", i(Base::Move))
        .g(n_!("Top, right"))
        .cmd_with("window.dataGraphicPosition", r#"{"horizontal":"right","vertical":"top"}"#),
    c("DataGraphicPositionHorizontal", i(Base::Move)).g(n_!("Horizontal")).menu(POSITION_HORIZONTAL),
    c("DataGraphicPositionVertical", i(Base::Move)).g(n_!("Vertical")).menu(POSITION_VERTICAL),
];
/// The seven places of Horizontal, left to right (ours until the reference's order is read).
const POSITION_HORIZONTAL: &[Ctl] = &[
    c("DataGraphicPositionFarLeft", i(Base::Move)).g(n_!("Far Left")).cmd_with("window.dataGraphicPosition", r#"{"horizontal":"far_left"}"#),
    c("DataGraphicPositionLeftEdge", i(Base::Move)).g(n_!("Left Edge")).cmd_with("window.dataGraphicPosition", r#"{"horizontal":"left_edge"}"#),
    c("DataGraphicPositionLeft", i(Base::Move)).g(n_!("Left")).cmd_with("window.dataGraphicPosition", r#"{"horizontal":"left"}"#),
    c("DataGraphicPositionCenter", i(Base::Move))
        // i18n: A place in a list: the data graphic stands at the centre of its shape, between Left and Right.
        .g(nc_!("ribbon.data-graphic", "Center"))
        .of("ribbon.data-graphic")
        .cmd_with("window.dataGraphicPosition", r#"{"horizontal":"center"}"#),
    c("DataGraphicPositionRight", i(Base::Move)).g(n_!("Right")).cmd_with("window.dataGraphicPosition", r#"{"horizontal":"right"}"#),
    c("DataGraphicPositionRightEdge", i(Base::Move)).g(n_!("Right Edge")).cmd_with("window.dataGraphicPosition", r#"{"horizontal":"right_edge"}"#),
    c("DataGraphicPositionFarRight", i(Base::Move)).g(n_!("Far Right")).cmd_with("window.dataGraphicPosition", r#"{"horizontal":"far_right"}"#),
];
/// The seven places of Vertical, top to bottom (ours until the reference's order is read).
const POSITION_VERTICAL: &[Ctl] = &[
    c("DataGraphicPositionAbove", i(Base::Move)).g(n_!("Above Shape")).cmd_with("window.dataGraphicPosition", r#"{"vertical":"above"}"#),
    c("DataGraphicPositionTopEdge", i(Base::Move)).g(n_!("Top Edge")).cmd_with("window.dataGraphicPosition", r#"{"vertical":"top_edge"}"#),
    c("DataGraphicPositionTop", i(Base::Move)).g(n_!("Top")).cmd_with("window.dataGraphicPosition", r#"{"vertical":"top"}"#),
    c("DataGraphicPositionMiddle", i(Base::Move)).g(n_!("Middle")).cmd_with("window.dataGraphicPosition", r#"{"vertical":"middle"}"#),
    c("DataGraphicPositionBottom", i(Base::Move)).g(n_!("Bottom")).cmd_with("window.dataGraphicPosition", r#"{"vertical":"bottom"}"#),
    c("DataGraphicPositionBottomEdge", i(Base::Move)).g(n_!("Bottom Edge")).cmd_with("window.dataGraphicPosition", r#"{"vertical":"bottom_edge"}"#),
    c("DataGraphicPositionBelow", i(Base::Move)).g(n_!("Below Shape")).cmd_with("window.dataGraphicPosition", r#"{"vertical":"below"}"#),
];

pub(super) static DATA: Tab = Tab {
    id: "TabData",
    label: n_!("Data"),
    key: "A",
    groups: &[
        g(
            "GroupCreateFromData",
            n_!("Create from Data"),
            true,
            i(Base::Database),
            // i18n: A button that makes a diagram from data, and the name of the group whose buttons make shapes of what was drawn.
            &[Slot::Big(c("AttachDataSource", i(Base::Database).with(PLUS)).k("C3").l(n_!("Create")))],
        )
        .k("ZC"),
        g(
            "GroupExternalData",
            n_!("External Data"),
            true,
            i(Base::Database),
            &[
                Slot::Big(c("QuickDataLinkDataToShapes", i(Base::Table).with(Badge::Arrow)).k("Q").l(n_!("Quick Import")).cmd("window.quickImport")),
                Slot::Big(c("DataLinkDataToShapes", i(Base::Table).with(Badge::Arrow)).k("I1").l(n_!("Custom Import")).cmd("window.dataSelector")),
                Slot::Big(c("RefreshMenu", i(Base::Refresh)).k("R").l(n_!("Refresh All")).split(REFRESH_ITEMS).cmd("window.refreshAll")),
            ],
        )
        .k("ZE"),
        g(
            "GroupDataGraphics",
            n_!("Data Graphics"),
            true,
            i(Base::Chart),
            &[
                Slot::Big(
                    c("DataGraphicCalloutsGallery", i(Base::Chart))
                        .k("D1")
                        .l(n_!("Data Graphics"))
                        .cmd("data_graphic.apply")
                        .menu(&[c("MoreDataGraphics", i(Base::Chart)).g(n_!("More Data Graphics")).cmd("window.newDataGraphic")])
                        .body(Body::DataGraphics),
                ),
                Slot::Big(c("DataGraphicPosition", i(Base::Move)).k("Y").l(n_!("Position")).menu(DATA_POSITION_ITEMS)),
                Slot::Big(c("DataGraphicsConfigure", i(Base::Gear)).k("C1").l(n_!("Configure")).cmd("window.dataGraphicConfigure")),
                Slot::Big(c("SmartSpace", i(Base::Align)).k("S").l(n_!("Auto Space")).cmd("window.autoSpace")),
            ],
        )
        .k("ZG"),
        g(
            "GroupDisplayData",
            n_!("Display Data"),
            true,
            i(Base::Table),
            &[Slot::Big(c("LegendInsertGallery", i(Base::Table)).k("I2").l(n_!("Insert Legend")).menu(LEGEND_ITEMS))],
        )
        .k("ZD"),
        g(
            "GroupDataShowHide",
            n_!("Show/Hide"),
            true,
            i(Base::Eye),
            &[Slot::Stack(&[
                c("ShapeDataWindow", i(Base::Window)).k("H").l(n_!("Shape Data Window")).check().cmd_with("window.pane", r#"{"pane":"shape_data"}"#),
                c("ExternalDataWindow", i(Base::Window)).k("E").l(n_!("External Data Window")).check().cmd("window.externalData"),
                c("DataOptionsPane", i(Base::Window))
                    .k("F")
                    .l(n_!("Data Graphic Fields"))
                    .check()
                    .cmd_with("window.pane", r#"{"pane":"data_graphic_fields"}"#),
            ])],
        )
        .k("ZS"),
        g(
            "GroupAdvancedDataLinking",
            n_!("Advanced Data Linking"),
            true,
            i(Base::Link),
            &[
                Slot::Big(c("DataAutomaticallyLink", i(Base::Link)).k("C2").l(n_!("Link Data")).cmd("window.linkData")),
                Slot::Big(
                    c("DataGraphicsGallery", i(Base::Chart)).k("D2").l(n_!("Advanced Data Graphics")).menu(ADV_GRAPHICS).body(Body::DataGraphics),
                ),
            ],
        )
        .k("ZA"),
    ],
};
