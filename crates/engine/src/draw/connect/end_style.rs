//! Which path a connector glued to the whole of two shapes has its ends placed for (`docs/commands/connectors.md`, "On a slant or side by side").
//!
//! A connector that is routed takes its own routing style and, where that says nothing, the page's. A line nobody routes holds a style to keep a reroute off it (a figure
//! drawn along a line holds `ShapeRouteStyle` 16), which says nothing about where its ends go, so they are placed as the page's connector places them:
//! one rule for a line that is routed and for one that is not. A dimension keeps its own, for it measures between the places it is
//! glued to.

use diacraft_doc::{ShapeRef, SheetRef};

use crate::draw::dimension::is_dimension;
use crate::draw::obstacle::{flags_of, obj_kind};
use crate::draw::read::Reader;
use crate::draw::routable::OBJ_TYPE;
use crate::draw::style::{PathStyle, path_style, style_of};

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

/// The path the ends of connector `at` of page `page` are placed for.
pub(crate) fn end_style(reader: &Reader<'_>, page: u32, at: &ShapeRef) -> PathStyle {
    let sheet = SheetRef::Shape(at.clone());
    if nobody_routes(reader, &sheet) && !is_dimension(reader, at, &sheet) {
        let page = SheetRef::Page(page);
        return style_of(reader.number(&page, "RouteStyle"), reader.number(&page, "LineRouteExt"));
    }
    path_style(reader, page, &sheet)
}
