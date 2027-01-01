//! What the caller works out for a save, since this crate reads the cells of the model as they are: the types of the answers in [`WriteOptions`](super::WriteOptions).

mod default_width;
mod line_spacings;

pub use self::default_width::default_line_width_is_said;
pub use self::line_spacings::LineSpacings;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// One of the page's four directions, clockwise from up, as the standard glue points are numbered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteWay {
    Up,
    Right,
    Down,
    Left,
}

/// What one end of a connector stands on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RouteEnd {
    /// Nothing: the end is where the route ends.
    Free,
    /// A glue point of a shape.
    Glued(GluedEnd),
}

/// The glue point an end of a connector stands on, in inches on the paper, from the page's lower left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GluedEnd {
    /// The place of the point.
    pub at: (f64, f64),
    /// The way another program leaves the shape there when the connector names one of the shape's four standard points, or the shape alone: by the nearest side of the shape's box on the page.
    /// `None` when it is not known, or the point is none of them.
    pub standard_way: Option<RouteWay>,
    /// The way when the connector names a point of the shape's own: the `draw:escape-direction` of a `draw:glue-point`, and the nearest side's for a point that says none or that the geometry
    /// lists, whatever leaving direction it lists.
    pub own_way: Option<RouteWay>,
    /// The box, square to the page, of all the shape paints: its left, bottom, right and top.
    pub painted: [f64; 4],
    /// The room the route keeps beside that, and above and below it ([`LineSpacings::of_connector`]).
    pub room: (f64, f64),
}

/// What the copy of a shape holds for the markup alone: the look that a style sheet of the drawing gives the shape by a link the file keeps. The markup says it for other programs, and DiaCraft's data
/// says that the shape holds none of it, so that the shape read again takes it from the style sheet.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StyleLook {
    /// The cells of the sheet.
    pub cells: Vec<diacraft_doc::CellName>,
    /// The cells of the sheet that the shape holds as the word for the theme's value, as it holds them: the copy holds what each shows.
    pub themed: Vec<(diacraft_doc::CellName, diacraft_doc::Cell)>,
    /// The shape follows no such style sheet: the copy holds more in the rows of its text alone.
    pub words_alone: bool,
    /// The sections of the text's rows as the shape holds them, where the copy holds more; `None` where it holds the same.
    pub text: Option<Vec<Arc<diacraft_doc::Section>>>,
}

/// The figures and words groups draw themselves, by the `ID` of the page and of the group ([`WriteOptions::group_figures`](super::WriteOptions::group_figures)).
pub type GroupFigures = Arc<HashMap<(u32, u32), Arc<diacraft_doc::Shape>>>;

/// The shapes whose text is hidden, by the `ID` of the page and of the shape ([`WriteOptions::hidden_text`](super::WriteOptions::hidden_text)).
pub type HiddenText = Arc<HashSet<(u32, u32)>>;

/// The `Geometry` sections that shapes leave to their masters and hold in the drawing written, by the `ID` of the page and of the shape and the number of the section
/// ([`WriteOptions::left_sections`](super::WriteOptions::left_sections)).
pub type LeftSections = Arc<HashSet<(u32, u32, Option<u32>)>>;

/// The shapes of background pages as new elements are made of them, by the `ID` of the page and of the shape ([`WriteOptions::of_copies`](super::WriteOptions::of_copies)).
pub type OfCopies = Arc<HashMap<(u32, u32), Arc<diacraft_doc::Shape>>>;

/// The standard glue ids of the four first rows of a group, by the `ID` of the page and of the group ([`WriteOptions::group_sides`](super::WriteOptions::group_sides)).
pub type GroupSides = Arc<HashMap<(u32, u32), [u32; 4]>>;

/// The faces of the texts that name none themselves, by the `ID` of the page and of the shape ([`WriteOptions::text_faces`](super::WriteOptions::text_faces)).
pub type TextFaces = Arc<HashMap<(u32, u32), Arc<str>>>;

/// What the two ends of a connector stand on, its start first, by the `ID` of the page and of the connector ([`WriteOptions::route_ends`](super::WriteOptions::route_ends)).
pub type RouteEnds = Arc<HashMap<(u32, u32), [RouteEnd; 2]>>;

/// What the copies of shapes hold for the markup alone, by the `ID` of the page and of the shape ([`WriteOptions::style_looks`](super::WriteOptions::style_looks)).
pub type StyleLooks = Arc<HashMap<(u32, u32), StyleLook>>;
