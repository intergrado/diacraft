//! The words of the pane's lists and tiles, each with the value its command takes: the fill patterns, the cap and compound types and the sizes of the arrowheads of a line, the
//! layouts, origins and directions of a gradient, and the presets of the shadow. A word that a menu of the Home tab has too keeps the menu's context.

use diacraft_i18n::{n_, nc_};

/// The patterns of the fill the pane offers, in order: the number of `FillPattern` and a name in our words (gives only the kind of each).
/// The words are those of the Home tab's Fill menu.
pub(super) const PATTERNS: [(u8, &str); 23] = [
    (2, nc_!("ribbon", "Diagonal lines, rising")),
    (3, nc_!("ribbon.fill", "Grid")),
    (4, nc_!("ribbon", "Diagonal lattice")),
    (5, nc_!("ribbon", "Diagonal lines, falling")),
    (6, nc_!("ribbon", "Horizontal lines")),
    (7, nc_!("ribbon", "Vertical lines")),
    (8, nc_!("ribbon", "Dense speckle")),
    (9, nc_!("ribbon", "Speckle")),
    (10, nc_!("ribbon", "Medium speckle")),
    (11, nc_!("ribbon", "Light speckle")),
    (12, nc_!("ribbon", "Sparse dots")),
    (13, nc_!("ribbon", "Heavy horizontal bars")),
    (14, nc_!("ribbon", "Heavy vertical bars")),
    (15, nc_!("ribbon", "Heavy diagonals, falling")),
    (16, nc_!("ribbon", "Heavy diagonals, rising")),
    (17, nc_!("ribbon", "Small checks")),
    (18, nc_!("ribbon", "Dense lattice")),
    (19, nc_!("ribbon", "Thin horizontal lines")),
    (20, nc_!("ribbon", "Thin vertical lines")),
    (21, nc_!("ribbon", "Thin diagonals, falling")),
    (22, nc_!("ribbon", "Thin diagonals, rising")),
    (23, nc_!("ribbon", "Fine grid")),
    (24, nc_!("ribbon", "Fine lattice")),
];

/// The cap words of `shape.format` and what the pane calls them.
// i18n: A cap type of a line: the shape of its two ends.
pub(super) const CAPS: [(&str, &str); 3] =
    [("round", nc_!("line.cap", "Round")), ("flat", nc_!("line.cap", "Flat")), ("square", nc_!("line.cap", "Square"))];

/// The compound words of `shape.format` and what the pane calls them.
pub(super) const COMPOUNDS: [(&str, &str); 5] = [
    // i18n: A compound type of a line: one line.
    ("single", n_!("Single")),
    // i18n: A compound type of a line: two lines side by side.
    ("double", n_!("Double")),
    // i18n: A compound type of a line: a thick line beside a thin one.
    ("thick_thin", n_!("Thick-thin")),
    // i18n: A compound type of a line: a thin line beside a thick one.
    ("thin_thick", n_!("Thin-thick")),
    ("triple", n_!("Triple (thin, thick, thin)")),
];

/// The size classes of a line end, 0 to 6, and what the pane calls them (very small, small, medium, large, extra large, jumbo, colossal).
pub(super) const ARROW_SIZES: [&str; 7] = [
    // i18n: A size of the arrowhead at an end of a line: the smallest of seven.
    n_!("Very Small"),
    n_!("Small"),
    nc_!("ribbon", "Medium"),
    n_!("Large"),
    n_!("Extra Large"),
    // i18n: A size of the arrowhead at an end of a line: the sixth of seven, larger than Extra Large.
    n_!("Jumbo"),
    // i18n: A size of the arrowhead at an end of a line: the largest of seven.
    n_!("Colossal"),
];

/// The layouts of a gradient and the words `shape.gradient` takes for them.
pub(super) const KINDS: [(&str, &str); 4] = [
    ("linear", n_!("Linear")),
    ("radial", nc_!("ribbon", "Radial")),
    ("rectangular", n_!("Rectangular")),
    // i18n: A layout of a gradient: its colours follow the outline of the shape.
    ("path", n_!("Path")),
];

/// Where a radial gradient starts, and a rectangular one (which has no edge middles).
pub(super) const RADIAL_ORIGINS: [(&str, &str); 7] = [
    ("center", n_!("From the center")),
    ("top_left", n_!("From the top left")),
    ("top_right", n_!("From the top right")),
    ("bottom_left", n_!("From the bottom left")),
    ("bottom_right", n_!("From the bottom right")),
    ("top", n_!("From the top")),
    ("bottom", n_!("From the bottom")),
];

/// The eight directions of a linear gradient and the angle each sets, in degrees clockwise from the right.
pub(super) const DIRECTIONS: [(&str, u16); 8] = [
    (n_!("To the right"), 0),
    (n_!("To the bottom right"), 45),
    (n_!("To the bottom"), 90),
    (n_!("To the bottom left"), 135),
    (n_!("To the left"), 180),
    (n_!("To the top left"), 225),
    (n_!("To the top"), 270),
    (n_!("To the top right"), 315),
];

/// The names of the shadow presets in the order of `SHADOW_PRESETS`.
pub(super) const PRESET_NAMES: [&str; 10] = [
    nc_!("ribbon", "No Shadow"),
    nc_!("ribbon", "Offset Bottom Right"),
    nc_!("ribbon", "Offset Bottom"),
    nc_!("ribbon", "Offset Bottom Left"),
    nc_!("ribbon", "Offset Right"),
    nc_!("ribbon", "Centered"),
    nc_!("ribbon", "Offset Left"),
    nc_!("ribbon", "Offset Top Right"),
    nc_!("ribbon", "Offset Top"),
    nc_!("ribbon", "Offset Top Left"),
];
