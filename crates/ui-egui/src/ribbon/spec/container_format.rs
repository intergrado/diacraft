//! The Container Format tab, which a selected container brings.

use diacraft_i18n::n_;

use super::{Body, Ctl, Mark, NONE, Slot, Tab, c, g, i};
use crate::window::icons::{Badge, Base};

/// The nine lengths of the Container Format tab's Margins menu in a metric drawing: the rows the spec gives, each sending its
/// inches to `container.margin`. The window shows this list or [`CONTAINER_MARGIN_ITEMS_US`] by the page's units (`features/container.rs`).
pub(crate) const CONTAINER_MARGIN_ITEMS_METRIC: &[Ctl] = &[
    c("ContainerMargin1", i(Base::Resize))
        .g(n_!("0 mm"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0"}"#)
        .mark(Mark::ContainerMargin("0 mm")),
    c("ContainerMargin2", i(Base::Resize))
        .g(n_!("2.5 mm"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0.098425"}"#)
        .mark(Mark::ContainerMargin("2.5 mm")),
    c("ContainerMargin3", i(Base::Resize))
        .g(n_!("5 mm"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0.19685"}"#)
        .mark(Mark::ContainerMargin("5 mm")),
    c("ContainerMargin4", i(Base::Resize))
        .g(n_!("7.5 mm"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0.295276"}"#)
        .mark(Mark::ContainerMargin("7.5 mm")),
    c("ContainerMargin5", i(Base::Resize))
        .g(n_!("10 mm"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0.393701"}"#)
        .mark(Mark::ContainerMargin("10 mm")),
    c("ContainerMargin6", i(Base::Resize))
        .g(n_!("15 mm"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0.590551"}"#)
        .mark(Mark::ContainerMargin("15 mm")),
    c("ContainerMargin7", i(Base::Resize))
        .g(n_!("20 mm"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0.787402"}"#)
        .mark(Mark::ContainerMargin("20 mm")),
    c("ContainerMargin8", i(Base::Resize))
        .g(n_!("30 mm"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"1.181102"}"#)
        .mark(Mark::ContainerMargin("30 mm")),
    c("ContainerMargin9", i(Base::Resize))
        .g(n_!("40 mm"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"1.574803"}"#)
        .mark(Mark::ContainerMargin("40 mm")),
];

/// The same nine rows in a drawing of US units: the lengths the spec gives in inches.
pub(crate) const CONTAINER_MARGIN_ITEMS_US: &[Ctl] = &[
    c("ContainerMargin1", i(Base::Resize))
        .g(n_!("0 in"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0"}"#)
        .mark(Mark::ContainerMargin("0 in")),
    c("ContainerMargin2", i(Base::Resize))
        .g(n_!("0.0625 in"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0.0625"}"#)
        .mark(Mark::ContainerMargin("0.0625 in")),
    c("ContainerMargin3", i(Base::Resize))
        .g(n_!("0.125 in"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0.125"}"#)
        .mark(Mark::ContainerMargin("0.125 in")),
    c("ContainerMargin4", i(Base::Resize))
        .g(n_!("0.1875 in"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0.1875"}"#)
        .mark(Mark::ContainerMargin("0.1875 in")),
    c("ContainerMargin5", i(Base::Resize))
        .g(n_!("0.25 in"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0.25"}"#)
        .mark(Mark::ContainerMargin("0.25 in")),
    c("ContainerMargin6", i(Base::Resize))
        .g(n_!("0.375 in"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0.375"}"#)
        .mark(Mark::ContainerMargin("0.375 in")),
    c("ContainerMargin7", i(Base::Resize))
        .g(n_!("0.5 in"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0.5"}"#)
        .mark(Mark::ContainerMargin("0.5 in")),
    c("ContainerMargin8", i(Base::Resize))
        .g(n_!("0.75 in"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"0.75"}"#)
        .mark(Mark::ContainerMargin("0.75 in")),
    c("ContainerMargin9", i(Base::Resize))
        .g(n_!("1 in"))
        .cmd_with("window.containerDo", r#"{"op":"margin","value":"1"}"#)
        .mark(Mark::ContainerMargin("1 in")),
];
const CONTAINER_RESIZE_ITEMS: &[Ctl] = &[
    c("AutomaticResizeNone", i(Base::Resize))
        .k("N")
        .l(n_!("No Automatic Resize"))
        .cmd_with("window.containerDo", r#"{"op":"auto_resize","value":"none"}"#)
        .mark(Mark::ContainerResize("none")),
    c("AutomaticResizeExpandAsNeeded", i(Base::Resize))
        .k("E")
        .l(n_!("Expand as Needed"))
        .cmd_with("window.containerDo", r#"{"op":"auto_resize","value":"expand"}"#)
        .mark(Mark::ContainerResize("expand")),
    c("AutomaticResizeAlwaysFitToContents", i(Base::Fit))
        .k("A")
        .l(n_!("Always Fit to Contents"))
        .cmd_with("window.containerDo", r#"{"op":"auto_resize","value":"fit"}"#)
        .mark(Mark::ContainerResize("fit")),
];
const CONTAINER_HEADING_ITEMS: &[Ctl] = &[
    c("ContainerHeadingTop", i(Base::TextTop))
        .k("T")
        .g(n_!("Top"))
        .cmd_with("window.containerDo", r#"{"op":"heading","value":"top"}"#)
        .mark(Mark::ContainerHeading("top")),
    c("ContainerHeadingRight", i(Base::TextRight))
        .k("R")
        .g(n_!("Right"))
        .cmd_with("window.containerDo", r#"{"op":"heading","value":"right"}"#)
        .mark(Mark::ContainerHeading("right")),
    c("ContainerHeadingBottom", i(Base::TextBottom))
        .k("B")
        .g(n_!("Bottom"))
        .cmd_with("window.containerDo", r#"{"op":"heading","value":"bottom"}"#)
        .mark(Mark::ContainerHeading("bottom")),
    c("ContainerHeadingLeft", i(Base::TextLeft))
        .k("L")
        .g(n_!("Left"))
        .cmd_with("window.containerDo", r#"{"op":"heading","value":"left"}"#)
        .mark(Mark::ContainerHeading("left")),
    c("ContainerRotateHeading", i(Base::TurnRight))
        .k("H")
        .g(n_!("Rotate Heading"))
        .cmd_with("window.containerDo", r#"{"op":"heading","value":"rotate"}"#),
];

/// The contextual tab of a selected container: Size, Container Styles and Membership. The ids are the map's.
pub(super) static CONTAINER_FORMAT: Tab = Tab {
    id: "TabFormat",
    label: n_!("Container Format"),
    key: "JC",
    groups: &[
        g(
            "GroupContainerSize",
            n_!("Size"),
            true,
            i(Base::Resize),
            &[
                Slot::Big(
                    c("ContainerMargins", i(Base::Resize)).k("M").l(n_!("Margins")).cmd("window.containerDo").menu(&[]).body(Body::ContainerMargins),
                ),
                Slot::Big(c("FitToContents", i(Base::Fit)).k("F").l(n_!("Fit to Contents")).cmd_with("window.containerDo", r#"{"op":"fit"}"#)),
                Slot::Big(
                    c("AutomaticResize", i(Base::Resize)).k("A").l(n_!("Automatic Resize")).cmd("window.containerDo").menu(CONTAINER_RESIZE_ITEMS),
                ),
            ],
        )
        .k("ZS"),
        g(
            "GroupContainerStyles",
            n_!("Container Styles"),
            true,
            i(Base::Container),
            &[
                Slot::Big(
                    c("ContainerStyles", i(Base::Container))
                        .k("S")
                        .l(n_!("Container Styles"))
                        .cmd_with("window.containerDo", r#"{"op":"style"}"#)
                        .menu(NONE)
                        .body(Body::ContainerStyles),
                ),
                Slot::Big(
                    c("ContainerHeadingStyles", i(Base::TextTop))
                        .k("H")
                        .l(n_!("Heading Style"))
                        .cmd("window.containerDo")
                        .menu(CONTAINER_HEADING_ITEMS),
                ),
            ],
        )
        .k("ZC"),
        g(
            "GroupMembership",
            n_!("Membership"),
            true,
            i(Base::Group),
            &[
                Slot::Big(
                    c("ContainerLock", i(Base::Magnet)).k("L").l(n_!("Lock Container")).cmd_with("window.containerDo", r#"{"op":"lock"}"#).check(),
                ),
                Slot::Big(
                    c("SelectContents", i(Base::Select))
                        .k("C")
                        .l(n_!("Select Contents"))
                        .cmd_with("window.containerDo", r#"{"op":"select_contents"}"#),
                ),
                Slot::Big(
                    c("ContainerDisband", i(Base::Group).with(Badge::Cross))
                        .k("D")
                        .l(n_!("Disband Container"))
                        .cmd_with("window.containerDo", r#"{"op":"disband"}"#),
                ),
            ],
        )
        .k("ZM"),
    ],
};
