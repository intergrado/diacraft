//! What a press of a drawing tool starts: the move of the selected group, the drag of a mark of the Pencil's, or a new stroke.

use diacraft_engine::draw::pen::Tool as PenTool;
use egui::Modifiers;

use super::PointsMode;
use super::marks::ellipse_of;
use crate::app::DiacraftApp;
use crate::edit::drags::gesture::{Enter, Mode, OnClick};
use crate::edit::geom::P;
use crate::edit::scene::Kind;
use crate::edit::{Cx, HIT_REACH};

/// What a press is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Hit {
    Vertex {
        section: u32,
        row: u32,
    },
    /// The control point `point` (from 1) of a row.
    Point {
        section: u32,
        row: u32,
        point: u32,
    },
    Control {
        section: u32,
        row: u32,
    },
    Handle {
        section: u32,
        row: u32,
        handle: super::Handle,
    },
}

impl DiacraftApp {
    /// The drag a press of the drawing tool `tool` starts, and what it does to the selection if it is only a click.
    pub(in crate::edit) fn press_drawing(&mut self, cx: &Cx, p: P, tool: PenTool, mods: Modifiers) -> Option<(Mode, OnClick)> {
        let ctrl = mods.command || mods.ctrl;
        if let Some(pressed) = self.press_on_group(cx, p, tool, ctrl) {
            return Some(pressed);
        }
        let mode = match self.press_on_points(cx, p, tool, ctrl) {
            // A press on the marks of the shape selected: its own drag, or none.
            Some(mode) => mode?,
            None => self.press_with_draw(cx, p, tool),
        };
        Some((mode, OnClick::Nothing))
    }

    /// A press of the Pencil on the group selected, whose members are not marked: the group moves, as with the Pointer Tool, and a click selects the member pressed.
    fn press_on_group(&self, cx: &Cx, p: P, tool: PenTool, copying: bool) -> Option<(Mode, OnClick)> {
        if tool != PenTool::Pencil {
            return None;
        }
        let reach = cx.reach(HIT_REACH);
        let scene = self.ui.edit.scene.as_ref()?;
        let item = self.single().filter(|item| item.kind == Kind::Group && scene.children_of(item.id).next().is_some())?;
        let top = scene.hit(p, reach)?;
        if scene.root_of(item.id) != Some(top.id) || !(item.id == top.id || scene.meets(item, p, reach)) {
            return None;
        }
        let on_click = match self.member_under(p, reach) {
            Enter::OnClick(member) if !copying => OnClick::Select(member),
            _ => OnClick::Nothing,
        };
        Some((Mode::Move { ids: vec![item.id], copy: copying }, on_click))
    }

    /// The press of a drawing tool, first asked whether it is on the marks of the shape selected: **`None`**, it is not and the tool draws as it does; **`Some(None)`**, the press is the
    /// marks' and starts no drag (a greyed mark, the handles of an arc shown); **`Some(Some(mode))`**, the drag it starts.
    fn press_on_points(&mut self, cx: &Cx, p: P, tool: PenTool, ctrl: bool) -> Option<Option<Mode>> {
        if !tool.goes_on() {
            return None;
        }
        if tool == PenTool::Pencil
            && let Some(mode) = self.press_on_link(cx, p)
        {
            return Some(Some(mode));
        }
        if self.points_listing().is_none_or(|l| l.vertex_lock) {
            return None;
        }
        // The end vertex of an open path, and the first vertex of a drawn line, draw on from them (`draw.rs`), unless that vertex is the one selected, or a
        // control point that lies beside them is the nearer mark.
        let hit = self.hit_at(cx, p);
        let selected = self.ui.edit.points.point.is_none() && self.vertex_at(cx, p).is_some_and(|v| self.ui.edit.points.vertex == Some(v));
        let on_point = tool == PenTool::Pencil && matches!(hit, Some((Hit::Point { .. }, _)));
        if !on_point && !selected && self.onto_at(cx, p, tool).is_some() {
            return None;
        }
        let id = *self.ui.edit.selection.first()?;
        match hit {
            Some((hit, _)) if !self.takes_drag(tool, hit, selected) => None,
            Some((_, false)) => Some(None),
            Some((hit, true)) => Some(self.press_on_hit(hit, id, ctrl)),
            None if tool == PenTool::Pencil && ctrl && self.near_outline(cx, id, p) => Some(Some(Mode::Points(PointsMode::Add { id }))),
            None => None,
        }
    }

    /// Whether the drag of the mark `hit` is the tool's: every mark is the Pencil's, the vertex that a click selected (`selected`) is every tool's, and the inner
    /// corners are Line's and Arc's. Else the tool draws from there.
    pub(super) fn takes_drag(&self, tool: PenTool, hit: Hit, selected: bool) -> bool {
        match hit {
            _ if tool == PenTool::Pencil => true,
            Hit::Vertex { section, row } => selected || (tool != PenTool::Freeform && self.is_inner_corner(section, row)),
            _ => false,
        }
    }

    /// Whether the vertex of `row` of `section` is a corner inside its path: on a closed path every vertex, on an open one all but its two ends.
    fn is_inner_corner(&self, section: u32, row: u32) -> bool {
        let found = self.points_listing().and_then(|l| l.sections.iter().find(|s| s.section == section));
        found.is_some_and(|s| s.closed || s.rows.iter().position(|r| r.row == row).is_some_and(|at| at > 0 && at + 1 < s.rows.len()))
    }

    /// The drag a press on a mark that takes it starts, with the mark selected where it can be.
    fn press_on_hit(&mut self, hit: Hit, id: u32, ctrl: bool) -> Option<Mode> {
        let mode = match hit {
            Hit::Vertex { section, row } => {
                self.points_select(Some((section, row)), None);
                PointsMode::Vertex { id, section, row }
            }
            Hit::Point { section, row, point } => {
                self.points_select(Some((section, row)), Some(point));
                PointsMode::Point { id, section, row, point }
            }
            // Ctrl on the mark of an elliptical arc shows its handles, and starts no drag.
            Hit::Control { section, row } if ctrl && self.points_listing().is_some_and(|l| ellipse_of(l, section, row).is_some()) => {
                self.ui.edit.points.ecc = Some((section, row));
                return None;
            }
            Hit::Control { section, row } => PointsMode::Bend { id, section, row },
            Hit::Handle { section, row, handle } => PointsMode::Eccentricity { id, section, row, handle },
        };
        Some(Mode::Points(mode))
    }
}
