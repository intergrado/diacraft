//! The Cross-Functional Flowchart tab, which a page with swimlanes brings.

use diacraft_i18n::{n_, nc_};

use super::canvas_menus::{SWIMLANE_DIRECTION_ITEMS, SWIMLANE_INSERT_ITEMS, SWIMLANE_ORIENTATION_ITEMS};
use super::{Body, NONE, PLUS, Slot, Tab, c, g, i};
use crate::window::icons::Base;

/// The label of the Cross-Functional Flowchart tab.
pub(crate) const CROSS_FUNCTIONAL_TAB: &str = n_!("Cross-Functional Flowchart");

/// The contextual tab of a page that has swimlanes ("Cross-functional Flowchart" tab, groups Insert ("Swimlane") and Design ("Rotate Lane Label"); lists
/// a third group between them, Anordnen in the German screenshot it was read from, whose English name and controls no source gives: ours is Arrange, holding the orientation, which
/// puts on the template's tab, and the two steps that move a lane along its list). The ids are ours.
pub(super) static CROSS_FUNCTIONAL_FLOWCHART: Tab = Tab {
    id: "TabCrossFunctionalFlowchart",
    label: CROSS_FUNCTIONAL_TAB,
    key: "S",
    groups: &[
        g(
            "GroupSwimlaneInsert",
            n_!("Insert"),
            true,
            i(Base::Table),
            &[
                Slot::Big(
                    c("InsertSwimlane", i(Base::Table).with(PLUS))
                        .k("Y1")
                        .l(n_!("Swimlane"))
                        .cmd_with("window.swimlaneDo", r#"{"op":"insert"}"#)
                        .split(SWIMLANE_INSERT_ITEMS),
                ),
                Slot::Big(
                    // i18n: A line across the swimlanes that parts two phases of a cross-functional flowchart.
                    c("InsertSeparator", i(Base::Line).with(PLUS)).k("H").g(n_!("Separator")).cmd_with("window.swimlaneDo", r#"{"op":"separator"}"#),
                ),
                Slot::Big(c("InsertPage", i(Base::Page)).k("P").l(n_!("Page")).cmd("page.add")),
            ],
        )
        .k("ZI"),
        g(
            "GroupSwimlaneArrange",
            n_!("Arrange"),
            false,
            i(Base::Swap),
            &[
                Slot::Big(
                    c("SwimlaneOrientation", i(Base::Swap)).k("O").g(n_!("Orientation")).cmd("window.swimlaneDo").menu(SWIMLANE_ORIENTATION_ITEMS),
                ),
                // After Orientation, as the reference's Arrange group has it.
                Slot::Big(
                    c("SwimlaneDirection", i(Base::ArrowRight)).k("D").l(n_!("Direction")).cmd("window.swimlaneDo").menu(SWIMLANE_DIRECTION_ITEMS),
                ),
                Slot::Big(
                    c("ContainerMargins", i(Base::Resize)).k("M").l(n_!("Margins")).cmd("window.containerDo").menu(&[]).body(Body::ContainerMargins),
                ),
                Slot::Stack(&[
                    c("SwimlaneEarlier", i(Base::ArrowLeft)).k("E").g(n_!("Move Earlier")).cmd_with("window.swimlaneDo", r#"{"op":"earlier"}"#),
                    c("SwimlaneLater", i(Base::ArrowRight)).k("L").g(n_!("Move Later")).cmd_with("window.swimlaneDo", r#"{"op":"later"}"#),
                ]),
            ],
        )
        .k("ZA"),
        g(
            "GroupSwimlaneDesign",
            // i18n: The name of a group: its controls set the look of the swimlanes of a cross-functional flowchart.
            nc_!("ribbon.group", "Design"),
            true,
            i(Base::TextTurn),
            &[
                Slot::Big(
                    c("RotateLaneLabel", i(Base::TextTurn))
                        .k("R")
                        .l(n_!("Rotate Lane Label"))
                        .cmd_with("window.swimlaneDo", r#"{"op":"rotate_label"}"#),
                ),
                // The twelve styles of R260 as amended (four rows of three), the one the structure has marked.
                Slot::Big(
                    c("SwimlaneStyles", i(Base::Container)).k("T").l(n_!("Style")).cmd("window.swimlaneDo").menu(NONE).body(Body::SwimlaneStyles),
                ),
            ],
        )
        .k("ZD"),
    ],
};
