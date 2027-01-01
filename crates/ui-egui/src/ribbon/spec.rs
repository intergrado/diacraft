//! What the ribbon holds: tabs, their groups in order, and each group's controls, as tables.
//!
//! A control's `id` is the name the map gives it.
//! Its caption is a label the map confirms ([`Ctl::l`]) or, where the map has none, a caption of DiaCraft's own written out by hand until a
//! source confirms one ([`Ctl::g`], listed by `unconfirmed_captions`): the map says not to derive a label from an id. A control works only
//! when it names a [`Ctl::command`] that exists; every other control is drawn disabled. Sizes are the layout's own choice, since the map gives
//! order and names and not sizes: a [`Slot::Big`] is a large button, a [`Slot::Stack`] a column of up to three small
//! ones with their labels, a [`Slot::Rows`] rows of small icon buttons (Font, Paragraph), and a [`Slot::Gallery`] a wide strip of tiles.

mod canvas_menus;
mod container_format;
mod cross_functional;
mod ctl;
mod data;
mod design;
mod developer;
mod draw;
mod group;
mod help;
mod home;
mod insert;
mod org_chart;
mod process;
mod review;
mod shape_styles;
mod sheet_design;
mod view;

pub use canvas_menus::{CANVAS_MENU, CONNECTOR_MENU, EMPTY_BPMN_CANVAS_MENU, EMPTY_CANVAS_MENU, LANE_MENU, PHASE_MENU};
pub use ctl::Ctl;
pub use group::Group;

pub(crate) use canvas_menus::{
    CANVAS_DATA_WITH_ROWS, CANVAS_EDIT_HYPERLINKS, CANVAS_PASTE_SPECIAL, QUICK_ACCESS_ARROW_MENU, QUICK_ACCESS_MENU, RIBBON_MENU, TEXT_MENU,
};
pub(crate) use canvas_menus::{CONNECTOR_DATA, CONNECTOR_EDIT_HYPERLINKS, QUICK_ACCESS_ABOVE, QUICK_ACCESS_ABOVE_SHORT, QUICK_ACCESS_SHOW};
pub(crate) use container_format::{CONTAINER_MARGIN_ITEMS_METRIC, CONTAINER_MARGIN_ITEMS_US};
pub(crate) use cross_functional::CROSS_FUNCTIONAL_TAB;
pub(crate) use ctl::{MINI_BRING_TO_FRONT, MINI_SEND_TO_BACK, MINI_STYLES};
pub(crate) use developer::{CANVAS_SHOW_SHEET, DEVELOPER_TAB};
pub(crate) use home::{MINI_ALIGN, MINI_ALIGN_TEXT, MINI_BRING_FORWARD, MINI_DRAWING_TOOLS, MINI_SEND_BACKWARD};
pub(crate) use shape_styles::{BEGIN_ARROW_ITEMS, DASH_ITEMS, END_ARROW_ITEMS};
pub(crate) use sheet_design::SHEET_DESIGN_TAB;

use container_format::CONTAINER_FORMAT;
use cross_functional::CROSS_FUNCTIONAL_FLOWCHART;
use data::DATA;
use design::DESIGN;
use developer::DEVELOPER;
use draw::DRAW;
use help::HELP;
use home::{BACK_ITEMS, FRONT_ITEMS, HOME, MINI_STYLES_ITEMS};
use insert::INSERT;
use org_chart::ORG_CHART;
use process::PROCESS;
use review::REVIEW;
use sheet_design::SHEET_DESIGN;
use view::VIEW;

use diacraft_engine::formatting::{Align, VAlign};
use diacraft_i18n::n_;

use crate::window::i18n::{RIBBON, RIBBON_TAB, ribbon_label_in};
use crate::window::icons::{Badge, Base, Icon};

const PLUS: Badge = Badge::Plus;
const NONE: &[Ctl] = &[];

/// The captions of the copies for other programs: the labels of the engine's commands (`diacraft_engine::cmd::COPY_DRAWIO_LABEL` and the others beside it, which a test
/// holds equal to these), written here so that the list of translated words has them.
// i18n: draw.io is the name of another program and stays as it is.
const COPY_DRAWIO: &str = n_!("Copy as draw.io Diagram");

// i18n: Excalidraw is the name of another program and stays as it is.
const COPY_EXCALIDRAW: &str = n_!("Copy as Excalidraw");

// i18n: Excalidraw is the name of another program and stays as it is.
const COPY_PAGE_EXCALIDRAW: &str = n_!("Copy Page as Excalidraw");

// i18n: Mermaid is the name of a format and stays as it is.
const COPY_MERMAID: &str = n_!("Copy as Mermaid");

// i18n: Mermaid is the name of a format and stays as it is.
const COPY_PAGE_MERMAID: &str = n_!("Copy Page as Mermaid");

/// The name of the File tab, which comes first and opens the File view, not a ribbon body.
pub(crate) const FILE_TAB: &str = n_!("File");

/// The id of the File tab, as the other tabs have theirs ([`Tab::id`]): the translated labels are looked up by it.
pub(crate) const FILE_TAB_ID: &str = "TabFile";

/// What kind of control it is, which decides how it draws and what a press does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Runs its command.
    Button,
    /// Opens a menu of [`Ctl::items`].
    Menu,
    /// Runs its command, with a separate arrow that opens the menu.
    Split,
    /// A check box: its command toggles.
    Check,
    /// A box with a drop-down arrow (a font, a size).
    Combo,
    /// A strip of tiles with a drop-down arrow at its end.
    Gallery,
    /// The name over a group of rows of a menu: it does nothing, takes no focus and is not a control.
    Heading,
    /// The line between two groups of rows of a menu: it does nothing, takes no focus and has no caption.
    Separator,
}

/// What a control that stands for a style or an alignment shows of the selection (`format.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    None,
    Bold,
    Italic,
    Underline,
    Strike,
    /// The two lines under, and through, the text (`DblUnderline`, `DoubleStrikethrough`).
    DoubleUnderline,
    DoubleStrike,
    /// The characters are lowered, or raised (`Pos`).
    Subscript,
    Superscript,
    Left,
    Center,
    Right,
    Justify,
    /// The lines of the paragraphs fill the margins, the last too (`HorzAlign` 4). No ribbon button has it (`ParagraphDistributed` is off the ribbon): the Text dialog's
    /// Alignment choices do.
    Distributed,
    /// The words stand here in the block, up and down and across: a row of the nine places of the mini toolbar's Align Text.
    Place(VAlign, Align),
    Top,
    Middle,
    Bottom,
    /// The paragraphs have a bullet.
    Bullets,
    /// The text runs down the block (`TextDirection` 1).
    Vertical,
    /// The paragraphs read left to right, or right to left (`Flags`).
    Ltr,
    Rtl,
    /// The letters show as capitals, or as small capitals (Change Case).
    AllCaps,
    SmallCaps,
    /// Auto Size of the page on view (`page.auto_size`): pressed when the page grows by itself.
    AutoSize,
    /// The drawing is drawn as if by hand (`document.sketch`): the root style says so.
    Sketch,
}

/// What a menu holds besides its items: a list the window makes from the document or from the engine's tables, which a table of `&'static` controls
/// cannot hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    None,
    /// The named page sizes, in the groups of `page.presets`, with the size of the page on view marked (`page.size`).
    PageSizes,
    /// The tiles of the Themes gallery, from `theme.list` (`ribbon/design.rs`).
    Themes,
    /// The tiles of the Variants gallery: the four variants of the page's theme.
    Variants,
    /// The four colour variants of the page's theme, as the rows of the Colors menu.
    VariantColours,
    /// The tiles of the Variants menu's Effects sub-menu: the schemes of `theme.list`, each drawn by the renderer (`ribbon/scheme_tiles.rs`).
    ThemeEffects,
    /// The tiles of the Variants menu's Connectors sub-menu: the same schemes, each drawn with their connectors (`ribbon/scheme_tiles.rs`).
    ThemeConnectors,
    /// The tiles of the container gallery (`features/container.rs`).
    ContainerStyles,
    /// The nine margins of the Container Format tab, in the units of the page on view (`features/container.rs`).
    ContainerMargins,
    /// The tiles of the Callout gallery: the engine's fourteen, drawn as pictures (`ribbon/callouts.rs`).
    Callouts,
    /// The tiles of the Re-Layout Page gallery: the layouts of the engine, each a picture of what it makes (`features/relayout.rs`).
    Layouts,
    /// The tiles of the Change Shape gallery: the masters of the stencils that are open, for the shapes selected (`ribbon/change_shape.rs`).
    Masters,
    /// The Variant Styles and the Theme Styles of the Quick Styles gallery, for the first shape selected (`ribbon/quick_styles.rs`).
    QuickStyles,
    /// The check boxes of the ShapeSheet window's Show Sections card, one for each section the sheet on top shows (`sheet/cards.rs`).
    SheetSections,
    /// The tiles of the Backgrounds gallery: the engine's page background designs, drawn by the renderer (`features/page_design.rs`).
    PageBackgrounds,
    /// The tiles of the Borders & Titles gallery (`features/page_design.rs`).
    PageBorders,
    /// The tiles of the Card Styles gallery of the Org Chart tab: the default and the twelve style families (`features/org/style.rs`).
    OrgStyles,
    /// The tiles of the Change Style gallery of the Org Chart tab: the families of org chart shapes (`features/org/family.rs`).
    OrgFamilies,
    /// The Data Graphics gallery of the Data tab: the fields of the shape, the sixteen styles and No Data Graphic (`features/data/graphic.rs`).
    DataGraphics,
    /// The tiles of the Cross-Functional Flowchart tab's Style gallery: the engine's twelve styles as named pictures (`features/swimlane.rs`).
    SwimlaneStyles,
    /// The rows of Rules to Check: the drawing's rule sets, each ticked while it is checked (`ribbon/rule_rows.rs`).
    RuleSets,
    /// The rows of Import Rules From: the rule sets DiaCraft ships (`ribbon/rule_rows.rs`).
    RuleSources,
    /// The pages of Link to Existing, ticked where the shapes selected link to them (`features/subprocess/rows.rs`).
    SubprocessPages,
    /// The data sets of Show Linked Row, for a shape linked to rows of several (`ribbon/linked_rows.rs`). The menu gives the row this body while it is so (`controls::menu_item_now`).
    LinkedRows,
    /// The windows of the drawing, in the order they were opened, the one in front ticked (`ribbon/window_rows.rs`).
    Windows,
}

/// What a row of a menu stands for in the state of the page on view, so that the row of the one the page has is marked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    None,
    /// The page is held this way, `portrait` or `landscape`.
    Orientation(&'static str),
    /// The page's default connector style is this one, as `connector.style` spells it (`right_angle`, `straight`, `curved`), and no connector is selected.
    ConnectorStyle(&'static str),
    /// The page has no theme.
    NoTheme,
    /// The page's embellishment level is this one, as `theme.embellishment` spells it (`automatic`, `low`, `medium`, `high`).
    Embellishment(&'static str),
    /// The letters of the selection show this case, as `text.format` spells it (`normal`, `all_caps`, `initial_caps`, `small_caps`).
    Case(&'static str),
    /// The paragraphs of the selection have this bullet (0 for none).
    Bullet(u8),
    /// The containers selected resize this way, as `container.auto_resize` spells it (`none`, `expand`, `fit`).
    ContainerResize(&'static str),
    /// The containers selected have their heading on this side (`top`, `right`, `bottom`, `left`).
    ContainerHeading(&'static str),
    /// The containers selected have this margin, as the row of the Margins menu writes it ("2.5 mm", "0.0625 in").
    ContainerMargin(&'static str),
    /// The lanes of the page's structure lie this way, as `swimlane.orientation` spells it (`horizontal`, `vertical`).
    SwimlaneOrientation(&'static str),
    /// The structure of lanes selected (else the page's first) runs this way, as `swimlane.direction` spells it (`left_to_right`, `right_to_left`).
    SwimlaneDirection(&'static str),
    /// The page's org chart is laid out this way, a word of `orgchart.layout`.
    OrgLayout(&'static str),
    /// The position selected arranges its reports this way, a word of `orgchart.arrange`.
    OrgArrangement(&'static str),
}

/// A caption of a part of a menu that the map does not list as a control (a row of a palette): its words, and whether the map confirms them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Caption {
    pub text: &'static str,
    /// The map confirms [`Caption::text`]. None of the palette's does: the map names the galleries and not what is in them.
    pub confirmed: bool,
}

/// A palette of colours at the top of a menu: a press on a colour runs the menu control's command with the colour as `#rrggbb` (or `theme:accent2:40`, `default`, `none`) under `key`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub key: &'static str,
    /// The row that sends `none` under `key` (No Fill, No Line), if the colour can be taken away.
    pub none: Option<Caption>,
    /// The row that opens the Colors dialog (More Colors...).
    pub more: Caption,
    /// The row that hands the colour to the theme (Use Default), sent as `default`.
    pub default: Caption,
    /// Whether the command takes a colour of the page's theme and `default` under `key`: the palette then has Use Default, Theme Colors and Variant Colors above the fixed colours.
    pub themed: bool,
    /// Whether its rows take KeyTips in an open menu: Use Default U, No Fill or No Line N, More Colors M. The swatches take none.
    pub keyed: bool,
}

/// What a menu item draws at its left, in place of an icon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sample {
    Icon,
    /// A line of this weight, in points.
    Weight(f32),
    /// A line of this dash pattern (`LinePattern`, 1 to 23).
    Dash(u8),
    /// The end of a line with this line end number, at its begin or its end.
    Arrow {
        number: u8,
        begin: bool,
    },
    /// DiaCraft's line end at this place of `diacraft_engine::line_styles::END_DESIGNS`, at the line's begin or its end.
    Marker {
        index: u8,
        begin: bool,
    },
    /// DiaCraft's dash style at this place of `diacraft_engine::line_styles::DASH_STYLES`.
    Style(u8),
    /// A line with both its ends: the begin end and the end end, by their line end numbers (`arrow_pairs.rs`).
    Ends {
        begin: u8,
        end: u8,
    },
}

/// How a group lays a control out.
#[derive(Clone, Copy, Debug)]
pub enum Slot {
    Big(Ctl),
    Stack(&'static [Ctl]),
    Rows(&'static [&'static [Ctl]]),
    Gallery(Ctl),
}

/// A tab.
#[derive(Clone, Copy, Debug)]
pub struct Tab {
    pub id: &'static str,
    pub label: &'static str,
    /// Its KeyTip on the first level (`""`: none).
    pub key: &'static str,
    pub groups: &'static [Group],
}

/// What decides which tabs are on the row beyond the default ones.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TabContext {
    /// The Developer tab is on (it is off until turned on).
    pub developer: bool,
    /// The document holds an org chart, which brings its own tab.
    pub org_chart: bool,
    /// A container is selected, which brings the Container Format tab at the right end of the row, after Help.
    pub container: bool,
    /// The page on view has swimlanes, which brings the Cross-Functional Flowchart tab after Help, before the Container Format tab.
    pub swimlane: bool,
    /// A ShapeSheet window is open and has the focus, which brings the ShapeSheet Design tab at the right end of the row.
    pub sheet: bool,
}

pub(super) const fn i(base: Base) -> Icon {
    Icon::of(base)
}

/// The rows of `head` followed by those of `tail`, as one table of `N` rows: a menu that ends in rows of its own where a shared list ends before them. A table of another length
/// than `N` is cut or padded with its first row, and a test of each menu holds the counts.
pub(super) const fn joined<const N: usize>(head: &[Ctl], tail: &[Ctl]) -> [Ctl; N] {
    let pad = match head {
        [first, ..] => *first,
        [] => c("", i(Base::PenLine)),
    };
    let mut rows = [pad; N];
    let mut at = 0;
    while at < head.len() && at < N {
        rows[at] = head[at];
        at += 1;
    }
    let mut from = 0;
    while from < tail.len() && at < N {
        rows[at] = tail[from];
        at += 1;
        from += 1;
    }
    rows
}

/// A button with this id and icon, and the id as its caption until [`Ctl::l`] or [`Ctl::g`] says otherwise.
pub(super) const fn c(id: &'static str, icon: Icon) -> Ctl {
    Ctl {
        id,
        label: id,
        context: RIBBON,
        confirmed: false,
        icon,
        kind: Kind::Button,
        command: None,
        args: "",
        press: Press::None,
        palette: None,
        sample: Sample::Icon,
        mark: Mark::None,
        body: Body::None,
        items: &[],
        key: "",
    }
}

const fn g(id: &'static str, label: &'static str, confirmed: bool, icon: Icon, slots: &'static [Slot]) -> Group {
    Group { id, label, confirmed, slots, launcher: None, icon, key: "" }
}

/// The name over a group of rows of a menu (`Kind::Heading`), as the reference's galleries name their groups (`shape-effects.md`). It does nothing and has no command.
const fn heading(id: &'static str, label: &'static str) -> Ctl {
    let mut ctl = c(id, i(Base::Shadow)).l(label);
    ctl.kind = Kind::Heading;
    ctl
}

/// The tabs with a ribbon body that show for `cx`, in the order of the row (Home, Insert, Draw, Design,
/// Data, Process, Review, View, then Developer if on, Org Chart for an org chart, Help).
pub fn visible_tabs(cx: TabContext) -> Vec<&'static Tab> {
    let mut tabs = vec![&HOME, &INSERT, &DRAW, &DESIGN, &DATA, &PROCESS, &REVIEW, &VIEW];
    if cx.developer {
        tabs.push(&DEVELOPER);
    }
    if cx.org_chart {
        tabs.push(&ORG_CHART);
    }
    tabs.push(&HELP);
    // A contextual tab is added at the right end of the row, and goes when its object is not selected: a template's tab first, then Container Format.
    if cx.swimlane {
        tabs.push(&CROSS_FUNCTIONAL_FLOWCHART);
    }
    if cx.container {
        tabs.push(&CONTAINER_FORMAT);
    }
    if cx.sheet {
        tabs.push(&SHEET_DESIGN);
    }
    tabs
}

/// The whole row for `cx`, File first: each tab's id and its label.
pub(crate) fn tab_row(cx: TabContext) -> Vec<(&'static str, &'static str)> {
    std::iter::once((FILE_TAB_ID, FILE_TAB)).chain(visible_tabs(cx).into_iter().map(|t| (t.id, t.label))).collect()
}

/// A tab's name in the window's language: the row for a tab's name where a catalog has one, else the ribbon's row.
pub(crate) fn tab_caption(label: &'static str) -> &'static str {
    ribbon_label_in(RIBBON_TAB, label)
}

/// The labels of the whole row for `cx`, File first.
pub fn tab_names(cx: TabContext) -> Vec<&'static str> {
    tab_row(cx).into_iter().map(|(_, label)| label).collect()
}

/// The tab with this label, whether or not it shows now.
pub fn tab_by_label(label: &str) -> Option<&'static Tab> {
    all_tabs().into_iter().find(|t| t.label == label)
}

/// A control of the top level of the Home tab with this id: what a pane that does what a Home control does asks for (Format Shape's colours).
pub(crate) fn home_control(id: &str) -> Option<&'static Ctl> {
    HOME.groups.iter().flat_map(|group| group.top_level()).find(|top| top.id == id)
}

/// Every tab that can show, for tests and the parity count.
pub fn all_tabs() -> Vec<&'static Tab> {
    visible_tabs(TabContext { developer: true, org_chart: true, container: true, swimlane: true, sheet: true })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/ribbon/spec/tests.rs"]
mod tests;
