//! The drawing tools in the window: Rectangle, Ellipse, Line, Freeform, Arc and Pencil (Home, Tools, Drawing Tools).
//!
//! The rules are `docs/commands/draw.md`, "The drawing tools in the window": a tool is a mode that stays on until the Pointer Tool or
//! Escape, and **one press and release is one `shape.draw`**, one undo step, with nothing sent while the button is down. **The preview is
//! the engine's** (`diacraft_engine::draw::pen::outline`, from the points and settings the release will send). Rectangle, Ellipse, Line and
//! Arc snap the press, and the end unless Shift is held (`land_tool`); Pencil and Freeform read the whole stroke, at most [`MOST_POINTS`].
//! **The ends of a line are glued as it is drawn** (`land_end`, and under Alt only on a point, `point_under`), or held by the guide they come to, and **a
//! path goes on** from the end vertex, or the first vertex too, of the one shape selected that the engine can carry on (`pen::continuable`);
//! a vertex that a click selected is moved by a drag instead (`points.rs`). **The Drawing aids pull an end onto a direction** (`draw/aids.rs`).

pub(in crate::edit) mod aids;

use diacraft_engine::draw::line_kinds;
use diacraft_engine::draw::pen::{self, Settings, Tool as PenTool, Vertices};
use diacraft_engine::snap::hold::EndGuides;
use diacraft_engine::snap::{Target as SnapTarget, Use};
use egui::{Painter, Pos2, Shape, Stroke};
use serde_json::{Value, json};

use crate::answer::id_of;
use crate::app::DiacraftApp;
use crate::edit::drags::gesture::{Gesture, Landing, Mode, Target};
use crate::edit::drags::snapping::Mark;
use crate::edit::geom::{self, P};
use crate::edit::{Cx, HANDLE_REACH, Tool, inch};
use crate::host::prefs_host::{MOST_FREEFORM_PRECISION, MOST_FREEFORM_SMOOTHING};
use crate::window::theme::Tokens;
use crate::window::widgets::filled_polygon::filled_polygon;

/// The least a point of a stroke is from the one before it, in screen points.
const POINT_GAP: f32 = 2.0;

/// How far the curve or the lines may stand from the stroke, in screen points, for every tool but the Freeform, which goes by its slider and has this halfway along it.
const TOLERANCE_POINTS: f64 = 3.0;

/// The most points a stroke keeps: what `shape.draw` takes, less the one the release adds.
pub const MOST_POINTS: usize = pen::MAX_STROKE_POINTS - 1;

/// How near a place is to a guide point, in paper inches, to stand on it.
const ON_POINT: f64 = 1.0e-6;

/// The longest stroke fitted at every frame of the drag; a longer one is painted as it is and fitted when the button comes up.
const PREVIEW_FIT_POINTS: usize = 1_500;

/// The radius of the mark at a vertex, in screen points.
const VERTEX_RADIUS: f32 = 4.0;

/// The vertex of a path a stroke goes on from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::edit) enum Go {
    End,
    Start,
}

/// What a press that goes on from a path carries on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::edit) struct Onto {
    /// The shape whose path goes on.
    pub id: u32,
    /// Where its path ends and began, in paper inches.
    pub vertices: Vertices,
    /// The vertex the stroke begins on.
    pub go: Go,
}

/// What a drag will send: the points, the settings, whether the stroke closes the path, and the connection points the begin and the end are glued to.
struct Plan {
    points: Vec<P>,
    settings: Settings,
    close: bool,
    glue: [Option<Target>; 2],
}

impl Onto {
    /// The vertex the stroke begins on, and the other one, which a stroke let go over closes the path.
    fn begin_and_close(self) -> (P, P) {
        match self.go {
            Go::End => (self.vertices.end, self.vertices.start),
            Go::Start => (self.vertices.start, self.vertices.end),
        }
    }

    /// The two vertices as the marks have them: the filled mark where the stroke begins, the ring at the one that closes.
    fn marked(self) -> Vertices {
        let (end, start) = self.begin_and_close();
        Vertices { end, start }
    }
}

impl DiacraftApp {
    /// The tool the own part of the Drawing Tools split button shows and runs, Home's and Developer's alike (ribbon map R255): the drawing tool used
    /// last in this window, however it was chosen (the menu, its key, the own part, a program), and Rectangle before any. It is the window's, not the drawing's: no cell
    /// holds it and choosing a tool takes no undo step.
    pub fn drawing_tools_tool(&self) -> PenTool {
        self.ui.edit.last_pen.unwrap_or(PenTool::Rectangle)
    }

    /// How near the curve of the Freeform tool stays to the way of the pointer, 0 to 1: the person's setting, or this window's own for a window with no settings.
    pub fn freeform_precision(&self) -> f64 {
        self.prefs()
            .map_or(self.ui.no_profile.freeform_precision, |profile| profile.get().interface.freeform_precision / f64::from(MOST_FREEFORM_PRECISION))
    }

    /// How much a Freeform stroke is smoothed, 0 to 1: the person's setting, or this window's own for a window with no settings.
    pub fn freeform_smoothing(&self) -> f64 {
        self.prefs()
            .map_or(self.ui.no_profile.freeform_smoothing, |profile| profile.get().interface.freeform_smoothing / f64::from(MOST_FREEFORM_SMOOTHING))
    }

    /// The one selected shape a stroke with `tool` goes on from when it is pressed at `p`: its path is open and the press is on its end vertex, or on its first vertex too (the end wins
    /// when both are in reach).
    pub(in crate::edit) fn onto_at(&self, cx: &Cx, p: P, tool: PenTool) -> Option<Onto> {
        if !tool.goes_on() || self.ui.edit.selection_page != Some(cx.page) {
            return None;
        }
        let [id] = self.ui.edit.selection.as_slice() else { return None };
        let doc = self.session.document()?;
        let vertices = pen::continuable(doc, cx.page, *id)?;
        let reach = cx.reach(HANDLE_REACH);
        if geom::distance(vertices.end, p) <= reach {
            return Some(Onto { id: *id, vertices, go: Go::End });
        }
        let first = geom::distance(vertices.start, p) <= reach;
        first.then_some(Onto { id: *id, vertices, go: Go::Start })
    }

    /// The press of a drawing tool: the stroke begins here, or on the vertex of the path it goes on from.
    pub(in crate::edit) fn press_with_draw(&self, cx: &Cx, p: P, tool: PenTool) -> Mode {
        let onto = self.onto_at(cx, p, tool);
        let first = onto.map_or(p, |o| o.begin_and_close().0);
        Mode::Draw { tool, stroke: vec![first], onto }
    }

    /// The pointer moved with a drawing tool down: the places it went through since the last frame, and where it is now, join the stroke.
    pub(in crate::edit) fn draw_follow(&mut self, cx: &Cx, now: P) {
        let trail = std::mem::take(&mut self.ui.edit.trail);
        let gap = cx.reach(POINT_GAP);
        let Some(Mode::Draw { tool, stroke, .. }) = self.ui.edit.gesture.as_mut().map(|g| &mut g.mode) else { return };
        if reads_the_stroke(*tool) {
            for at in trail {
                geom::push_point(stroke, cx.page_at(at), gap, MOST_POINTS);
            }
            // The pointer ends the stroke where it is: a place a hair from the last is the last place moved.
            let held = stroke.len() > 1 && stroke.last().is_some_and(|last| geom::distance(*last, now) < gap);
            match stroke.last_mut() {
                Some(last) if held => *last = now,
                _ => geom::push_point(stroke, now, 0.0, MOST_POINTS),
            }
        } else {
            stroke.truncate(1);
            stroke.push(now);
        }
    }

    /// Where the drag `g` with a drawing tool lands. The Rectangle, Ellipse, Line and Arc tools read two places: the start where the engine's snap puts one (the vertex a path goes
    /// on from is not moved), and the end too unless Shift holds it to a square, a circle or a step of 45 degrees, which the grid would undo. For every tool that draws a line, an
    /// end that comes to a connection point or to a guide goes onto it instead, and is kept as the glue the release may ask for. One that comes to the end or a corner of
    /// another line goes there and is glued to nothing.
    pub(in crate::edit) fn land_draw(&mut self, cx: &Cx, g: &Gesture, (tool, stroke, onto): (PenTool, &[P], Option<Onto>), out: &mut Landing) {
        let start = stroke.first().copied().unwrap_or(g.origin);
        // Shift does nothing with the Arc and the Freeform.
        let shift = g.shift && !matches!(tool, PenTool::Arc | PenTool::Freeform);
        // The marks of the start come first, and those of the end after them.
        let (mut marks, mut of_end) = (Vec::new(), Vec::new());
        if glues(tool) && onto.is_none() {
            out.start = self.land_on_point(cx, start, true, g.alt, &mut marks);
            if !shift {
                out.end = self.land_on_point(cx, g.now, false, g.alt, &mut of_end);
            }
        }
        if !reads_the_stroke(tool) {
            // A line that is drawn on from its end is no target of that end. An open path with a box is one, as it is of any other place.
            let own = onto.map(|onto| onto.id).filter(|id| self.session.document().is_some_and(|doc| pen::is_drawn_line(doc, cx.page, *id)));
            let first = match point_of(out.start) {
                Some(at) => at,
                None if onto.is_some() => start,
                None if g.alt => start,
                None => self.land_tool(cx, start, (true, own), &mut marks),
            };
            let of_start = marks.len();
            out.held_from = of_start;
            marks.append(&mut of_end);
            let second = match point_of(out.end) {
                Some(at) => at,
                None if shift || g.alt => g.now,
                None => self.land_tool(cx, g.now, (false, own), &mut marks),
            };
            out.pull = self.drawing_pull(cx, (tool, first, g.now, onto), (shift, g.alt), out, marks.get(of_start..).unwrap_or_default());
            // A pulled end is on its direction and not where the grid put it: the marks of where it was go, but for a guide's, which the end stays on and which holds it there.
            if let Some(pull) = out.pull {
                aids::keep_guide_marks(&mut marks, of_start);
                if let Some(Target::Guides { at, .. }) = &mut out.end {
                    *at = pull.end;
                }
            }
            out.on_tangent = glues(tool) && crate::edit::drags::extend::on_tangent(marks.get(of_start..).unwrap_or_default());
            out.corners = Some((first, out.pull.map_or(second, |pull| pull.end)));
        } else if !shift && onto.is_none() {
            out.held_from = marks.len();
            marks.append(&mut of_end);
            // The ends of a stroke go to an extension line when they come to no connection point.
            let ends = (point_of(out.start).unwrap_or(start), point_of(out.end).unwrap_or(g.now));
            let landed = self.extend_stroke(cx, g, ends, &mut marks);
            (out.corners, out.on_tangent) = (landed.map(|(ends, _)| ends), landed.is_some_and(|(_, on)| on));
        }
        out.marks = marks;
        out.snap = false;
    }

    /// The connection point, the vertex or the edge of a shape the place `p` comes to, or the guide it is held by, as a connector's end is (`land_end`: none with Glue off, none while the page is
    /// not ready to snap, and with Alt held only one of a shape that the place is on), or the vertex of another line, where it is free. `press` says that `p` is where the drag began. `marks`
    /// takes what the snap shows for it.
    fn land_on_point(&mut self, cx: &Cx, p: P, press: bool, alt: bool, marks: &mut Vec<Mark>) -> Option<Target> {
        let mut found = Vec::new();
        let end = self.land_end(cx, Target::Free(p), &[], alt, &mut found, &mut true);
        let ties = match end {
            Target::Point { .. } | Target::Along { .. } => true,
            // A guide point is a place itself. One that is stronger goes before it, as a vertex is and an outline or the path of a line is not, unless it stands on the point.
            Target::Guides { by: EndGuides::Point(_), at } => {
                !self.comes_to_a_place(cx, p, press, |target, place| target != SnapTarget::Outline && geom::distance(place, at) > ON_POINT)
            }
            // A place the tool snaps to in its own right, a vertex or a crossing, goes before a guide, as a place goes before a line in every snap.
            Target::Guides { .. } => !self.comes_to_a_place(cx, p, press, |_, _| true),
            Target::Free(at) => {
                self.on_vertex_of_a_line(cx, &found)
                    && !self.comes_to_a_place(cx, p, press, |target, place| {
                        target == SnapTarget::ConnectionPoint || (target == SnapTarget::Vertex && geom::distance(place, p) <= geom::distance(at, p))
                    })
            }
            Target::Shape(_) => false,
        };
        if ties {
            marks.append(&mut found);
        }
        ties.then_some(end)
    }

    /// Whether the end that `marks` show was put on the vertex of another line. The Line tool goes there in its own right, as to a vertex of any shape ([`DiacraftApp::land_tool`]).
    fn on_vertex_of_a_line(&self, cx: &Cx, marks: &[Mark]) -> bool {
        let is_line = |id: u32| self.session.document().is_some_and(|doc| line_kinds(doc, cx.page, &[id]) != (false, false));
        let is_vertex = |mark: &Mark| matches!(mark, Mark::Place { target: SnapTarget::Vertex, shape: Some(id), hit: true, .. } if is_line(*id));
        self.ui.edit.tool != Tool::Draw(PenTool::Line) && marks.iter().any(is_vertex)
    }

    /// Whether a drawing tool's place `p` is pulled to a place, not to a line or a guide point, and to one that `counts`, told what it is and where.
    fn comes_to_a_place(&mut self, cx: &Cx, p: P, press: bool, counts: impl Fn(SnapTarget, P) -> bool) -> bool {
        let hovered = self.ui.edit.extend.for_tool(press);
        self.snap_place(cx, p, Use::Place, &[], hovered).is_some_and(|snapped| {
            snapped
                .marks
                .iter()
                .any(|mark| matches!(mark, Mark::Place { target, at, hit: true, .. } if *target != SnapTarget::Guide && counts(*target, *at)))
        })
    }

    /// The connection point the release of the drag `g` with a drawing tool would glue the end it drags to, as the preview lights it.
    pub(in crate::edit) fn draw_end_glue(&self, cx: &Cx, g: &Gesture) -> Option<Target> {
        self.plan_of(cx, g, false).and_then(|plan| plan.glue[1])
    }

    /// What the drag in progress will send, from the stroke, the landing, the keys and the zoom; `release` when the button has come up.
    fn plan_of(&self, cx: &Cx, g: &Gesture, release: bool) -> Option<Plan> {
        let Mode::Draw { tool, stroke, onto } = &g.mode else { return None };
        let reach = cx.reach(HANDLE_REACH);
        let points: Vec<P> = if reads_the_stroke(*tool) {
            stroke.clone()
        } else {
            // The two ends of the drag: the start and the end as the snap landed them, or as the pointer made them while the page is not ready.
            let (first, second) = g.landing.corners.filter(|_| g.landing.worked_out()).unwrap_or((g.origin, g.now));
            vec![onto.map_or(first, |o| o.begin_and_close().0), second]
        };
        let (first, last) = (points.first().copied()?, points.last().copied()?);
        // A stroke let go over the other vertex of the path closes it: the vertex of the path it goes on from, or the start of a stroke that has gone out and come back.
        let went = stroke.windows(2).map(|w| geom::distance(w[0], w[1])).sum::<f64>();
        let close = match onto {
            Some(o) => geom::distance(last, o.begin_and_close().1) <= reach,
            None => matches!(tool, PenTool::Pencil | PenTool::Freeform) && went > 3.0 * reach && geom::distance(last, first) <= reach,
        };
        // The slider is the Freeform's alone: the Pencil judges its tremble and a stroke that ends where it began as it always did.
        let tolerance_points = match tool {
            PenTool::Freeform => freeform_tolerance_points(precision_step(self.freeform_precision())),
            _ => TOLERANCE_POINTS,
        };
        let tolerance = (tolerance_points / cx.view.scale()).clamp(0.002, 0.5);
        let settings = Settings { shift: g.shift, tolerance, smoothing: self.freeform_smoothing() };
        let mut plan = Plan { points, settings, close, glue: [None, None] };
        let landed = [g.landing.start, g.landing.end];
        // A stroke too long to fit at every frame is asked whether it is a line only when the button comes up.
        let asked = release || !reads_the_stroke(*tool) || plan.points.len() <= PREVIEW_FIT_POINTS;
        // The ends of a stroke that came to an extension line (`extend_stroke`).
        let lined = g.landing.corners.filter(|_| reads_the_stroke(*tool));
        if onto.is_none() && !close && (lined.is_some() || landed.iter().any(Option::is_some)) && asked {
            let mut tied = plan.points.clone();
            if let (Some(at), Some(first)) = (point_of(landed[0]).or(lined.map(|ends| ends.0)), tied.first_mut()) {
                *first = at;
            }
            if let (Some(at), Some(last)) = (point_of(landed[1]).or(lined.map(|ends| ends.1)), tied.last_mut()) {
                *last = at;
            }
            // Only a line has ends to glue: a stroke of two or more segments is drawn as the pointer made it.
            if pen::draws_a_line(*tool, &tied, &plan.settings) {
                (plan.points, plan.glue) = (tied, landed.map(|end| end.filter(|to| !matches!(to, Target::Free(_)))));
            }
        }
        Some(plan)
    }

    /// The button came up on a drawing tool's press: one `shape.draw`, and the shape it drew is selected. A press and release that did not move draws nothing.
    pub(in crate::edit) fn finish_draw(&mut self, cx: &Cx, gesture: &Gesture) {
        let Mode::Draw { tool, onto, .. } = &gesture.mode else { return };
        let Some(plan) = self.plan_of(cx, gesture, true) else { return };
        let points: Vec<Value> = plan.points.iter().map(|p| json!([inch(p.0), inch(p.1)])).collect();
        let mut params = json!({
            "page": cx.page,
            "tool": tool.name(),
            "points": points,
            "shift": plan.settings.shift,
            "tolerance": plan.settings.tolerance,
            "smoothing": plan.settings.smoothing,
        });
        if let Some(map) = params.as_object_mut() {
            if let Some(onto) = onto {
                map.insert("continue".to_owned(), json!(onto.id));
                if onto.go == Go::Start {
                    map.insert("vertex".to_owned(), json!("start"));
                }
            }
            if plan.close {
                map.insert("close".to_owned(), json!(true));
            }
            for (key, end) in ["begin", "end"].into_iter().zip(plan.glue) {
                if let Some(end) = end {
                    map.insert(key.to_owned(), end.param());
                }
            }
        }
        if let Some(answer) = self.run_edit("shape.draw", &params)
            && let Some(id) = id_of(&answer, "id")
        {
            self.select(&[id]);
            self.keep_preview(cx.page, &[id]);
        }
    }

    /// The window state's `drawing`: the tool, the stroke and the ends a release would glue while a drag with a drawing tool is on (`null` otherwise). For tests and agents.
    pub(crate) fn drawing_state(&self) -> Value {
        let Some(g) = self.ui.edit.gesture.as_ref().filter(|g| g.active) else { return Value::Null };
        let Mode::Draw { tool, stroke, onto } = &g.mode else { return Value::Null };
        let cx = self.ui.page.and_then(|page| self.cx_of(page));
        let plan = cx.and_then(|cx| self.plan_of(&cx, g, false));
        let closing = plan.as_ref().is_some_and(|plan| plan.close);
        let [begin, end] = plan.map_or([None, None], |plan| plan.glue).map(|end| end.map_or(Value::Null, Target::param));
        let vertex = onto.map(|o| if o.go == Go::Start { "start" } else { "end" });
        // The direction the Drawing aids hold the end on, in degrees.
        let aid = g.landing.pull.map(|pull| pull.degrees);
        let glued = json!({"begin": begin, "end": end});
        json!({"tool": tool.name(), "points": stroke.len(), "continuing": onto.map(|o| o.id), "vertex": vertex, "closing": closing, "glued": glued, "aid": aid})
    }

    /// Paints what the drag with a drawing tool would make: the outline the engine says (filled lightly when it closes), the snap's marks, and the vertex it is carried on from.
    pub(in crate::edit) fn paint_draw(&self, painter: &Painter, t: &Tokens, cx: &Cx, gesture: &Gesture) {
        if !gesture.active {
            return;
        }
        let Mode::Draw { tool, stroke, onto } = &gesture.mode else { return };
        let Some(plan) = self.plan_of(cx, gesture, false) else { return };
        // The engine's outline; a stroke too long to fit at every frame is shown as the pointer made it.
        let outline =
            if reads_the_stroke(*tool) && plan.points.len() > PREVIEW_FIT_POINTS { None } else { pen::outline(*tool, &plan.points, &plan.settings) };
        let (points, closed): (Vec<P>, bool) = match outline {
            Some(o) => (o.points, o.closed),
            None => (stroke.clone(), false),
        };
        let line: Vec<Pos2> = points.iter().map(|p| cx.screen_at(*p)).collect();
        if closed && line.len() >= 3 {
            painter.add(filled_polygon(&line, t.edit_fill));
        }
        if line.len() >= 2 {
            // The line being drawn is red while a tangent holds its end.
            let colour = if gesture.landing.on_tangent { t.compare_removed } else { t.edit_line };
            painter.add(Shape::line(line, Stroke::new(1.75, colour)));
        }
        crate::edit::overlay::paint::paint_marks(painter, t, cx, &gesture.landing.marks);
        if let Some(pull) = gesture.landing.pull {
            aids::paint_pull(painter, t, cx, pull);
        }
        for at in plan.glue.into_iter().filter_map(point_of) {
            crate::edit::overlay::paint::paint_lit_point(painter, t, cx.screen_at(at));
        }
        if let Some(onto) = onto {
            paint_vertices(painter, t, cx, onto.marked(), plan.close, (true, true));
        }
    }

    /// The vertices of the one selected shape while a tool that goes on from a path is on and no stroke is down: they say where a press goes on, as the reference app's "each segment's
    /// end shows a vertex".
    pub(in crate::edit) fn paint_selected_vertices(&self, painter: &Painter, t: &Tokens, cx: &Cx) {
        let Tool::Draw(tool) = self.ui.edit.tool else { return };
        if !tool.goes_on() || self.ui.edit.gesture.is_some() || self.ui.edit.selection_page != Some(cx.page) {
            return;
        }
        let [id] = self.ui.edit.selection.as_slice() else { return };
        let Some(doc) = self.session.document() else { return };
        if let Some(v) = pen::continuable(doc, cx.page, *id) {
            // The vertex selected is moved by a drag, not drawn on from, so its mark is left to show as selected.
            let selected = self.points_selected_at();
            let free = |at: P| selected.is_none_or(|s| geom::distance(s, at) > 1.0e-6);
            paint_vertices(painter, t, cx, v, false, (free(v.end), free(v.start)));
        }
    }

    /// `draw.closeShape` (Draw, Create, Close Shape): the open path of each shape selected is closed with a straight segment and takes the fill (`shape.close`; one undo step for all).
    pub(crate) fn close_selected_shapes(&mut self) -> diacraft_engine::Result<()> {
        let (page, ids) = self.selection_target("draw.closeShape")?;
        let steps: Vec<Value> = ids.iter().map(|id| json!({"command": "shape.close", "params": {"id": id, "page": page}})).collect();
        let before = self.session.revision();
        self.execute("command.batch", &json!({"commands": steps, "label": "Close shape"}))?;
        if self.session.revision() != before {
            self.keep_preview(page, &ids);
        }
        Ok(())
    }
}

/// The two ends of an open path: a filled mark at the end the next stroke goes on from, and a ring at the start, lit while a stroke would close the path. `shown` says which of
/// the two, the end and the start, are painted.
fn paint_vertices(painter: &Painter, t: &Tokens, cx: &Cx, v: Vertices, closing: bool, (end_shown, start_shown): (bool, bool)) {
    let (end, start) = (cx.screen_at(v.end), cx.screen_at(v.start));
    if end_shown {
        painter.circle(end, VERTEX_RADIUS, t.edit_line, Stroke::new(1.5, t.handle_fill));
    }
    if start_shown {
        let (fill, ring) = if closing { (t.glue_halo, t.glue_on) } else { (t.handle_fill, t.edit_line) };
        painter.circle(start, VERTEX_RADIUS + 0.5, fill, Stroke::new(1.5, ring));
    }
}

/// How far the curve of a Freeform stroke may stand from the pointer's way at a slider step from 0 (Tight) to 10 (Loose), in screen points: 3 points times
/// 2^((step - 5) * 0.4), which is 0.75 at 0, 3 at 5 and 12 at 10.
fn freeform_tolerance_points(step: u8) -> f64 {
    TOLERANCE_POINTS * 2.0_f64.powf((f64::from(step) - 5.0) * 0.4)
}

/// The whole Freeform precision step from 0 to 10 nearest `precision`, a fraction from 0 to 1.
fn precision_step(precision: f64) -> u8 {
    let step = precision * f64::from(MOST_FREEFORM_PRECISION);
    (0..MOST_FREEFORM_PRECISION).find(|&n| step < f64::from(n) + 0.5).unwrap_or(MOST_FREEFORM_PRECISION)
}

/// The tool a window command names (`tool.rectangle` and the others), if it names one.
pub(crate) fn tool_of_command(id: &str) -> Option<PenTool> {
    PenTool::from_name(id.strip_prefix("tool.")?)
}

/// Whether the tool reads the whole stroke the pointer made, and not only the press and the pointer.
fn reads_the_stroke(tool: PenTool) -> bool {
    matches!(tool, PenTool::Freeform | PenTool::Pencil)
}

/// Whether the tool draws a shape whose ends may be glued as it is drawn: every one but the two that draw closed shapes.
fn glues(tool: PenTool) -> bool {
    !matches!(tool, PenTool::Rectangle | PenTool::Ellipse)
}

/// The place of the connection point, on the edge, on the guide or on the vertex of another line that an end has come to, if it has come to one.
fn point_of(end: Option<Target>) -> Option<P> {
    match end {
        Some(Target::Point { at, .. } | Target::Along { at, .. } | Target::Guides { at, .. } | Target::Free(at)) => Some(at),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/drawing/draw/tests.rs"]
mod tests;
