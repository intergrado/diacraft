//! The menus of the Shape Styles group: fill, line, shadow and effects.

use diacraft_i18n::{n_, nc_};

use super::super::lines::arrow_pairs::{ITEMS as ARROW_PAIRS, ROWS as ARROW_PAIR_ROWS};
use super::super::lines::line_ends::NAMES;
use super::super::lines::line_styles::{BEGIN_MARKER_ITEMS, DASH_STYLE_ITEMS, END_MARKER_ITEMS};
use super::{Ctl, Sample, c, heading, i, joined};
use crate::window::icons::{Badge, Base};

/// A transparency item of the Fill or the Line menu: `format.shape` with the key and the percent. **Ids of items under a map id are ours**, as are their captions (the map lists the
/// galleries and not what is in them).
macro_rules! transparency {
    ($id:literal, $label:expr, $key:literal, $percent:literal) => {
        c($id, i(Base::Bucket)).g($label).cmd_with("format.shape", concat!("{\"", $key, "\":", $percent, "}"))
    };
}
/// A pattern item of the Fill menu: `format.shape` with the `FillPattern` number. The ground is what the shape has.
macro_rules! pattern {
    ($id:literal, $label:expr, $n:literal) => {
        c($id, i(Base::Bucket)).g($label).cmd_with("format.shape", concat!("{\"fill_pattern\":", $n, "}"))
    };
}
/// A "No ..." item of an Effects sub-menu: its command with `none`, under its effect's icon struck through.
macro_rules! effect_none {
    ($id:literal, $drawing:ident, $label:expr, $command:literal, $args:literal) => {
        c($id, i(Base::$drawing).with(Badge::Struck)).l($label).cmd_with($command, $args)
    };
}
/// An Effects shadow preset: `format.shadow` with its word (`shape.shadow`). The gallery is `named` only; words ours.
macro_rules! shadow {
    ($id:literal, $label:expr, $word:literal) => {
        c($id, i(Base::Shadow)).g($label).cmd_with("format.shadow", concat!("{\"preset\":\"", $word, "\"}"))
    };
}
/// A weight item: `format.shape` with the weight in points. **Ids of items under a map id are ours**, as are their captions (the map lists the
/// galleries and not what is in them).
macro_rules! weight {
    ($id:literal, $label:expr, $points:literal) => {
        c($id, i(Base::PenLine)).g($label).cmd_with("format.shape", concat!("{\"weight\":", $points, "}")).sample(Sample::Weight($points))
    };
}

/// A dash item: `format.shape` with the line pattern number (lists the 22 patterns after the solid line).
macro_rules! dash {
    ($id:literal, $label:expr, $n:literal) => {
        c($id, i(Base::PenLine)).g($label).cmd_with("format.shape", concat!("{\"pattern\":", $n, "}")).sample(Sample::Dash($n))
    };
}

/// A line end item, for the begin or the end of a line: the number, with the caption and the picture `line_ends.rs` holds.
macro_rules! line_end {
    ($n:literal, begin) => {
        c(concat!("BeginArrow", $n), i(Base::PenLine))
            .g(NAMES[$n])
            .cmd_with("format.shape", concat!("{\"begin_arrow\":", $n, "}"))
            .sample(Sample::Arrow { number: $n, begin: true })
    };
    ($n:literal, end) => {
        c(concat!("EndArrow", $n), i(Base::PenLine))
            .g(NAMES[$n])
            .cmd_with("format.shape", concat!("{\"end_arrow\":", $n, "}"))
            .sample(Sample::Arrow { number: $n, begin: false })
    };
}
/// Allow Themes is a check item (`format.allowThemes`: ticked while no shape selected holds a theme lock, a press sends the other state). Remove Theme (`format.removeTheme`) takes the theme
/// off the shapes selected, and is greyed where none of them has one it can lose.
pub(super) const STYLES_ITEMS: &[Ctl] = &[
    c("AllowThemes", i(Base::Palette)).k("A").l(n_!("Allow Themes")).check().cmd("format.allowThemes"),
    c("RemoveTheme", i(Base::Palette).with(Badge::Cross)).k("M").l(n_!("Remove Theme")).cmd("format.removeTheme"),
];
const FILL_TRANSPARENCY_ITEMS: &[Ctl] = &[
    transparency!("FillTransparency0", n_!("0% (opaque)"), "fill_transparency", 0),
    transparency!("FillTransparency25", n_!("25%"), "fill_transparency", 25),
    transparency!("FillTransparency50", n_!("50%"), "fill_transparency", 50),
    transparency!("FillTransparency75", n_!("75%"), "fill_transparency", 75),
    transparency!("FillTransparency100", n_!("100% (clear)"), "fill_transparency", 100),
    c("FillTransparencyMore", i(Base::Bucket)).k("M").g(n_!("More Transparency Options...")).cmd_with("format.options", r#"{"section":"Fill"}"#),
];
const LINE_TRANSPARENCY_ITEMS: &[Ctl] = &[
    transparency!("LineTransparency0", n_!("0% (opaque)"), "line_transparency", 0),
    transparency!("LineTransparency25", n_!("25%"), "line_transparency", 25),
    transparency!("LineTransparency50", n_!("50%"), "line_transparency", 50),
    transparency!("LineTransparency75", n_!("75%"), "line_transparency", 75),
    transparency!("LineTransparency100", n_!("100% (clear)"), "line_transparency", 100),
    c("LineTransparencyMore", i(Base::PenLine)).k("M").g(n_!("More Transparency Options...")).cmd_with("format.options", r#"{"section":"Line"}"#),
];
/// A gradient preset of the Fill menu: `format.gradient` for the shapes selected, with the colour they have and a lighter one (the engine's start). The pane's Gradient fill holds the stops.
const GRADIENT_ITEMS: &[Ctl] = &[
    c("FillGradientDown", i(Base::Bucket)).g(n_!("Linear, Top to Bottom")).cmd_with("format.gradient", r#"{"kind":"linear","angle":90}"#),
    c("FillGradientUp", i(Base::Bucket)).g(n_!("Linear, Bottom to Top")).cmd_with("format.gradient", r#"{"kind":"linear","angle":270}"#),
    c("FillGradientRight", i(Base::Bucket)).g(n_!("Linear, Left to Right")).cmd_with("format.gradient", r#"{"kind":"linear","angle":0}"#),
    c("FillGradientLeft", i(Base::Bucket)).g(n_!("Linear, Right to Left")).cmd_with("format.gradient", r#"{"kind":"linear","angle":180}"#),
    c("FillGradientRadial", i(Base::Bucket)).g(n_!("Radial, from the Center")).cmd_with("format.gradient", r#"{"kind":"radial","origin":"center"}"#),
    c("FillGradientRectangular", i(Base::Bucket))
        .g(n_!("Rectangular, from the Center"))
        .cmd_with("format.gradient", r#"{"kind":"rectangular","origin":"center"}"#),
    c("FillGradientMore", i(Base::Bucket)).k("M").g(n_!("More Gradients...")).cmd_with("format.options", r#"{"section":"Fill"}"#),
];
const PATTERN_ITEMS: &[Ctl] = &[
    // i18n: A fill of one colour, with no pattern.
    pattern!("FillPatternSolid", nc_!("ribbon.fill", "Solid"), 1).of("ribbon.fill"),
    pattern!("FillPattern2", n_!("Diagonal lines, rising"), 2),
    // i18n: A fill pattern of lines that cross, upright and level.
    pattern!("FillPattern3", nc_!("ribbon.fill", "Grid"), 3).of("ribbon.fill"),
    pattern!("FillPattern4", n_!("Diagonal lattice"), 4),
    pattern!("FillPattern5", n_!("Diagonal lines, falling"), 5),
    pattern!("FillPattern6", n_!("Horizontal lines"), 6),
    pattern!("FillPattern7", n_!("Vertical lines"), 7),
    pattern!("FillPattern8", n_!("Dense speckle"), 8),
    pattern!("FillPattern9", n_!("Speckle"), 9),
    pattern!("FillPattern10", n_!("Medium speckle"), 10),
    pattern!("FillPattern11", n_!("Light speckle"), 11),
    pattern!("FillPattern12", n_!("Sparse dots"), 12),
    pattern!("FillPattern13", n_!("Heavy horizontal bars"), 13),
    pattern!("FillPattern14", n_!("Heavy vertical bars"), 14),
    pattern!("FillPattern15", n_!("Heavy diagonals, falling"), 15),
    pattern!("FillPattern16", n_!("Heavy diagonals, rising"), 16),
    pattern!("FillPattern17", n_!("Small checks"), 17),
    pattern!("FillPattern18", n_!("Dense lattice"), 18),
    pattern!("FillPattern19", n_!("Thin horizontal lines"), 19),
    pattern!("FillPattern20", n_!("Thin vertical lines"), 20),
    pattern!("FillPattern21", n_!("Thin diagonals, falling"), 21),
    pattern!("FillPattern22", n_!("Thin diagonals, rising"), 22),
    pattern!("FillPattern23", n_!("Fine grid"), 23),
    pattern!("FillPattern24", n_!("Fine lattice"), 24),
];
pub(super) const FILL_ITEMS: &[Ctl] = &[
    c("FillGradientMenu", i(Base::Bucket)).k("G").g(n_!("Gradient")).menu(GRADIENT_ITEMS),
    c("FillPatternMenu", i(Base::Bucket)).k("P").g(n_!("Pattern")).menu(PATTERN_ITEMS),
    c("FillTransparencyMenu", i(Base::Bucket)).k("T").g(n_!("Transparency")).menu(FILL_TRANSPARENCY_ITEMS),
    c("FillDialog", i(Base::Bucket)).k("F").l(n_!("Fill Options...")).cmd_with("format.options", r#"{"section":"Fill"}"#),
];
/// Shadow keeps DiaCraft's own presets until the reference's 24 tiles are measured; the nine offset ones stand under Outer, and Inner and Perspective are empty.
const SHADOW_ITEMS: &[Ctl] = &[
    c("ShadowNone", i(Base::Shadow).with(Badge::Struck)).g(n_!("No Shadow")).cmd_with("format.shadow", r#"{"preset":"none"}"#),
    heading("ShadowOuterGroup", n_!("Outer")),
    shadow!("ShadowBottomRight", n_!("Offset Bottom Right"), "bottom_right"),
    shadow!("ShadowBottom", n_!("Offset Bottom"), "bottom"),
    shadow!("ShadowBottomLeft", n_!("Offset Bottom Left"), "bottom_left"),
    shadow!("ShadowRight", n_!("Offset Right"), "right"),
    shadow!("ShadowCenter", n_!("Centered"), "center"),
    shadow!("ShadowLeft", n_!("Offset Left"), "left"),
    shadow!("ShadowTopRight", n_!("Offset Top Right"), "top_right"),
    shadow!("ShadowTop", n_!("Offset Top"), "top"),
    shadow!("ShadowTopLeft", n_!("Offset Top Left"), "top_left"),
    heading("ShadowInnerGroup", n_!("Inner")),
    heading("ShadowPerspectiveGroup", n_!("Perspective")),
    c("ShadowOptionsDialog", i(Base::Shadow))
        .k("S")
        .l(n_!("Shadow Options..."))
        .cmd_with("format.options", r#"{"tab":"Effects","section":"Shadow"}"#),
];

// The other five galleries show their "No ..." item, their group names with nothing under them until the reference's tiles are measured, and an options item that opens
// the gallery's section of the Format Shape pane.
const REFLECTION_ITEMS: &[Ctl] = &[
    effect_none!("ReflectionNone", Reflection, n_!("No Reflection"), "format.reflection", r#"{"preset":"none"}"#),
    heading("ReflectionVariationsGroup", n_!("Reflection Variations")),
    c("ReflectionsMoreOptions", i(Base::Reflection))
        .k("R")
        .l(n_!("Reflection Options..."))
        .cmd_with("format.options", r#"{"tab":"Effects","section":"Reflection"}"#),
];
const GLOW_ITEMS: &[Ctl] = &[
    effect_none!("GlowNone", Glow, n_!("No Glow"), "format.glow", r#"{"preset":"none"}"#),
    heading("GlowVariationsGroup", n_!("Glow Variations")),
    c("GlowsMoreOptions", i(Base::Glow)).k("G").l(n_!("Glow Options...")).cmd_with("format.options", r#"{"tab":"Effects","section":"Glow"}"#),
];
const SOFT_EDGE_ITEMS: &[Ctl] = &[
    effect_none!("SoftEdgesNone", SoftEdges, n_!("No Soft Edges"), "format.softEdges", r#"{"preset":"none"}"#),
    heading("SoftEdgeVariationsGroup", n_!("Soft Edge Variations")),
    c("SoftEdgesMoreOptions", i(Base::SoftEdges))
        .k("S")
        .l(n_!("Soft Edges Options..."))
        .cmd_with("format.options", r#"{"tab":"Effects","section":"Soft Edges"}"#),
];
/// A bevel has no preset word: No Bevel is no top and no bottom bevel.
const BEVEL_ITEMS: &[Ctl] = &[
    effect_none!("BevelNone", Bevel, n_!("No Bevel"), "format.bevel", r#"{"top":"none","bottom":"none"}"#),
    c("_3DBevelOptionsDialog", i(Base::Bevel))
        .k("O")
        .l(n_!("3-D Options..."))
        .cmd_with("format.options", r#"{"tab":"Effects","section":"3-D Format"}"#),
];
const ROTATION_3D_ITEMS: &[Ctl] = &[
    effect_none!("RotationNone", Rotation3d, n_!("No Rotation"), "format.rotation3d", r#"{"preset":"none"}"#),
    heading("RotationParallelGroup", n_!("Parallel")),
    heading("RotationPerspectiveGroup", n_!("Perspective")),
    heading("RotationObliqueGroup", n_!("Oblique")),
    c("_3DRotationOptionsDialog", i(Base::Rotation3d))
        .k("R")
        .l(n_!("3-D Rotation Options..."))
        .cmd_with("format.options", r#"{"tab":"Effects","section":"3-D Rotation"}"#),
];
const WEIGHT_ITEMS: &[Ctl] = &[
    weight!("LineWeight025", n_!("1/4 pt"), 0.25),
    weight!("LineWeight050", n_!("1/2 pt"), 0.5),
    weight!("LineWeight075", n_!("3/4 pt"), 0.75),
    weight!("LineWeight100", n_!("1 pt"), 1.0),
    weight!("LineWeight150", n_!("1 1/2 pt"), 1.5),
    weight!("LineWeight225", n_!("2 1/4 pt"), 2.25),
    weight!("LineWeight300", n_!("3 pt"), 3.0),
    weight!("LineWeight450", n_!("4 1/2 pt"), 4.5),
    weight!("LineWeight600", n_!("6 pt"), 6.0),
    // The last row of the Weight and Dashes lists, **More Lines...**: it opens the Format Shape pane on its Line section and writes nothing. The ids are ours.
    c("LineWeightMore", i(Base::PenLine)).k("L").g(n_!("More Lines...")).cmd_with("format.options", r#"{"section":"Line"}"#),
];
pub(crate) const DASH_ITEMS: &[Ctl] = &[
    // i18n: A line with no dashes.
    dash!("LinePattern1", n_!("Solid"), 1),
    dash!("LinePattern2", n_!("Dash"), 2),
    dash!("LinePattern3", n_!("Dot"), 3),
    dash!("LinePattern4", n_!("Dash, dot"), 4),
    dash!("LinePattern5", n_!("Dash, dot, dot"), 5),
    dash!("LinePattern6", n_!("Dash, dash, dot"), 6),
    dash!("LinePattern7", n_!("Long dash, dash"), 7),
    dash!("LinePattern8", n_!("Long dash, dash, dash"), 8),
    dash!("LinePattern9", n_!("Close dash"), 9),
    dash!("LinePattern10", n_!("Close dot"), 10),
    dash!("LinePattern11", n_!("Close dash, dot"), 11),
    dash!("LinePattern12", n_!("Close dash, dot, dot"), 12),
    dash!("LinePattern13", n_!("Close dash, dash, dot"), 13),
    dash!("LinePattern14", n_!("Close long dash, dash"), 14),
    dash!("LinePattern15", n_!("Close long dash, dash, dash"), 15),
    dash!("LinePattern16", n_!("Wide dash"), 16),
    dash!("LinePattern17", n_!("Wide dot"), 17),
    dash!("LinePattern18", n_!("Wide dash, dot"), 18),
    dash!("LinePattern19", n_!("Wide dash, dot, dot"), 19),
    dash!("LinePattern20", n_!("Wide dash, dash, dot"), 20),
    dash!("LinePattern21", n_!("Wide long dash, dash"), 21),
    dash!("LinePattern22", n_!("Wide long dash, dash, dash"), 22),
    dash!("LinePattern23", n_!("Very close dash"), 23),
];
/// All 46 line ends `format.shape` takes (0 to 45).
pub(crate) const BEGIN_ARROW_ITEMS: &[Ctl] = &[
    line_end!(0, begin),
    line_end!(1, begin),
    line_end!(2, begin),
    line_end!(3, begin),
    line_end!(4, begin),
    line_end!(5, begin),
    line_end!(6, begin),
    line_end!(7, begin),
    line_end!(8, begin),
    line_end!(9, begin),
    line_end!(10, begin),
    line_end!(11, begin),
    line_end!(12, begin),
    line_end!(13, begin),
    line_end!(14, begin),
    line_end!(15, begin),
    line_end!(16, begin),
    line_end!(17, begin),
    line_end!(18, begin),
    line_end!(19, begin),
    line_end!(20, begin),
    line_end!(21, begin),
    line_end!(22, begin),
    line_end!(23, begin),
    line_end!(24, begin),
    line_end!(25, begin),
    line_end!(26, begin),
    line_end!(27, begin),
    line_end!(28, begin),
    line_end!(29, begin),
    line_end!(30, begin),
    line_end!(31, begin),
    line_end!(32, begin),
    line_end!(33, begin),
    line_end!(34, begin),
    line_end!(35, begin),
    line_end!(36, begin),
    line_end!(37, begin),
    line_end!(38, begin),
    line_end!(39, begin),
    line_end!(40, begin),
    line_end!(41, begin),
    line_end!(42, begin),
    line_end!(43, begin),
    line_end!(44, begin),
    line_end!(45, begin),
];
/// All 46 line ends `format.shape` takes (0 to 45).
pub(crate) const END_ARROW_ITEMS: &[Ctl] = &[
    line_end!(0, end),
    line_end!(1, end),
    line_end!(2, end),
    line_end!(3, end),
    line_end!(4, end),
    line_end!(5, end),
    line_end!(6, end),
    line_end!(7, end),
    line_end!(8, end),
    line_end!(9, end),
    line_end!(10, end),
    line_end!(11, end),
    line_end!(12, end),
    line_end!(13, end),
    line_end!(14, end),
    line_end!(15, end),
    line_end!(16, end),
    line_end!(17, end),
    line_end!(18, end),
    line_end!(19, end),
    line_end!(20, end),
    line_end!(21, end),
    line_end!(22, end),
    line_end!(23, end),
    line_end!(24, end),
    line_end!(25, end),
    line_end!(26, end),
    line_end!(27, end),
    line_end!(28, end),
    line_end!(29, end),
    line_end!(30, end),
    line_end!(31, end),
    line_end!(32, end),
    line_end!(33, end),
    line_end!(34, end),
    line_end!(35, end),
    line_end!(36, end),
    line_end!(37, end),
    line_end!(38, end),
    line_end!(39, end),
    line_end!(40, end),
    line_end!(41, end),
    line_end!(42, end),
    line_end!(43, end),
    line_end!(44, end),
    line_end!(45, end),
];
/// What follows the thirteen choices of the Arrows menu: a divider, DiaCraft's own lists of single ends, and More Arrows....
const ARROW_TAIL: &[Ctl] = &[
    c("ArrowsDivider", i(Base::PenLine)).separator(),
    c("BeginArrowMenu", i(Base::PenLine).with(Badge::Arrow)).k("B").g(n_!("Begin Arrow")).menu(BEGIN_ARROW_ITEMS),
    c("EndArrowMenu", i(Base::PenLine).with(Badge::Arrow)).k("E").g(n_!("End Arrow")).menu(END_ARROW_ITEMS),
    // DiaCraft's own ends (`line_styles.rs`), after the numbered ones; their ids and captions are ours.
    c("DecorativeBeginMenu", i(Base::PenLine).with(Badge::Arrow)).k("DB").g(n_!("Decorative Begin")).menu(BEGIN_MARKER_ITEMS),
    c("DecorativeEndMenu", i(Base::PenLine).with(Badge::Arrow)).k("DE").g(n_!("Decorative End")).menu(END_MARKER_ITEMS),
    // The Arrows gallery ends in "more arrows" (`ArrowsMore`): the Format Shape pane's Line section holds every end, with their sizes' neighbours.
    c("ArrowsMore", i(Base::PenLine).with(Badge::Arrow)).k("M").g(n_!("More Arrows...")).cmd_with("format.options", r#"{"section":"Line"}"#),
];
/// The Arrows menu: thirteen choices that each set both ends, then [`ARROW_TAIL`].
const ARROW_ITEMS: &[Ctl] = &joined::<{ ARROW_PAIR_ROWS + 6 }>(ARROW_PAIRS, ARROW_TAIL);
/// The Dashes menu: the 23 patterns, then More Lines.... The Format Shape pane's Dash type list is [`DASH_ITEMS`] alone.
const DASH_MENU_ITEMS: &[Ctl] = &joined::<24>(
    DASH_ITEMS,
    &[c("LineDashesMore", i(Base::PenLine)).k("L").g(n_!("More Lines...")).cmd_with("format.options", r#"{"section":"Line"}"#)],
);
pub(super) const LINE_ITEMS: &[Ctl] = &[
    // i18n: How thick a line is.
    c("LineWeightGallery", i(Base::PenLine)).k("W").l(n_!("Weight")).menu(WEIGHT_ITEMS),
    c("LineTransparencyMenu", i(Base::PenLine)).k("T").g(n_!("Transparency")).menu(LINE_TRANSPARENCY_ITEMS),
    c("LinePatternGallery", i(Base::PenLine)).k("D").l(n_!("Dashes")).menu(DASH_MENU_ITEMS),
    // DiaCraft's own dash styles (`line_styles.rs`): their ids and captions are ours.
    c("DecorativeDashMenu", i(Base::PenLine)).k("E").g(n_!("Decorative Dashes")).menu(DASH_STYLE_ITEMS),
    c("LineArrowsGallery", i(Base::PenLine).with(Badge::Arrow)).k("A").l(n_!("Arrows")).menu(ARROW_ITEMS),
    c("LineDialog", i(Base::PenLine)).k("L").l(n_!("Line Options...")).cmd_with("format.options", r#"{"section":"Line"}"#),
];
pub(super) const EFFECT_ITEMS: &[Ctl] = &[
    c("ObjectEffectShadowGallery", i(Base::Shadow)).k("S").g(n_!("Shadow")).menu(SHADOW_ITEMS),
    c("ReflectionGallery", i(Base::Reflection)).k("R").l(n_!("Reflection")).menu(REFLECTION_ITEMS),
    c("ObjectEffectGlowGallery", i(Base::Glow)).k("G").l(n_!("Glow")).menu(GLOW_ITEMS),
    c("ObjectEffectSoftEdgesGallery", i(Base::SoftEdges)).k("E").l(n_!("Soft Edges")).menu(SOFT_EDGE_ITEMS),
    c("BevelShapeGallery", i(Base::Bevel)).k("B").g(n_!("Bevel")).menu(BEVEL_ITEMS),
    c("_3DRotationGallery", i(Base::Rotation3d)).k("D").l(n_!("3-D Rotation")).menu(ROTATION_3D_ITEMS),
];
