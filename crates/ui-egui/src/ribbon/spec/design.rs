//! The Design tab.

use diacraft_i18n::n_;

use super::{Body, Ctl, Mark, NONE, Press, Slot, Tab, c, g, i};
use crate::window::icons::Base;

/// The items of Orientation. **Their ids and captions are ours**: the map names the control and says nothing of what is in it. The row of the way the page
/// is held is marked (`page.setup`'s `orientation`).
const ORIENTATION_ITEMS: &[Ctl] = &[
    c("PageOrientationPortrait", i(Base::PagePortrait))
        .g(n_!("Portrait"))
        .cmd_with("page.orientation", r#"{"orientation":"portrait"}"#)
        .mark(Mark::Orientation("portrait")),
    c("PageOrientationLandscape", i(Base::PageLandscape))
        .g(n_!("Landscape"))
        .cmd_with("page.orientation", r#"{"orientation":"landscape"}"#)
        .mark(Mark::Orientation("landscape")),
];
/// The rows of Size under its list of named sizes. Fit to Drawing fits the page in view to its shapes (`page.fit_to_drawing`); More Page Sizes
/// opens Page Setup on its Page Size tab.
const FIT_ITEMS: &[Ctl] = &[
    c("PageFitToDrawing", i(Base::Fit)).k("F").l(n_!("Fit to Drawing")).cmd("page.fit_to_drawing"),
    c("MorePageSizes", i(Base::Page)).k("M").l(n_!("More Page Sizes...")).cmd_with("window.pageSetup", r#"{"tab":"Page Size"}"#),
];
/// The row under Change Style's tiles (the id is the map's): **Apply Automatic Layouts to Shape Styles**, a check item checked when the window
/// opens. The mark is the window's own (provisional), and a family chosen sends it as `orgchart.change_family`'s `layout` (`features/org.rs`).
pub(super) const ORG_FAMILY_ITEMS: &[Ctl] =
    &[c("LayoutApplyToShapeStyle", i(Base::Swap)).l(n_!("Apply Automatic Layouts to Shape Styles")).check().cmd("window.orgChartAutoLayout")];
/// The rows under the Themes gallery's tiles. No Theme is ours (names it and the map has no id for it): it sends `theme.apply` with `none`.
/// Apply Theme to New Shapes is the person's setting (`theme.apply_to_new_shapes`): the box shows it, and a press sends the other state.
const THEME_TILES: &[Ctl] = &[
    c("ThemeNone", i(Base::Square)).g(n_!("No Theme")).cmd_with("theme.apply", r#"{"theme":"none"}"#).mark(Mark::NoTheme),
    c("ThemeApplyToNewShapes", i(Base::Palette)).k("A").l(n_!("Apply Theme to New Shapes")).check().cmd("theme.apply_to_new_shapes"),
];
/// The row under the Colors menu's colour variants, the drawing's own sets and the built-in sets: New Theme Colors (`dialogs/theme_colours.rs`), quiet on a page with no theme.
const COLOUR_ITEMS: &[Ctl] = &[c("ThemeColorsCreateNew", i(Base::Plus)).l(n_!("Create New Theme Colors...")).cmd("window.themeColors")];
/// The four levels of the Embellishment sub-menu: each sends `theme.embellishment` for the page on view, and the page's is marked.
const EMBELLISHMENT_ITEMS: &[Ctl] = &[
    c("EmbellishmentAutomatic", i(Base::Star))
        .l(n_!("Automatic"))
        .cmd_with("theme.embellishment", r#"{"level":"automatic"}"#)
        .mark(Mark::Embellishment("automatic")),
    c("EmbellishmentLow", i(Base::Star)).l(n_!("Low")).cmd_with("theme.embellishment", r#"{"level":"low"}"#).mark(Mark::Embellishment("low")),
    c("EmbellishmentMedium", i(Base::Star))
        .l(n_!("Medium"))
        .cmd_with("theme.embellishment", r#"{"level":"medium"}"#)
        .mark(Mark::Embellishment("medium")),
    c("EmbellishmentHigh", i(Base::Star)).l(n_!("High")).cmd_with("theme.embellishment", r#"{"level":"high"}"#).mark(Mark::Embellishment("high")),
];
/// The rows of the Variants menu: its four sub-menus.
const VARIANT_ITEMS: &[Ctl] = &[
    c("ThemeColorsGallery", i(Base::Palette)).l(n_!("Colors")).cmd("theme.color_set").menu(COLOUR_ITEMS).body(Body::VariantColours),
    c("ThemeEffectsGallery", i(Base::Shadow)).g(n_!("Effects")).cmd("theme.effects").menu(NONE).body(Body::ThemeEffects),
    c("ThemeConnectorsGallery", i(Base::Connector)).l(n_!("Connectors")).cmd("theme.connectors").menu(NONE).body(Body::ThemeConnectors),
    c("EmbellishmentGallery", i(Base::Star)).l(n_!("Embellishment")).cmd("theme.embellishment").menu(EMBELLISHMENT_ITEMS),
];
/// The rows of the Hand-Drawn button's menu (`hand-drawn.md`): the whole drawing by hand or plain, and the paper behind the page. **Their ids and the captions of
/// the first two are ours.** The row the drawing is in is marked (`features/hand_drawn.rs`), and Add Paper reads Remove Paper on a page that has the paper.
const HAND_DRAWN_ITEMS: &[Ctl] = &[
    c("SketchAllPages", i(Base::HandDrawn)).k("S").g(n_!("Sketch All Pages")).cmd_with("document.sketch", r#"{"on":true}"#),
    c("SketchNone", i(Base::Square)).k("N").g(n_!("No Sketch")).cmd_with("document.sketch", r#"{"on":false}"#),
    c("SketchAddPaper", i(Base::Page)).k("P").g(n_!("Add Paper")).cmd("format.paper"),
];
/// The rows of Connectors. The three styles style the connectors selected, and the page's default for new connectors when none is (`connector.style`;
/// the window adds `ids` and `page`, `ribbon/design.rs`); the row of the page's default is marked. Show Line Jumps is the page's check box
/// (`connector.line_jumps`, which the window sends with the state the page is not in).
const CONNECTOR_ITEMS: &[Ctl] = &[
    c("ConnectorRightAngle", i(Base::Connector))
        .k("R")
        .l(n_!("Right Angle"))
        .cmd_with("connector.style", r#"{"style":"right_angle"}"#)
        .mark(Mark::ConnectorStyle("right_angle")),
    c("ConnectorStraightLines", i(Base::Line))
        .k("S")
        .l(n_!("Straight Lines"))
        .cmd_with("connector.style", r#"{"style":"straight"}"#)
        .mark(Mark::ConnectorStyle("straight")),
    c("ConnectorCurvedLines", i(Base::Arc))
        .k("C")
        .l(n_!("Curved Lines"))
        .cmd_with("connector.style", r#"{"style":"curved"}"#)
        .mark(Mark::ConnectorStyle("curved")),
    c("ConnectorShowLineJumps", i(Base::Freeform)).k("J").l(n_!("Show Line Jumps")).check().cmd_with("connector.line_jumps", r#"{"show":true}"#),
];

pub(super) static DESIGN: Tab = Tab {
    id: "TabDesign",
    // i18n: The name of the tab that holds the page's setup, the themes and the backgrounds.
    label: n_!("Design"),
    key: "G",
    groups: &[
        g(
            "GroupPrintPreviewPageSetup",
            n_!("Page Setup"),
            true,
            i(Base::Page),
            &[
                Slot::Big(c("PageOrientation", i(Base::PagePortrait)).k("O").l(n_!("Orientation")).menu(ORIENTATION_ITEMS)),
                // i18n: The size of the page. The group that sizes a container has the same name.
                Slot::Big(c("PageSize", i(Base::Resize)).k("SZ").l(n_!("Size")).menu(FIT_ITEMS).body(Body::PageSizes)),
                Slot::Big(c("AutoSizePage", i(Base::Fit)).k("A").l(n_!("Auto Size")).cmd("page.auto_size").press(Press::AutoSize)),
            ],
        )
        .k("ZS")
        .launch(c("PageSetupDialog", i(Base::Page)).k("SP").l(n_!("Page Setup")).cmd_with("window.pageSetup", r#"{"tab":"Page Size"}"#)),
        g(
            "GroupThemes",
            n_!("Themes"),
            true,
            i(Base::Palette),
            &[Slot::Gallery(c("ThemesGallery", i(Base::Palette)).k("H").g(n_!("Themes")).cmd("theme.apply").body(Body::Themes).gallery(THEME_TILES))],
        )
        .k("ZT"),
        g(
            "GroupThemeVariants",
            n_!("Variants"),
            true,
            i(Base::Palette),
            &[Slot::Gallery(
                c("ThemeVariantsGallery", i(Base::Swatches))
                    .k("V")
                    .l(n_!("Variants"))
                    .cmd("theme.variant")
                    .body(Body::Variants)
                    .gallery(VARIANT_ITEMS),
            )],
        )
        .k("ZP"),
        g(
            "GroupHandDrawn",
            // i18n: The look of a drawing as if drawn by hand. The group on the Design tab and its button.
            n_!("Hand-Drawn"),
            false,
            i(Base::HandDrawn),
            &[Slot::Big(
                c("HandDrawn", i(Base::HandDrawn)).k("N").g(n_!("Hand-Drawn")).split(HAND_DRAWN_ITEMS).cmd("document.sketch").press(Press::Sketch),
            )],
        )
        .k("ZH"),
        g(
            "GroupBackgrounds",
            n_!("Backgrounds"),
            true,
            i(Base::Picture),
            &[
                Slot::Big(
                    c("BackgroundsGallery", i(Base::Picture))
                        .k("B")
                        .l(n_!("Backgrounds"))
                        .cmd("page.design_background")
                        // Background Color opens the Fill menu's palette beside its row, with no No Fill.
                        .menu(&[c("BackgroundColor", i(Base::Bucket))
                            .k("B")
                            .l(n_!("Background Color"))
                            .cmd("format.backgroundColor")
                            .palette("background_color", None)])
                        .body(Body::PageBackgrounds),
                ),
                Slot::Big(
                    c("BordersAndTitlesGallery", i(Base::Table))
                        .k("D")
                        .l(n_!("Borders & Titles"))
                        .cmd("page.design_border")
                        .menu(NONE)
                        .body(Body::PageBorders),
                ),
            ],
        )
        .k("ZB")
        .launch(c("PageSetupPageDialog", i(Base::Page)).k("SB").l(n_!("Page Setup")).cmd_with("window.pageSetup", r#"{"tab":"Page Properties"}"#)),
        g(
            "GroupLayoutRouting",
            n_!("Layout"),
            true,
            i(Base::Connector),
            &[
                Slot::Big(
                    c("PageRelayoutGallery", i(Base::Swap))
                        .k("R")
                        .l(n_!("Re-Layout Page"))
                        .cmd("window.relayout")
                        .menu(&[c("LayoutMoreOptions", i(Base::Gear)).k("M").l(n_!("More Layout Options...")).cmd("window.relayoutOptions")])
                        .body(Body::Layouts),
                ),
                Slot::Big(c("ConnectorsGallery", i(Base::Connector)).k("C").l(n_!("Connectors")).menu(CONNECTOR_ITEMS)),
            ],
        )
        .k("ZL")
        .launch(
            c("PageSetupLayoutAndRoutingDialog", i(Base::Connector))
                .k("LR")
                .l(n_!("Layout & Routing"))
                .cmd_with("window.pageSetup", r#"{"tab":"Layout and Routing"}"#),
        ),
    ],
};
