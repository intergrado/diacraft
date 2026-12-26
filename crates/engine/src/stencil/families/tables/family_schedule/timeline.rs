//! The drawings of Timeline Shapes (S-R8 and M18): one master, many forms. A timeline draws the form its `Prop.TimelineType` names, a milestone
//! the marker its `Prop.MilestoneType` names and an interval the figure its `Prop.IntervalType` names, so that the menus that switch the form write one cell (ours). What a
//! drop and the configure command place beside a timeline (its interim marks and dates) is `crate::schedule::timeline`'s.
//!
//! Our rule: no line of a shape crosses its words. The words of a milestone stand over the end of its stem, those of an interval in its box where they have room there and over the box
//! where they have none (`blocks`), and a mark draws its tick and stands its date where its `User` rows say (`crate::schedule::follow`).

mod blocks;

use std::sync::Arc;

use diacraft_doc::{Cell, Shape, ShapeList};

use super::build::{Figure, words_member};
use super::calendar::share_frame;
use super::spec::Extra;
use crate::stencil::art::{self, Area};
use crate::stencil::family_general::figure::{E, Facts, Handle, Member, Path, f, h, mm_member, w};
use crate::stencil::{MASTER_SHAPE_ID, number_text, put};
use blocks::{Blocks, DONE};

/// The free paper between the end of a stem, or the edge of a box, and the words that stand on it, in millimetres.
const GAP_MM: f64 = 0.75;

/// The height of the block of a date, a share of the height of its mark, unless its words are higher (`crate::schedule::follow`).
const DATE_BLOCK: f64 = 0.69;

/// How far the tip of a timeline's head is from the end of the bar, and how far each side of its foot is from the bar's middle, shares of the bar's height.
const HEAD: (f64, f64) = (0.4, 0.3);

/// How far the end of a cylindrical timeline bulges at its middle, and where the foot of a head stands on it, shares of the bar's height.
const END_BULGE: f64 = 0.25;
const FOOT_BULGE: f64 = 0.2;

/// How far an end of a cylindrical interval bulges, a formula of its box: a share of its height, and less in a short one.
const BULGE: &str = "MIN(Height*0.15,Width*0.25)";

/// The master whose drawing holds the brace that every interval draws in its Curly Bracket form.
const BRACE: &str = "timeline.curly-bracket-interval";

/// The rows of an interim mark and what they start with, as `crate::schedule::follow` writes them: a tick from under the bar to its middle, and under the tick a date of the narrowest block.
const MARK_ROWS: [(&str, f64); 9] = [
    ("TickFrom", -1.0 / 3.0),
    ("TickTo", 0.5),
    ("TickTwice", 0.0),
    ("DateAt", -1.0 / 3.0),
    ("DateGrows", -1.0),
    ("DateSide", 0.0),
    ("DateOff", 0.0),
    ("DateWide", 2.08),
    ("DateHidden", 0.0),
];

/// The rows of an expanded timeline and what they start with: how far the row of its dates reaches past its bar, in shares of the bar's height.
const REACH_ROWS: [(&str, f64); 2] = [("DatesUnder", 0.0), ("DatesOver", 0.0)];

/// Hidden unless the shape's list `row` holds `value`.
fn unless(row: &str, value: &str) -> String {
    format!("NOT(STRSAME(Prop.{row},\"{value}\"))")
}

/// The same, read from the group by a member.
fn unless_group(row: &str, value: &str) -> String {
    format!("NOT(STRSAME(Sheet.{MASTER_SHAPE_ID}!Prop.{row},\"{value}\"))")
}

/// A closed path through shares of a box.
fn shares(points: &[(f64, f64)]) -> Path {
    Path::shares(points)
}

/// An open polyline through shares of a box.
fn polyline(points: &[(f64, f64)]) -> Path {
    let mut rest = points.iter();
    let Some((x, y)) = rest.next() else { return Path::shares(&[]) };
    let mut path = Path::from(w(*x), h(*y));
    for (x, y) in rest {
        path = path.line(w(*x), h(*y));
    }
    path.open()
}

/// Draws the master `facts` names.
pub(super) fn draw(facts: &'static Facts, _: &'static Extra, fig: &mut Figure) {
    let kind = facts.id.strip_prefix("timeline.").unwrap_or(facts.id);
    if kind.ends_with("-timeline") {
        bar(fig, kind == "expanded-timeline");
    } else if kind.ends_with("-milestone") {
        milestone(fig, kind == "synchronized-milestone");
    } else if kind.contains("-interval") {
        interval(fig, kind == "synchronized-interval");
    } else {
        match kind {
            "today-marker" => today(fig),
            "elapsed-time" => {
                fig.pen.member(Member {
                    frame: Some(share_frame((0.5, 0.5), (1.0, 1.0))),
                    ..Member::new("Band", vec![shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])])
                });
                fig.text_member(words_member("Text"));
            }
            "interim" => interim(fig),
            _ => {}
        }
    }
}

/// The bar of a timeline in each of its forms, in its own frame (x along it, y across its 9 mm), filled where it has an inside (M13), and its heads.
fn bar(fig: &mut Figure, expanded: bool) {
    heads(fig, expanded);
    let pen = &mut fig.pen;
    // An end of the cylinder is half an ellipse that stands out to the right, the near one into the bar and the far one beyond it.
    let bulge = |x: f64| f(format!("Width*{x}+Height*{END_BULGE}"));
    // The body of the cylinder, behind its lines and with none of its own.
    let body = Path::from(w(0.0), h(0.0)).line(w(1.0), h(0.0)).arc((w(1.0), h(1.0)), (bulge(1.0), h(0.5)), E::N(0.5)).line(w(0.0), h(1.0));
    pen.path(body.arc((w(0.0), h(0.0)), (bulge(0.0), h(0.5)), E::N(0.5)).unlined().hidden_when(unless("TimelineType", "Cylindrical")));
    let band = || shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
    pen.path(band().hidden_when(format!(
        "AND({},{},{})",
        unless("TimelineType", "Block"),
        unless("TimelineType", "Ruler"),
        unless("TimelineType", "Divided")
    )));
    pen.path(polyline(&[(0.0, 0.5), (1.0, 0.5)]).hidden_when(unless("TimelineType", "Line")));
    // Ticks of the ruler, every tenth of its length.
    let ticks: Vec<Path> =
        (1..10).map(|k| polyline(&[(f64::from(k) / 10.0, 0.0), (f64::from(k) / 10.0, 0.4)]).hidden_when(unless("TimelineType", "Ruler"))).collect();
    for tick in ticks {
        pen.path(tick);
    }
    pen.path(polyline(&[(0.0, 0.5), (1.0, 0.5)]).hidden_when(unless("TimelineType", "Divided")));
    // The cylinder: its two long sides and an end of half an ellipse at each end.
    let end = |x: f64| Path::from(w(x), h(0.0)).arc((w(x), h(1.0)), (bulge(x), h(0.5)), E::N(0.5)).open();
    pen.path(polyline(&[(0.0, 0.0), (1.0, 0.0)]).hidden_when(unless("TimelineType", "Cylindrical")));
    pen.path(polyline(&[(0.0, 1.0), (1.0, 1.0)]).hidden_when(unless("TimelineType", "Cylindrical")));
    pen.path(end(0.0).hidden_when(unless("TimelineType", "Cylindrical")));
    pen.path(end(1.0).hidden_when(unless("TimelineType", "Cylindrical")));
    if expanded {
        zoom_lines(fig);
    }
    // A bar is a thing, not a frame: the page fills it, white as on paper, so that a click inside it takes it and what lies behind it is hidden.
    fig.pen.set("FillForegnd", Cell::with_formula("RGB(255,255,255)", None));
    fig.fill_pattern = Some(1);
}

/// The heads that `User.Arrowhead` names (0 none, 1 start, 2 end, 3 both). Those of a plain line are its line's own. A bar has no open end for one, and the line ends of an expanded timeline would stand
/// on the lines to its stretch too: theirs are wedges at the two ends, under the bar, which begin on the bulge of a cylinder.
fn heads(fig: &mut Figure, expanded: bool) {
    let line = "STRSAME(Prop.TimelineType,\"Line\")";
    let cylinder = "STRSAME(Prop.TimelineType,\"Cylindrical\")";
    let (tip, side) = HEAD;
    for (at, sign, code, cell) in [(0.0, "-", 1, "BeginArrow"), (1.0, "+", 2, "EndArrow")] {
        let shows = format!("OR(User.Arrowhead={code},User.Arrowhead=3)");
        let (low, high) = (h(0.5 - side), h(0.5 + side));
        let point = f(format!("Width*{at}{sign}Height*{tip}"));
        let flat = Path::polygon(vec![(w(at), low.clone()), (point, h(0.5)), (w(at), high.clone())]);
        let elsewhere = if expanded { cylinder.to_owned() } else { format!("OR({cylinder},{line})") };
        fig.pen.path(flat.hidden_when(format!("NOT(AND({shows},NOT({elsewhere})))")));
        // On a cylinder the tip goes as far past the bulge of the finish as past the foot of the start.
        let foot = || f(format!("Width*{at}+Height*{FOOT_BULGE}"));
        let point = f(format!("Width*{at}+Height*{FOOT_BULGE}{sign}Height*{tip}"));
        let round = Path::from(foot(), low.clone()).line(point, h(0.5)).line(foot(), high);
        let round = round.arc((foot(), low), (f(format!("Width*{at}+Height*{END_BULGE}")), h(0.5)), E::N(0.5));
        fig.pen.path(round.hidden_when(format!("NOT(AND({shows},{cylinder}))")));
        let of_the_line = if expanded { Cell::with_formula("0", None) } else { Cell::with_formula(&format!("IF(AND({line},{shows}),4,0)"), None) };
        fig.pen.set(cell, of_the_line);
    }
    fig.own_arrows = true;
}

/// The dotted lines of an expanded timeline to the stretch of the timeline that it zooms into, where its two handles are. Each leaves the bar at the edge on the side of its handle and goes past the row
/// of the dates before it turns to the handle.
fn zoom_lines(fig: &mut Figure) {
    fig.rows.extend(REACH_ROWS.map(|(row, value)| (row, number_text(value))));
    for (at, side) in [(0, 0.0), (1, 1.0)] {
        let (x, y) = (fig.pen.hx(at), fig.pen.hy(at));
        let edge = f(format!("IF({y}<Height*0.5,0,Height)"));
        let turn = f(format!("IF({y}<Height*0.5,MAX(MIN({y},0),-User.DatesUnder*Height),MIN(MAX({y},Height),Height+User.DatesOver*Height))"));
        fig.pen.path(Path::from(w(side), edge).line(w(side), turn).line(f(x), f(y)).open());
    }
}

/// A mark of a timeline: a tick across the bar, or one at each edge of it, and its date, where the mark's rows say.
fn interim(fig: &mut Figure) {
    let g = format!("Sheet.{MASTER_SHAPE_ID}");
    let row = |name: &str| format!("{g}!User.{name}");
    let tick = |from: String, to: String| Path::from(w(0.5), f(from)).line(w(0.5), f(to)).open();
    let (from, to) = (format!("Height*{}", row("TickFrom")), format!("Height*{}", row("TickTo")));
    let other = tick(format!("Height-{from}"), format!("Height-{to}")).hidden_when(format!("{}=0", row("TickTwice")));
    fig.pen.member(Member::new("Mark", vec![tick(from.clone(), to.clone()), other]));
    // The member stays on the middle of the bar, and its text block goes where the date stands.
    let (side, grows) = (row("DateSide"), row("DateGrows"));
    let frame = [format!("{g}!Width*0.5"), format!("{g}!Height*0.5"), format!("{g}!Height*{}", row("DateWide")), format!("{g}!Height")];
    let block = [
        ("TxtPinX", format!("Width*0.5+{g}!Height*{side}*({}+{}*0.5)", row("DateOff"), row("DateWide"))),
        ("TxtPinY", format!("{g}!Height*{}+{grows}*TxtHeight*0.5", row("DateAt"))),
        ("TxtWidth", "Width".to_owned()),
        ("TxtHeight", format!("MAX({g}!Height*{DATE_BLOCK},TEXTHEIGHT(TheText,TxtWidth))")),
        ("TxtLocPinX", "TxtWidth*0.5".to_owned()),
        ("TxtLocPinY", "TxtHeight*0.5".to_owned()),
        ("HideText", format!("{}<>0", row("DateHidden"))),
    ];
    let date = Member { frame: Some(frame), ..words_member("Date") };
    fig.text_member(block.into_iter().fold(date, |date, (name, formula)| date.cell(name, Cell::with_formula(&formula, None))));
    fig.rows.extend(MARK_ROWS.map(|(row, value)| (row, number_text(value))));
    fig.alignment = Some([format!("IF({side}<0,2,IF({side}>0,0,1))"), "1".to_owned()]);
}

/// Two linked rings, stroked only, about `centres` on the half height: the mark of a shape that follows another.
fn linked_rings(centres: [E; 2], radius: &E) -> Vec<Path> {
    centres.into_iter().map(|x| Path::ellipse((x, h(0.5)), radius.clone(), radius.clone()).open()).collect()
}

/// The marker of a milestone in each of its forms, its stem, and its words over the end of the stem (M8). The box is the place on the timeline: the marker has its middle on the upper edge of the box,
/// which is the edge of the bar, and in the middle of it where `User.MilestonePosition` is not 0 (M12). A `synchronized` one has the linked rings beside the marker, each 0.3 of its width across.
fn milestone(fig: &mut Figure, synchronized: bool) {
    let g = format!("Sheet.{MASTER_SHAPE_ID}");
    let marker = |path: Path, value: &str| path.hidden_when(unless_group("MilestoneType", value));
    let paths = vec![
        marker(shares(&[(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)]), "Diamond"),
        marker(shares(&[(0.0, 0.25), (1.0, 0.25), (1.0, 0.75), (0.0, 0.75)]), "Square"),
        marker(Path::ellipse((w(0.5), h(0.5)), w(0.5), h(0.17)), "Circle"),
        marker(shares(&[(0.0, 0.3), (1.0, 0.3), (0.5, 0.7)]), "Triangle"),
        marker(polyline(&[(0.0, 0.3), (1.0, 0.7)]), "X"),
        marker(polyline(&[(0.0, 0.7), (1.0, 0.3)]), "X"),
        marker(shares(&[(0.0, 0.6), (1.0, 0.6), (0.5, 0.9)]), "2 Triangle"),
        marker(shares(&[(0.0, 0.4), (1.0, 0.4), (0.5, 0.1)]), "2 Triangle"),
        marker(polyline(&[(0.5, 0.0), (0.5, 1.0)]), "Line"),
        marker(polyline(&[(0.5, 0.0), (0.5, 1.0)]), "Cylindrical Line"),
        marker(Path::ellipse((w(0.5), h(0.83)), w(0.5), h(0.17)), "Pin"),
        marker(polyline(&[(0.5, 0.0), (0.5, 0.66)]), "Pin"),
    ];
    fig.rows.push(("MarkerAt", "IF(User.MilestonePosition=0,1,0.5)".to_owned()));
    let on_the_edge = |member: Member| {
        let frame = [format!("{g}!Width*0.5"), format!("{g}!Height*{g}!User.MarkerAt"), format!("{g}!Width"), format!("{g}!Height")];
        Member { frame: Some(frame), ..member }
    };
    // Where a drop puts the words, the stem goes straight up from the marker and ends at the bend, under them; it goes on to the handle once a person moved that. The pin's handle is over the marker,
    // and its stem has no bend.
    let home = fig.pen.facts.handles.first().filter(|handle| !handle.hidden);
    let (row, gap) = if home.is_some() { ("Row_1", 0.0) } else { ("Row_2", GAP_MM) };
    // Under the marker, which hides the part of it that it stands on: the stem of a marker on the edge begins on the line of the timeline, and goes down from the marker to a handle under it.
    let on_edge = format!("{g}!User.MilestonePosition=0");
    let from = [format!("Height*IF({on_edge},0.5,1)"), format!("Height*IF({on_edge},1,0)")];
    stem(fig, row, &from, &format!("Height*{g}!User.MarkerAt"), home);
    fig.pen.member(on_the_edge(Member::new("Marker", paths).cell("FillForegnd", Cell::with_formula(&format!("SHADE({g}!FillForegnd,30)"), None))));
    if synchronized {
        fig.pen.member(on_the_edge(Member::new("Link", linked_rings([w(1.25), w(1.45)], &w(0.15)))));
    }
    Blocks::after(fig).at_a_handle(fig, (&format!("Controls.{row}"), &format!("Controls.{row}.Y")), "Height*User.MarkerAt", gap);
}

/// The stem of a marker to the handle `row`: from the height `over` when the handle is over the `middle` of the marker, and from the height `under` when it is under it. With a `home`, the place that a
/// drop gives the handle, it goes by the second handle, its bend, which has its mirror under the box, and no further while the handle is at home.
fn stem(fig: &mut Figure, row: &str, [over, under]: &[String; 2], middle: &str, home: Option<&Handle>) {
    let g = format!("Sheet.{MASTER_SHAPE_ID}");
    let (x, y) = (format!("{g}!Controls.{row}"), format!("{g}!Controls.{row}.Y"));
    let up = format!("{y}>={middle}");
    let mut path = Path::from(w(0.5), f(format!("IF({up},MIN({over},{y}),MAX({under},{y}))")));
    if let Some(home) = home {
        let (bend_x, bend_y) = (format!("{g}!Controls.Row_2"), format!("{g}!Controls.Row_2.Y"));
        let is_home = format!("AND(ABS({x}-Width*{})<Width*0.01,ABS({y}-Height*{})<Height*0.01)", number_text(home.x), number_text(home.y));
        path = path
            .line(f(bend_x.clone()), f(format!("IF({is_home},({over}+{bend_y})*0.5,IF({up},MIN({bend_y},{y}),MAX(Height-{bend_y},{y})))")))
            .line(f(format!("IF({is_home},{bend_x},{x})")), f(format!("IF({is_home},{bend_y},{y})")));
    } else {
        path = path.line(f(x), f(y));
    }
    fig.pen.member(Member::new("Leader", vec![path.open()]));
}

/// The member that shows the words of a shape with a stem to the handle `row`: it stands on the end of the stem and grows away from the marker.
fn stemmed_caption(fig: &mut Figure, row: &str, width: String, high: &str) {
    let g = format!("Sheet.{MASTER_SHAPE_ID}");
    let (x, y) = (format!("{g}!Controls.{row}"), format!("{g}!Controls.{row}.Y"));
    let up = format!("{y}>={g}!Height*0.5");
    let middle = format!("{y}+IF({up},1,-1)*({}+{high}*0.5)", mm_member(GAP_MM));
    fig.text_member(Member { frame: Some([x, middle, width, high.to_owned()]), ..words_member("Caption") });
    fig.alignment = Some(["1".to_owned(), format!("IF({up},2,0)")]);
}

/// An interval in each of its forms: a block, a cylindrical block, a curly bracket and a square bracket over its stretch of the timeline, and its caption. A `synchronized` one has the
/// linked rings at its start, inside its height so that a resize keeps them round.
fn interval(fig: &mut Figure, synchronized: bool) {
    let form = |path: Path, value: &str| path.hidden_when(unless_group("IntervalType", value));
    // A straight line that holds the place of the brace, which is a curve (`smooth_brace`).
    let curly = polyline(&[(0.0, 0.5), (1.0, 0.5)]);
    // The cylinder lies in the box: an end bulges by `BULGE` of it, and the near end shows whole.
    let (near, far) = (|| f(BULGE), || f(format!("Width-{BULGE}")));
    let round = || E::N(0.3);
    let side = Path::from(near(), h(0.0)).line(far(), h(0.0)).arc((far(), h(1.0)), (w(1.0), h(0.5)), round()).line(near(), h(1.0)).arc(
        (near(), h(0.0)),
        (w(0.0), h(0.5)),
        round(),
    );
    let end = Path::from(near(), h(0.0)).arc((near(), h(1.0)), (f(format!("2*{BULGE}")), h(0.5)), round()).open();
    let paths = vec![
        form(shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]), "Block"),
        form(side, "Cylindrical"),
        form(end, "Cylindrical"),
        form(curly, "Curly Bracket"),
        form(polyline(&[(0.0, 0.2), (0.0, 0.7), (1.0, 0.7), (1.0, 0.2)]), "Straight Bracket"),
        form(polyline(&[(0.0, 0.0), (1.0, 0.0)]), "Ruler"),
    ];
    let g = format!("Sheet.{MASTER_SHAPE_ID}");
    fig.pen.member(Member::new("Figure", paths).cell("FillForegnd", Cell::with_formula(&format!("TINT({g}!FillForegnd,40)"), None)));
    // The part done: a strip along the bottom, as long as the share `Prop.PercentComplete` says, while the menu shows it.
    let done = format!("MAX(0,MIN(100,{g}!Prop.PercentComplete))/100");
    let frame = [format!("{g}!Width*{done}*0.5"), format!("{g}!Height*{}", DONE * 0.5), format!("{g}!Width*{done}"), format!("{g}!Height*{DONE}")];
    let strip =
        shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]).hidden_when(format!("OR({g}!User.ShowPercent=0,{g}!Prop.PercentComplete<=0)"));
    fig.pen.member(Member { frame: Some(frame), ..Member::new("Done", vec![strip]) });
    if synchronized {
        // Above the part done, so that its strip never covers them.
        fig.pen.member(Member::new("Link", linked_rings([h(0.5), h(1.1)], &h(0.4))));
    }
    Blocks::after(fig).in_a_box(fig, ("Controls.Row_1", "Controls.Row_1.Y"), synchronized);
}

/// Sets the curved brace of the drawing in the place of the line that holds it, in the member `Figure` of an interval of `shape` as built: a figure's pen draws no curves.
pub(super) fn smooth_brace(shape: &mut Shape) {
    let Some(drawing) = art::of(BRACE) else { return };
    let hidden = unless_group("IntervalType", "Curly Bracket");
    let mut members: Vec<Arc<Shape>> = shape.children.iter().map(Arc::clone).collect();
    let Some(figure) = members.iter_mut().find(|member| member.name.as_deref() == Some("Figure")) else { return };
    let sheet = Arc::make_mut(&mut Arc::make_mut(figure).sheet);
    let held = |section: &diacraft_doc::Section| section.cells.get("NoShow").and_then(|cell| cell.formula.text()) == Some(hidden.as_str());
    let Some(at) = sheet.sections.iter().position(|section| held(section)) else { return };
    let (ix, no_show) = sheet.sections.get(at).map_or((None, None), |section| (section.ix, section.cells.get("NoShow").cloned()));
    let mut brace = art::lines_in(drawing, Area { x: 0.0, y: 0.0, w: 1.0, h: 1.0 }, ix.unwrap_or(0));
    if let (Some(first), Some(no_show)) = (brace.first_mut(), no_show) {
        put(&mut first.cells, "NoShow", no_show);
    }
    sheet.remove_sections(|section| held(section));
    for (after, section) in brace.into_iter().enumerate() {
        sheet.insert_section(at.saturating_add(after), Arc::new(section));
    }
    shape.children = ShapeList::from_vec(members);
}

/// The today marker: a small flag on a stem, and the word Today on its end (M4, M18).
fn today(fig: &mut Figure) {
    let g = format!("Sheet.{MASTER_SHAPE_ID}");
    fig.pen.member(
        Member::new("Marker", vec![shares(&[(0.2, 0.0), (0.8, 0.0), (0.5, 0.5)])])
            .cell("FillForegnd", Cell::with_formula(&format!("SHADE({g}!FillForegnd,30)"), None)),
    );
    stem(fig, "Row_2", &[h(0.5).text(), h(0.0).text()], &h(0.5).text(), None);
    stemmed_caption(fig, "Row_2", format!("{g}!Width*1.33"), &format!("{g}!Height*0.69"));
    if let Some(words) = fig.text_member.and_then(|at| fig.pen.members.get_mut(at)) {
        words.text = Some("Today");
    }
}
