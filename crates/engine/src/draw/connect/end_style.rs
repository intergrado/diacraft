//! Which routing style a connector glued to the whole of two shapes has its ends placed for (`docs/commands/connectors.md`, "The sides by routing style").
//!
//! A connector that is routed takes its own routing style and, where that says nothing, the page's. A line nobody routes holds a style to keep a reroute off it (a figure
//! drawn along a line holds `ShapeRouteStyle` 16), which says nothing about where its ends go, so they are placed as the page's connector places them:
//! one rule for a line that is routed and for one that is not. A dimension measures between the places it is glued to: one drawn with right
//! angles goes by where the shapes stand, and any other by no style.

use diacraft_doc::{ShapeRef, SheetRef};

use crate::draw::dimension::is_dimension;
use crate::draw::obstacle::{flags_of, obj_kind};
use crate::draw::read::Reader;
use crate::draw::routable::OBJ_TYPE;
use crate::draw::style::{PathStyle, RouteStyle, path_style, route_style, route_style_of};

/// Whether nobody routes the line at `sheet`: it has no route marker (`User.DiaCraftRoute`) and its `ObjType` does not say routable, so no program lays a route
/// over it.
fn nobody_routes(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    !reader.is_routed(sheet) && !obj_kind(flags_of(reader.number(sheet, OBJ_TYPE))).routable
}

/// Whether the ends of the line at `at` are DiaCraft's to place as its own connectors' are: those of a connector DiaCraft routes, and of a line nobody routes. A connector a
/// file holds that the VSDX application routes keeps to what the file's rules say.
pub(crate) fn placed_as_ours(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    reader.is_routed(&sheet) || nobody_routes(reader, &sheet)
}

/// The routing style that an end glued to the whole of a shape is placed for where the other end is free: that of a right-angle line or a curve that is routed, and `None` for every other line.
pub(crate) fn free_end_style(reader: &Reader<'_>, page: u32, at: &ShapeRef) -> Option<RouteStyle> {
    let sheet = SheetRef::Shape(at.clone());
    let is_square = matches!(path_style(reader, page, &sheet), PathStyle::RightAngle | PathStyle::Curved);
    (is_square && !nobody_routes(reader, &sheet)).then(|| route_style(reader, page, &sheet))
}

/// The routing style the ends of connector `at` of page `page` are placed for: `None` for a dimension whose ends no style places.
pub(crate) fn end_style(reader: &Reader<'_>, page: u32, at: &ShapeRef) -> Option<RouteStyle> {
    let sheet = SheetRef::Shape(at.clone());
    if !nobody_routes(reader, &sheet) {
        return Some(route_style(reader, page, &sheet));
    }
    if is_dimension(reader, at, &sheet) {
        return (path_style(reader, page, &sheet) == PathStyle::RightAngle).then_some(RouteStyle::RightAngle);
    }
    Some(route_style_of(reader.number(&SheetRef::Page(page), "RouteStyle")))
}
