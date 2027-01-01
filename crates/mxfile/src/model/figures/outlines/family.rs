//! What a shape's name says it is (the table): the outline it gets.

use super::{Floor, Mockup, own};
use crate::style::Corners;

/// What a shape's name says it is (the table): the outline it gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::model) enum Family {
    /// No name, `label`, `rectangle`, `rect`, `text` and `table`: the box.
    Box,
    Ellipse,
    DoubleEllipse,
    Rhombus,
    Triangle,
    Hexagon,
    Parallelogram,
    Trapezoid,
    Step,
    Process,
    Note,
    Card,
    /// `cylinder3`, `cylinder2` and `cylinder` with a `size`.
    Cylinder,
    /// `cylinder` with no `size`: the old cylinder, whose lid is a fifth of the height, at most 40 px.
    OldCylinder,
    Document,
    /// `cloud`: six cubic curves.
    Cloud,
    /// `singleArrow`: a shaft and one head.
    SingleArrow,
    /// `doubleArrow`: a shaft and a head at each end.
    DoubleArrow,
    /// `curlyBracket`: an open line with its point at the middle of its left side, never filled.
    CurlyBracket,
    /// `module`: a box with two jetties on its left side.
    Module,
    /// `folder`: a box with a tab on its top.
    Folder,
    /// `cube`: a box seen from its front, its depth to the top left.
    Cube,
    /// `umlFrame`: the line of a box with a filled tab in its top left corner.
    UmlFrame,
    /// `callout`: a box with a tail on its bottom, inside the shape's own box.
    Callout,
    /// `umlLifeline`: a head with a stem down to the foot of the box.
    Lifeline,
    /// The walls, doors and stairs of draw.io's floor plans.
    Floor(Floor),
    /// The anchor and the rounded rectangle of draw.io's form mock-ups.
    Mockup(Mockup),
    Line,
    PartialRect,
    Waypoint,
    Swimlane,
    /// `shape=image`: the outline of a picture, which the images stage makes a `Foreign` shape or a group with a picture member; the box of a placeholder.
    Image,
    /// `shape=stencil(...)`: an inline stencil, which [`stencil`](crate::model::figures::stencil) draws (M-STENCIL); the box when it cannot.
    Stencil,
    /// A shape of the table of draw.io's own that are built from their formulas ([`own`]): its place in the table.
    Own(u8),
    /// Any other name, `mxgraph.*` included: the box as a stand-in (S-R13), counted by its name.
    Stand,
}

impl Family {
    /// The family of a `shape` value (`None` when the style names none, or `none` took it away).
    pub(in crate::model) fn of(name: Option<&str>) -> Family {
        match name {
            None | Some("label" | "rectangle" | "rect" | "text" | "table") => Family::Box,
            Some("ellipse") => Family::Ellipse,
            Some("doubleEllipse") => Family::DoubleEllipse,
            Some("rhombus") => Family::Rhombus,
            Some("triangle") => Family::Triangle,
            Some("hexagon") => Family::Hexagon,
            Some("parallelogram") => Family::Parallelogram,
            Some("trapezoid") => Family::Trapezoid,
            Some("step") => Family::Step,
            Some("process") => Family::Process,
            Some("note") => Family::Note,
            Some("card") => Family::Card,
            Some("cylinder3" | "cylinder2") => Family::Cylinder,
            Some("cylinder") => Family::OldCylinder,
            Some("document") => Family::Document,
            Some("cloud") => Family::Cloud,
            Some("singleArrow") => Family::SingleArrow,
            Some("doubleArrow") => Family::DoubleArrow,
            Some("curlyBracket") => Family::CurlyBracket,
            Some("module") => Family::Module,
            Some("folder") => Family::Folder,
            Some("cube") => Family::Cube,
            Some("umlFrame") => Family::UmlFrame,
            Some("callout") => Family::Callout,
            Some("umlLifeline") => Family::Lifeline,
            Some("line") => Family::Line,
            Some("partialRectangle" | "tableRow") => Family::PartialRect,
            Some("waypoint") => Family::Waypoint,
            Some("swimlane") => Family::Swimlane,
            Some("image") => Family::Image,
            Some(other) if crate::style::keys::stencil_payload(other).is_some() => Family::Stencil,
            Some(other) => own::place(other)
                .map(Family::Own)
                .or_else(|| Floor::of(other).map(Family::Floor))
                .or_else(|| Mockup::of(other).map(Family::Mockup))
                .unwrap_or(Family::Stand),
        }
    }

    /// What kind of corners `rounded=1` rounds (S-R19): `None` for the shapes that have none.
    pub(in crate::model) fn corners(self) -> Option<Corners> {
        match self {
            Family::Own(at) => own::at(at).and_then(|own| own.corners),
            Family::Box | Family::Process | Family::PartialRect | Family::Stand | Family::Image => Some(Corners::Box),
            Family::Mockup(Mockup::Rrect) => Some(Corners::Box),
            Family::Rhombus
            | Family::Triangle
            | Family::Hexagon
            | Family::Parallelogram
            | Family::Trapezoid
            | Family::Step
            | Family::Note
            | Family::Card
            | Family::Document
            | Family::SingleArrow
            | Family::DoubleArrow
            | Family::CurlyBracket => Some(Corners::Polygon),
            // A stencil draws its own corners; draw.io rounds none of them for `rounded=1`. A folder's are rows of its body, since its tab has none, and a callout's are rows
            // too, since the tip of its tail has none, and a lifeline's, which go by the sides of its head, and a lane's, which go by its header.
            Family::Ellipse
            | Family::DoubleEllipse
            | Family::Cylinder
            | Family::OldCylinder
            | Family::Cloud
            | Family::Module
            | Family::Folder
            | Family::Cube
            | Family::UmlFrame
            | Family::Callout
            | Family::Lifeline
            | Family::Swimlane
            | Family::Floor(_)
            | Family::Mockup(Mockup::Anchor)
            | Family::Line
            | Family::Waypoint
            | Family::Stencil => None,
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/mxfile/src/model/figures/outlines/family/tests.rs"]
mod tests;
