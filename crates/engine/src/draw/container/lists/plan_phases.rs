//! The phases of planning a layout: its mirror, phase boxes, lane length and spans, and the writes of the lanes, phases and frame.

use diacraft_doc::{CellAddr, RowKey};

use super::super::outline::phase_line::draws_old_line;
use super::super::page::Page;
use super::super::settings::length_cell;
use super::carried::{Shifted, carried};
use super::corner::{Corner, draw_corner};
use super::phase_spans::{Change, Span, place, stood};
use super::{
    Anchor, Dir, EPS, MAX_LIST_MEMBERS, MIN_INCHES, Plan, Screen, Structure, Trigger, Write, band_beside, direction, first_start, outline_of,
    own_role, right_to_left, screen_of, title_room, too_many, turned, with_strip, write_for, write_for_list,
};
use crate::draw::Problem;
use crate::stencil::container::BAND_ROW;

/// The layout in progress: its inputs, the boxes read, and what it plans to write.
pub(super) struct PlanLayout<'a, 'b> {
    page: &'a Page<'b>,
    s: &'a Structure,
    trigger: Trigger,
    dir: Dir,
    mirror: bool,
    least: f64,
    l: f64,
    t: f64,
    len: f64,
    old: Vec<(u32, Screen)>,
    list_now: Option<Screen>,
    phases: Vec<(u32, Screen)>,
    /// Where each phase lies along the lanes, once they are placed.
    spans: Vec<Span>,
    /// Where each phase lay before the edit and how far it moved, where what stands in it goes with it.
    stood: Vec<Span>,
    shifts: Vec<f64>,
    moves: Vec<(u32, (f64, f64))>,
    writes: Vec<Write>,
}

fn seen(mirror: bool, b: Screen) -> Screen {
    if mirror { b.mirrored() } else { b }
}

/// How far the phase with the box `b` goes along the lanes, which lie `lanes`.
fn span_of(b: Screen, lanes: Dir) -> Span {
    match lanes {
        Dir::Down => Span { near: b.l, far: b.r },
        Dir::Across => Span { near: b.t, far: b.b },
    }
}

/// Mirrors the structure when it runs from right to left, and reads its lanes and the box the layout starts from.
pub(super) fn place_mirror<'a, 'b>(
    page: &'a Page<'b>,
    s: &'a Structure,
    trigger: Trigger,
    dir: Dir,
    k: f64,
    anchor: Anchor,
) -> Result<Option<PlanLayout<'a, 'b>>, Problem> {
    // A structure that runs from right to left is laid out in a mirror: every box read is seen through it, the layout runs left to right, and every box written is seen through it again.
    let mirror = right_to_left(page, s, dir)?;
    let ids = page.list_members_of(s.lanes)?;
    if ids.is_empty() {
        return Ok(None);
    }
    if ids.len() > MAX_LIST_MEMBERS {
        return Err(too_many(s.lanes, ids.len()));
    }
    let least = MIN_INCHES * k;
    let mut old: Vec<(u32, Screen)> = Vec::with_capacity(ids.len());
    for id in &ids {
        page.work.charge(2)?;
        let Some(b) = screen_of(page, *id)? else { return Ok(None) };
        if turned(page, *id) {
            return Ok(None);
        }
        old.push((*id, seen(mirror, b)));
    }
    let list_now = screen_of(page, s.lanes)?.map(|b| seen(mirror, b));
    let all = old.iter().skip(1).fold(old.first().map_or(Screen { l: 0.0, t: 0.0, r: 0.0, b: 0.0 }, |(_, b)| *b), |a, (_, b)| a.union(*b));
    let (l, t) = match (anchor, list_now) {
        (Anchor::List, Some(b)) => (b.l, b.t),
        (Anchor::Lanes, Some(b)) => (all.l.min(b.l), all.t.min(b.t)),
        (_, None) => (all.l, all.t),
    };
    Ok(Some(PlanLayout {
        page,
        s,
        trigger,
        dir,
        mirror,
        least,
        l,
        t,
        len: 0.0,
        old,
        list_now,
        phases: Vec::new(),
        spans: Vec::new(),
        stood: Vec::new(),
        shifts: Vec::new(),
        moves: Vec::new(),
        writes: Vec::new(),
    }))
}

/// Reads the boxes of the phases, when there are any.
pub(super) fn place_phases(layout: &mut PlanLayout<'_, '_>) -> Result<bool, Problem> {
    // The phases, when there are some: their boxes and where the length takes up the difference.
    let (page, s, mirror) = (layout.page, layout.s, layout.mirror);
    let phase_ids = match s.phases {
        Some(list) if direction(page, list)?.is_some() => page.list_members_of(list)?,
        _ => Vec::new(),
    };
    if phase_ids.len() > MAX_LIST_MEMBERS {
        return Err(too_many(s.phases.unwrap_or(0), phase_ids.len()));
    }
    let mut phases: Vec<(u32, Screen)> = Vec::with_capacity(phase_ids.len());
    for id in &phase_ids {
        page.work.charge(2)?;
        let Some(b) = screen_of(page, *id)? else { return Ok(false) };
        phases.push((*id, seen(mirror, b)));
    }
    layout.phases = phases;
    Ok(true)
}

/// Works out how long the lanes are.
pub(super) fn lane_length(layout: &mut PlanLayout<'_, '_>) {
    // How long the lanes are.
    let (dir, least, trigger) = (layout.dir, layout.least, layout.trigger);
    let longest = layout.old.iter().map(|(_, b)| b.cross(dir)).fold(0.0_f64, f64::max).max(least);
    layout.len = match trigger {
        Trigger::Length(x) => x.max(least),
        _ => longest,
    };
}

/// Places the phases along the lanes ([`place`]) and takes the length of the lanes from where the last one ends. What stands in a phase that moved is to go with it, but for phases that are only
/// put back ([`Trigger::Moved`]).
pub(super) fn span_phases(layout: &mut PlanLayout<'_, '_>) -> Result<(), Problem> {
    if layout.phases.is_empty() {
        return Ok(());
    }
    let (dir, least, trigger) = (layout.dir, layout.least, layout.trigger);
    // Where the lanes begin, along them.
    let edge = match dir {
        Dir::Down => layout.l,
        Dir::Across => layout.t,
    };
    let end = edge + layout.len;
    let mut old: Vec<Span> = layout.phases.iter().map(|(_, b)| span_of(*b, dir)).collect();
    let sized = |id: u32| layout.phases.iter().position(|(phase, _)| *phase == id);
    let change = match trigger {
        Trigger::Phase { id, .. } => sized(id).map_or(Change::Keep, Change::Sized),
        Trigger::Order | Trigger::Moved => Change::Order,
        Trigger::Lanes | Trigger::Length(_) => Change::Keep,
    };
    let titles = title_room(layout.page, layout.s, dir, layout.mirror)?;
    // The line behind the first phase, as it was before the edit: the phase begins where the titles end, but no nearer to its line than the least.
    let line = match (old.first(), old.get(1)) {
        (Some(_), Some(second)) if change == Change::Sized(0) => second.near,
        (Some(first), Some(_)) => first.far,
        _ => end,
    };
    let start = edge + if change == Change::Order { titles } else { first_start(titles, line - edge, least) };
    // A width that was asked for is measured from where the phase begins.
    if let (Change::Sized(n), Trigger::Phase { width: Some(width), .. }) = (change, trigger) {
        let near = n.checked_sub(1).and_then(|before| old.get(before)).map_or(edge + titles, |before| before.far);
        if let Some(span) = old.get_mut(n) {
            *span = Span { near, far: near + width };
        }
    }
    let mut placed = place(&old, (start, end), change, least);
    layout.len = placed.end - edge;
    // Its line may lie elsewhere now, and with it where the first phase begins: the next layout finds the same.
    if let Some(first) = placed.spans.first_mut() {
        first.near = edge + first_start(titles, first.far - edge, least);
    }
    if matches!(trigger, Trigger::Phase { .. } | Trigger::Order) {
        layout.stood = stood(&old, (start, end), change);
        layout.shifts = placed.shifts;
    }
    layout.spans = placed.spans;
    Ok(())
}

/// Places the lanes one after the other, and writes the list and the lanes.
pub(super) fn place_lanes(layout: &mut PlanLayout<'_, '_>) -> Result<Option<Screen>, Problem> {
    // The lanes, one after the other.
    let (page, s, dir, mirror, least, len, l, t, list_now) =
        (layout.page, layout.s, layout.dir, layout.mirror, layout.least, layout.len, layout.l, layout.t, layout.list_now);
    let mut writes: Vec<Write> = Vec::new();
    let mut moves: Vec<(u32, (f64, f64))> = Vec::new();
    let mut at = 0.0_f64;
    let mut lanes_box: Option<Screen> = None;
    for (id, o) in &layout.old {
        let thick = o.main(dir).max(least);
        let to = match dir {
            Dir::Down => Screen { l, t: t + at, r: l + len, b: t + at + thick },
            Dir::Across => Screen { l: l + at, t, r: l + at + thick, b: t + len },
        };
        at += thick;
        lanes_box = Some(lanes_box.map_or(to, |b| b.union(to)));
        let (dx, dy) = (to.l - o.l, to.t - o.t);
        if dx.abs() > EPS || dy.abs() > EPS {
            moves.push((*id, (if mirror { -dx } else { dx }, -dy)));
        }
        let (still_w, still_h) = ((to.width() - o.width()).abs() <= EPS, (to.height() - o.height()).abs() <= EPS);
        if !(still_w && still_h) {
            writes.push(Write { id: *id, to: seen(mirror, to).rect(), outline: outline_of(page, *id)?, also: Vec::new(), geometry: None });
        }
    }
    let Some(lanes_box) = lanes_box else { return Ok(None) };
    let list_write = match list_now {
        Some(now) => write_for(page, s.lanes, seen(mirror, now), seen(mirror, lanes_box))?,
        None => Some(Write { id: s.lanes, to: seen(mirror, lanes_box).rect(), outline: None, also: Vec::new(), geometry: None }),
    };
    writes.extend(list_write);
    let phases = Shifted { dir, mirror, stood: &layout.stood, shifts: &layout.shifts };
    let with_phases = carried(page, s, &phases, &moves)?;
    moves.extend(with_phases);
    layout.moves = moves;
    layout.writes = writes;
    Ok(Some(lanes_box))
}

/// Places the phases along the lanes, and the frame round them, and gives the plan.
pub(super) fn finish(mut layout: PlanLayout<'_, '_>, lanes_box: Screen) -> Result<Plan, Problem> {
    let mut writes = std::mem::take(&mut layout.writes);
    let (band_box, corner) = place_band(&layout, lanes_box, &mut writes)?;
    let PlanLayout { page, s, mirror, phases, list_now, moves, .. } = layout;
    let phase_list_now = match s.phases {
        Some(list) => screen_of(page, list)?.map(|b| seen(mirror, b)),
        None => None,
    };
    let whole = band_box.map_or(lanes_box, |band_box| lanes_box.union(band_box));
    if let Some(frame) = s.frame
        && let Some(real) = screen_of(page, frame)?
    {
        let now = seen(mirror, real);
        // DiaCraft's frame is the box of its lists; a frame of a file keeps the room it had round them (a title, a margin), side by side.
        let of_file = own_role(page, frame)?.is_none();
        let held = list_now.map(|lanes| phase_list_now.map_or(lanes, |p| lanes.union(p))).filter(|_| of_file);
        let to = match held {
            Some(h) => Screen {
                l: whole.l - (h.l - now.l).max(0.0),
                t: whole.t - (h.t - now.t).max(0.0),
                r: whole.r + (now.r - h.r).max(0.0),
                b: whole.b + (now.b - h.b).max(0.0),
            },
            None => whole,
        };
        // The bars are added after the mirror: they stay on the sides they are on.
        let to = with_strip(page, frame, seen(mirror, to))?;
        if let Some(write) = write_for(page, frame, real, to)? {
            writes.push(write);
        }
        let list = s.phases.filter(|_| !phases.is_empty()).zip(band_box.map(|b| seen(mirror, b)));
        let corner = corner.map(|c| seen(mirror, c));
        draw_corner(page, &Corner { frame, frame_box: to, list, corner, phases: phases.len() }, &mut writes)?;
    }
    Ok(Plan { moves, writes })
}

/// Places the phases in their band along the first side of the lanes' box `lanes_box`, each phase as high (or wide) as the band and the lanes together, and adds the writes of those
/// that change and of their list to `writes`. → the box of the list and the corner before the first phase and beside the band, as a layout sees them (`None` with no phases).
fn place_band(layout: &PlanLayout<'_, '_>, lanes_box: Screen, writes: &mut Vec<Write>) -> Result<(Option<Screen>, Option<Screen>), Problem> {
    let PlanLayout { page, s, dir, mirror, l, t, list_now, .. } = *layout;
    let Some(list) = s.phases.filter(|_| !layout.phases.is_empty()) else { return Ok((None, None)) };
    let band = band_beside(page, list, dir, list_now.unwrap_or(lanes_box), &layout.phases)?;
    let corner = layout.spans.first().map(|first| match dir {
        Dir::Down => Screen { l, t: t - band, r: first.near, b: t },
        Dir::Across => Screen { l: l - band, t, r: l, b: first.near },
    });
    let mut band_box: Option<Screen> = None;
    for ((id, o), span) in layout.phases.iter().zip(&layout.spans) {
        let mut to = match dir {
            Dir::Down => Screen { l: span.near, t: t - band, r: span.far, b: lanes_box.b },
            Dir::Across => Screen { l: l - band, t: span.near, r: lanes_box.r, b: span.far },
        };
        // A phase of a file keeps how far it stands out before the lanes and how far it reaches across them, as it did against the lanes' box.
        if let Some(now) = list_now
            && own_role(page, *id)?.is_none()
        {
            to = match dir {
                Dir::Down => Screen { t: lanes_box.t - (now.t - o.t), b: lanes_box.b + (o.b - now.b), ..to },
                Dir::Across => Screen { l: lanes_box.l - (now.l - o.l), r: lanes_box.r + (o.r - now.r), ..to },
            };
        }
        band_box = Some(band_box.map_or(to, |b| b.union(to)));
        writes.extend(write_phase(page, *id, seen(mirror, *o), seen(mirror, to), band)?);
    }
    if let Some(band_box) = band_box {
        writes.extend(write_for_list(page, list, seen(mirror, band_box))?);
    }
    Ok((band_box, corner))
}

/// The write of a phase whose box changes from `now` to `to`, and of one of ours whose box stays and whose outline is made again: its line drawn at the near edge, as older versions drew it
/// (it is drawn at the far one, solid), or its title strip deeper than the band `band`, which is made as thin and kept so. `None` for a phase that needs
/// neither.
fn write_phase(page: &Page<'_>, id: u32, now: Screen, to: Screen, band: f64) -> Result<Option<Write>, Problem> {
    let mut outline = outline_of(page, id)?;
    let mut also = Vec::new();
    let mut old_line = false;
    if let Some((_, _, _, deep)) = outline.as_mut() {
        // Making the outline again mends the line (`phase_line`).
        old_line = page.shape_ref(id).and_then(|at| page.doc.shape(&at)).is_some_and(|shape| draws_old_line(&shape.sheet));
        if *deep > band + EPS {
            also.push((CellAddr::in_row("User", None, RowKey::name(BAND_ROW), "Value"), length_cell(band)));
            *deep = band;
        }
    }
    Ok((to.differs(now) || old_line || !also.is_empty()).then(|| Write { id, to: to.rect(), outline, also, geometry: None }))
}
