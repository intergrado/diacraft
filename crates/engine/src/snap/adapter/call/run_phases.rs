//! The phases of one snap query: its rules, targets, subject, view and answer.

use craft_snap as cs;
use diacraft_doc::Document;
use kurbo::{Point, Rect as KRect};

use super::super::super::{Axis, Glue, Nudge, OwnFrame, Query, SnapPage, Snapped, Subject, Use, alignment_reach};
use super::super::guide_point::own_places;
use super::super::{Built, DocDetail, Kinds, Opts, Part, Rules, axis_of, same_place, settings_of, targets_for};
use super::{Call, lattice, subject_rect, to_frame, to_turned};
use crate::draw::{Reader, unglued_at};

/// The kinds and rules of one snap query, and whether its targets read the page's shapes.
pub(super) struct RunRules {
    kinds: Kinds,
    rules: Rules,
    objects: bool,
}

/// The subject's own frame, the page's targets, the lattices and the moving shapes' own places.
pub(super) struct RunTargets {
    frame: Option<OwnFrame>,
    built: Built,
    lattices: Vec<cs::Lattice>,
    own: Vec<Point>,
}

/// The library's settings for the subject and the subject itself.
pub(super) struct Aligned<'a> {
    settings: cs::Settings,
    subject: cs::Subject<'a>,
}

impl Call<'_> {
    /// The shapes of the page are targets of the Snap switch (and are all off under `InhibitSnap`), and, for the end of a connector, of the Glue switch.
    /// A point being placed is pulled by the options of SnapSettings (snap to handles, vertices, connection points, outlines and crossings), and a connector's end by
    /// those of GlueSettings. A box being placed is pulled by its places and its connection points to the handles and the outlines only (R91 for the three kinds
    /// it passes), and an arrow key, which is no drag, stops at them all.
    pub(super) fn run_rules(&self, query: &Query<'_>, opts: Opts, gluing: bool, snapping: bool) -> RunRules {
        let (page, settings, policy) = (self.page, self.settings, self.policy);
        // A press of an arrow key asks for the guides alone: the ruler's ticks and the grid's lines are worked out beside the library (`press.rs`).
        let steps = opts.part == Part::Steps;
        let shape_snap = snapping && !page.inhibit;
        let placing = shape_snap && query.using == Use::Place;
        let passes = policy.boxes_meet_no_points && placing && opts.nudge.is_none() && matches!(query.subject, Subject::Box(_));
        let kinds = if matches!(query.subject, Subject::Edges(..)) {
            Kinds::default()
        } else {
            Kinds {
                connection_points: (gluing && settings.glue_connection_points) || (placing && !passes && settings.snap_connection_points),
                handles: (gluing && settings.glue_handles) || (placing && settings.snap_handles),
                vertices: (gluing && settings.glue_vertices) || (placing && !passes && settings.snap_vertices),
                outline: (gluing && settings.glue_geometry) || (placing && settings.snap_geometry),
                crossings: settings.intersections && shape_snap && !passes,
            }
        };
        let every = kinds;
        let kinds = match opts.part {
            Part::All => kinds,
            Part::WithoutOutlines => Kinds { outline: false, ..kinds },
            Part::Outlines => Kinds { outline: kinds.outline, ..Kinds::default() },
            Part::Lines | Part::Steps => Kinds::default(),
            Part::Handles(_) => Kinds { handles: kinds.handles, ..Kinds::default() },
        };
        // The dynamic grid and the alignment box are for shapes that are moved, resized or dropped: the corner or the end of one
        // that is drawn or dragged, a point, meets no line of either across the page.
        let point = matches!(query.subject, Subject::Point(_));
        let dynamic = shape_snap && settings.dynamic_grid && !point;
        let alignment = shape_snap && settings.alignment_box && !point;
        let aligning = alignment || dynamic;
        let lines_up = !steps && aligning;
        // A press reads the set of targets a release does, which a window keeps ready, though it pulls to none of its shapes.
        let objects = if steps { aligning || every.any() } else { lines_up || kinds.any() };
        let guides = (snapping && settings.guides && !page.inhibit) || (gluing && settings.glue_guides && !page.inhibit);
        let rules = Rules {
            strength: settings.strength,
            kinds,
            lines_up,
            spacing: !steps && dynamic && matches!(query.subject, Subject::Box(_)),
            size: shape_snap && policy.size_match && lines_up && matches!(query.subject, Subject::Edges(..)),
            angle: false,
            step: false,
            guides,
            guide_points: guides && (!page.points.is_empty() || !page.back_points.is_empty()),
            margins: !steps && dynamic && page.size.0 > 0.0 && page.size.1 > 0.0,
            grid: !steps && snapping && settings.grid,
            ruler: !steps && snapping && settings.ruler,
        };
        RunRules { kinds, rules, objects }
    }

    /// The subject's own frame: told by the caller (the move's or the resize's), and used only where the policy has own sides and the subject has sides (not a point).
    pub(super) fn query_targets(&self, query: &Query<'_>, opts: Opts, setup: &RunRules) -> RunTargets {
        let (doc, page, policy) = (self.doc, self.page, self.policy);
        let frame = self.subject_frame().filter(|_| !matches!(query.subject, Subject::Point(_)));
        let handles = self.settings.snap_handles || self.settings.glue_handles;
        let built = targets_for(doc, page, query.moving, (setup.objects, handles), policy, opts.part != Part::Steps);
        let (k, zoom, scaling) = (page.k, query.zoom, self.extras.scaling.unwrap_or(1.0));
        let lattices: Vec<cs::Lattice> = [
            setup
                .rules
                .grid
                .then(|| lattice(page.grid.drag_grid(Axis::X, k, zoom, scaling), page.grid.drag_grid(Axis::Y, k, zoom, scaling), cs::Kind::Grid))
                .flatten(),
            setup
                .rules
                .ruler
                .then(|| lattice(page.grid.ruler(Axis::X, k, zoom, scaling), page.grid.ruler(Axis::Y, k, zoom, scaling), cs::Kind::Ruler))
                .flatten(),
        ]
        .into_iter()
        .flatten()
        .collect();
        let own: Vec<Point> = match query.subject {
            Subject::Box(_) if opts.part != Part::Outlines => own_places(query.own_points).collect(),
            _ => Vec::new(),
        };
        RunTargets { frame, built, lattices, own }
    }

    /// The shapes that line up with a subject are those within the reach of its box and of the places of the shapes that move with it: the reach grows by
    /// how far those places lie outside the box.
    pub(super) fn aligned_subject<'a>(&self, query: &Query<'_>, opts: Opts, setup: &RunRules, targets: &'a RunTargets) -> Aligned<'a> {
        let region = subject_rect(&query.subject);
        let overhang =
            targets.own.iter().map(|p| (region.x0 - p.x).max(p.x - region.x1).max(region.y0 - p.y).max(p.y - region.y1).max(0.0)).fold(0.0, f64::max);
        let align_reach =
            if self.policy.align_anywhere { None } else { Some(cs::Reach::Document(alignment_reach(&self.settings.strength, query.zoom, overhang))) };
        let settings = same_place::for_press(settings_of(self.policy, &setup.rules, align_reach), opts.nudge);
        let subject = match query.subject {
            Subject::Point(p) => cs::Subject::Point { at: Point::new(p.0, p.1), base: None },
            Subject::Box(r) if opts.nudge.is_some() => {
                let n = opts.nudge.unwrap_or(Nudge { axis: Axis::X, forward: true, tick: 0.0 });
                cs::Subject::Nudge {
                    frame: targets.frame.map_or_else(|| to_frame(&r), to_turned),
                    bounds: targets.frame.map(|_| KRect::new(r.x0, r.y0, r.x1, r.y1)),
                    axis: axis_of(n.axis),
                    forward: n.forward,
                    reach: opts.reach.map_or(cs::NudgeReach::Anywhere, cs::NudgeReach::Within),
                    fallback: n.tick,
                }
            }
            // A box with a frame of its own aligns by its own sides as well as by the box round its paths, which is the rect it is asked by.
            Subject::Box(r) => {
                let sides = |axis: Axis| match opts.part {
                    Part::Handles(asked) if asked != axis => cs::Anchors::NONE,
                    _ => cs::Anchors::ALL,
                };
                cs::Subject::Box {
                    frame: targets.frame.map_or_else(|| to_frame(&r), to_turned),
                    bounds: targets.frame.map(|_| KRect::new(r.x0, r.y0, r.x1, r.y1)),
                    u: sides(Axis::X),
                    v: sides(Axis::Y),
                    own: &targets.own,
                }
            }
            Subject::Edges(r, e) => cs::Subject::Edges {
                frame: targets.frame.map_or_else(|| to_frame(&r), to_turned),
                moving: cs::Edges { u_min: e.left, u_max: e.right, v_min: e.bottom, v_max: e.top },
            },
        };
        Aligned { settings, subject }
    }

    /// The shapes the person sees, for a size match: one counted scan of the objects' bounds against the view (once for this query).
    pub(super) fn view_and_snap(
        &mut self,
        query: &Query<'_>,
        opts: Opts,
        setup: &RunRules,
        targets: &RunTargets,
        gluing: bool,
        aligned: &Aligned<'_>,
    ) -> cs::Snapped {
        let view_index = self
            .extras
            .view
            .filter(|v| setup.rules.size && v.iter().all(|c| c.is_finite()))
            .map(|v| targets.built.targets.in_view(KRect::new(v[0], v[1], v[2], v[3])));
        let q = cs::Query {
            subject: aligned.subject,
            zoom: query.zoom,
            settings: &aligned.settings,
            constraint: opts.constraint,
            rounding: cs::Rounding::None,
            lattices: &targets.lattices,
            view: view_index.as_ref(),
            budget: self.spent.budget(),
        };
        let no_glue = gluing.then_some(&*targets.built.no_glue);
        let mut detail = DocDetail {
            doc: self.doc,
            page: self.page,
            reader: Reader::new(self.doc),
            points: setup.kinds.connection_points,
            outlines: setup.kinds.outlines(),
            spent: &mut self.spent,
            no_glue,
        };
        cs::snap(&targets.built.targets, &q, &mut detail)
    }

    /// Cut: the page holds more shapes than the index reads, or a query met a cap, or a turned target is lined up by its corners because its paths cost more than the page's
    /// budget.
    pub(super) fn mark_cut(&self, setup: &RunRules, targets: &RunTargets, res: &cs::Snapped, out: &mut Snapped) {
        out.truncated = (setup.objects && (self.page.shapes(self.doc).truncated || targets.built.by_corners_for_cost > 0))
            || res.work.truncated
            || self.spent.cut;
    }

    /// A connection point of the moving shapes is pulled to a line guide as an edge or a middle is.
    pub(super) fn pull_guide_points(&mut self, query: &Query<'_>, opts: Opts, targets: &RunTargets, mut out: Snapped) -> Snapped {
        if self.policy.points_to_guides {
            out = self.with_guide_points(query, opts, &targets.own, out);
        }
        out
    }

    /// The lines of the room of the container the shape would join, where the dynamic grid is on (to 3).
    pub(super) fn pull_room_lines(&mut self, query: &Query<'_>, opts: Opts, aligned: &Aligned<'_>, mut out: Snapped) -> Snapped {
        let room_asked = self.policy.room_lines && opts.part != Part::Steps;
        let Some(room) = room_asked.then(|| self.room_for(query)).flatten() else { return out };
        let asked = cs::Query {
            subject: aligned.subject,
            zoom: query.zoom,
            settings: &aligned.settings,
            constraint: opts.constraint,
            rounding: cs::Rounding::None,
            lattices: &[],
            view: None,
            budget: self.spent.budget(),
        };
        out = self.with_room(query, &asked, opts, &room, out);
        out
    }
}

/// An end is glued to no shape whose layers allow no glue and to no Raised Bed, whatever pulled it there (a handle or a vertex of the box): it stays free.
pub(super) fn drop_barred_glue(doc: &Document, page: &SnapPage, targets: &RunTargets, out: &mut Snapped) {
    let Some(shape) = out.glue.map(Glue::shape) else { return };
    let is_bed = || page.shapes(doc).find(shape).is_some_and(|item| unglued_at(&Reader::new(doc), &item.at).is_some());
    if targets.built.no_glue.contains(&shape) || is_bed() {
        out.glue = None;
    }
}

/// A press with no place ahead moves by the tick it was told (the library's fallback), no hit: that is the whole press, whatever the caller does with it.
pub(super) fn nudge_fallback(opts: Opts, res: &cs::Snapped, out: &mut Snapped) {
    if opts.nudge.is_some() && out.hits.is_empty() && res.delta.x.is_finite() && res.delta.y.is_finite() {
        (out.dx, out.dy) = (res.delta.x, res.delta.y);
    }
}
