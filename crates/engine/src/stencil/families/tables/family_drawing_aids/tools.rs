//! **Drawing Tool Shapes** (S-R7): constructions by their ends. A one-dimensional master is drawn from its two ends (a diameter's ends, a centre and a radius, a
//! base) and its handles, and a two-dimensional one from its handles, so that the construction stays true when an end or a handle moves: every place is a formula of the ends' frame
//! (x along the line from the begin end, y across it) and the handles.
//!
//! * On S-R7 and S-R9: the measure tools show the length between their ends (along the line, along x, along y) in the page's drawing unit: the number with at most four
//!   decimals and no zeros after them, a space and the unit's short name with its period (`30 mm.`), as the field's picture code 1 writes it.
//! * Our rule: a multigon's menu picks three to eight sides (`User.Sides`); the polygon has eight corners, the ones past the count standing on the first.

use super::build::Figure;
use super::looks;
use super::spec::Extra;
use crate::stencil::dress::FieldText;
use crate::stencil::family_general::figure::{E, Facts, Path, UserValue, f, mm, w};
use crate::stencil::{MasterSpec, Units};

/// A measure tool's one field: the length between its ends.
pub(super) const MEASURE: [FieldText; 1] = [FieldText { formula: "User.LengthText", shown: "", char_row: 0, line_after: false }];

/// The short names of the units a page's drawing unit can have, each at the place the `User.Unit` row counts it.
const UNIT_NAMES: &str = "_;_;_;in;_;mi;mm;cm;m;km;ft";

/// How close to a circle holding the other the radii may differ before Arc tangents draws no belt: the contacts of the two circles then fall together and their arcs have nothing to
/// span.
const BELT_LIMIT: &str = "Width*0.9999";

fn n(x: f64) -> E {
    E::N(x)
}

/// A closed polygon through formulas, outlined.
fn polygon(points: &[(String, String)]) -> Path {
    Path::polygon(points.iter().map(|(x, y)| (f(x.clone()), f(y.clone()))).collect()).open()
}

/// A circle about (`cx`, `cy`) of radius `r` (formulas), outlined.
fn circle(cx: &str, cy: &str, r: &str) -> Path {
    Path::ellipse((f(cx), f(cy)), f(r), f(r)).open()
}

/// The `User` rows of a measure tool.
fn measure(short: &str, fig: &mut Figure) {
    let length = match short {
        "horizontal-measure" => "ABS(EndX-BeginX)/(1 in)",
        "vertical-measure" => "ABS(EndY-BeginY)/(1 in)",
        _ => "Width/(1 in)",
    };
    let unit = format!(
        "IF({0}<0,3,{0})",
        "IFERROR(LOOKUP(MID(FORMAT(ThePage!DrawingScale,\"0 u\"),FIND(\" \",FORMAT(ThePage!DrawingScale,\"0 u\"))+1,16),\"_;_;_;in.;_;mi.;mm.;cm.;m.;km.;ft.\"),-1)"
    );
    fig.pen.user("Length", UserValue::Number(f(length)));
    fig.pen.user("Unit", UserValue::Number(f(unit)));
    fig.pen.user("LengthText", UserValue::Number(f(measure_text())));
    // A tape between the ends with a tick at each tenth.
    fig.pen.path(Path::from(w(0.0), n(0.0)).line(w(1.0), n(0.0)).open());
    fig.pen.path(Path::tenth_ticks(&f(mm(1.5)), &f(mm(0.8)), &n(0.0)).open());
}

/// A circle tangent: the circle that fills the box and the line from the place where it touches it to its handle, square on the radius there.
fn circle_tangent(h1x: &str, h1y: &str, fig: &mut Figure) {
    let px = format!("({h1x}/Width)");
    let py = format!("({h1y}/Height)");
    let vx = format!("({px}-0.5)");
    let vy = format!("({py}-0.5)");
    let d2 = format!("({vx}*{vx}+{vy}*{vy})");
    let safe = format!("MAX({d2},0.000001)");
    let k = format!("(0.25/{safe})");
    let s = format!("(0.5*SQRT(MAX({d2}-0.25,0))/{safe})");
    let near_x = format!("(0.5+0.5*{vx}/MAX(SQRT({safe}),0.000001))");
    let near_y = format!("(0.5+0.5*{vy}/MAX(SQRT({safe}),0.000001))");
    let contact_x = format!("IF({d2}>0.25,0.5+{k}*{vx}-{s}*{vy},{near_x})");
    let contact_y = format!("IF({d2}>0.25,0.5+{k}*{vy}+{s}*{vx},{near_y})");
    let tx = format!("Width*{contact_x}");
    let ty = format!("Height*{contact_y}");
    fig.pen.path(Path::full_ellipse().open());
    fig.pen.path(Path::from(f(tx.clone()), f(ty.clone())).line(f(h1x.to_owned()), f(h1y.to_owned())).open().hidden_when(format!("{d2}<=0.25")));
    fig.pen.point_at(1, f(tx), f(ty));
    fig.pen.point_at(2, f(h1x.to_owned()), f(h1y.to_owned()));
}

/// The words of a measure: `User.Length`, in inches, in the page's drawing unit with that unit's short name.
fn measure_text() -> String {
    format!("FORMATEX(User.Length,\"0.#### u\",\"in\",INDEX(User.Unit,\"{UNIT_NAMES}\"))")
}

/// Draws a master of the stencil.
#[expect(clippy::too_many_lines, reason = "drawing table: one arm per figure")]
pub(super) fn draw(spec: &MasterSpec, facts: &'static Facts, _extra: &'static Extra, _units: Units, fig: &mut Figure) {
    let short = spec.id.split('.').nth(1).unwrap_or("");
    let s = |text: &str| text.to_owned();
    let (h1x, h1y, h2x, h2y, h3x, h3y) =
        ("Controls.Row_1", "Controls.Row_1.Y", "Controls.Row_2", "Controls.Row_2.Y", "Controls.Row_3", "Controls.Row_3.Y");
    match short {
        "measure-tool" | "horizontal-measure" | "vertical-measure" => measure(short, fig),
        "circle-ellipse" => fig.pen.path(Path::full_ellipse().open()),
        "circle-diameter" => fig.pen.path(circle("Width*0.5", "0", "Width*0.5")),
        "circle-radius" => fig.pen.path(circle("0", "0", "Width")),
        "circle-3-point" | "arc-3-point" => {
            // The circle through the three handles: its centre and radius worked out in plain inches.
            let p = |c: &str| format!("({c}/(1 in))");
            let (x1, y1, x2, y2, x3, y3) = (p(h1x), p(h1y), p(h2x), p(h2y), p(h3x), p(h3y));
            let d = format!("(2*({x1}*({y2}-{y3})+{x2}*({y3}-{y1})+{x3}*({y1}-{y2})))");
            let ux = format!("((({x1}^2+{y1}^2)*({y2}-{y3})+({x2}^2+{y2}^2)*({y3}-{y1})+({x3}^2+{y3}^2)*({y1}-{y2}))/IF({d}=0,1,{d}))");
            let uy = format!("((({x1}^2+{y1}^2)*({x3}-{x2})+({x2}^2+{y2}^2)*({x1}-{x3})+({x3}^2+{y3}^2)*({x2}-{x1}))/IF({d}=0,1,{d}))");
            fig.pen.user("CentreX", UserValue::Number(f(ux)));
            fig.pen.user("CentreY", UserValue::Number(f(uy)));
            fig.pen.user("Radius", UserValue::Number(f(format!("SQRT(({x1}-User.CentreX)^2+({y1}-User.CentreY)^2)"))));
            if short == "circle-3-point" {
                // Three handles in a line (a zero determinant) have no circle through them: the line through all three is drawn instead, so that the shape stays in sight.
                let flat = format!("ABS({d})<0.000001");
                fig.pen.path(circle("User.CentreX*1 in", "User.CentreY*1 in", "User.Radius*1 in").hidden_when(flat.clone()));
                fig.pen.path(looks::hide_if(
                    Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]).open(),
                    spec,
                    "ShowAlignment",
                    "User.ShowAlignment=0",
                ));
                let through = Path::from(f(h1x), f(h1y)).line(f(h2x), f(h2y)).line(f(h3x), f(h3y)).open();
                fig.pen.path(through.hidden_when(format!("NOT({flat})")));
            } else {
                fig.pen.path(Path::from(f(h1x), f(h1y)).arc((f(h2x), f(h2y)), (f(h3x), f(h3y)), n(1.0)).open());
            }
        }
        "circles" => {
            fig.pen.path(circle(h3x, h3y, &format!("ABS({h3x}-{h1x})")));
            fig.pen.path(circle(h3x, h3y, &format!("ABS({h3x}-{h2x})")));
        }
        "arc-graphical" | "arc-numeric" | "sector-graphical" | "sector-numeric" => {
            let a = format!("ATAN2({h1y},{h1x})");
            let end = (format!("Width*COS({a})"), format!("Width*SIN({a})"));
            let mid = (format!("Width*COS({a}/2)"), format!("Width*SIN({a}/2)"));
            let mut arc = Path::from(w(1.0), n(0.0)).arc((f(end.0.clone()), f(end.1.clone())), (f(mid.0), f(mid.1)), n(1.0));
            if short.starts_with("sector") {
                arc = arc.line(n(0.0), n(0.0)).line(w(1.0), n(0.0));
            }
            fig.pen.path(arc.open());
            if short.ends_with("numeric") {
                fig.pen.path(looks::hide_if(
                    Path::from(n(0.0), n(0.0)).line(f(end.0), f(end.1)).open(),
                    spec,
                    "Complementary",
                    "User.Complementary=1",
                ));
            }
        }
        "circle-tangent" => circle_tangent(h1x, h1y, fig),
        "circle-tangents" | "arc-tangents" | "opposite-tangent" => tangents(short, spec, fig),
        "line-with-extensions" => fig.pen.path(Path::from(f(h1x), n(0.0)).line(f(h2x), n(0.0)).open()),
        "perpendicular-angle" => {
            fig.pen.path(Path::from(f(h1x), f(h1y)).line(n(0.0), n(0.0)).line(w(1.0), n(0.0)).open());
            let m = mm(2.0);
            fig.pen.path(looks::hide_if(
                polygon(&[(s("0"), s("0")), (m.clone(), s("0")), (m.clone(), m.clone()), (s("0"), m)]),
                spec,
                "HideRightAngle",
                "User.HideRightAngle=1",
            ));
        }
        "perpendicular-lines" => {
            fig.pen.path(Path::from(n(0.0), n(0.0)).line(w(1.0), n(0.0)).open());
            fig.pen.path(Path::from(w(0.5), n(0.0)).line(w(0.5), f(h1y)).open());
        }
        "triangle-free" => fig.pen.path(polygon(&[(s(h1x), s(h1y)), (s(h2x), s(h2y)), (s(h3x), s(h3y))])),
        "triangle-base-height" => fig.pen.path(polygon(&[(s("0"), s("0")), (s("Width"), s("0")), (s(h1x), s(h1y))])),
        "right-triangle-angle-hypotenuse" => {
            fig.pen.path(polygon(&[(s("0"), s("0")), (s("Width"), s("0")), (s("Width*0.75"), s("Width*0.4330127"))]));
        }
        "right-triangle-2-legs" => {
            fig.pen.path(polygon(&[(s("0"), s("0")), (s("Width"), s("0")), (s("0"), s(h1y))]));
            let m = mm(2.0);
            fig.pen.path(looks::hide_if(
                polygon(&[(s("0"), s("0")), (m.clone(), s("0")), (m.clone(), m.clone()), (s("0"), m)]),
                spec,
                "ShowRightAngle",
                "User.ShowRightAngle=0",
            ));
        }
        "rectangle" => looks::outline(fig),
        "rounded-rectangle" => {
            let r = format!("MIN(ABS({h1y}),Width*0.5,Height*0.5)");
            let p = Path::from(f(r.clone()), n(0.0))
                .line(f(format!("Width-{r}")), n(0.0))
                .arc((f("Width"), f(r.clone())), (f(format!("Width-{r}*0.2929")), f(format!("{r}*0.2929"))), n(1.0))
                .line(f("Width"), f(format!("Height-{r}")))
                .arc((f(format!("Width-{r}")), f("Height")), (f(format!("Width-{r}*0.2929")), f(format!("Height-{r}*0.2929"))), n(1.0))
                .line(f(r.clone()), f("Height"))
                .arc((n(0.0), f(format!("Height-{r}"))), (f(format!("{r}*0.2929")), f(format!("Height-{r}*0.2929"))), n(1.0))
                .line(n(0.0), f(r.clone()))
                .arc((f(r.clone()), n(0.0)), (f(format!("{r}*0.2929")), f(format!("{r}*0.2929"))), n(1.0));
            fig.pen.path(p);
        }
        // The box of the run of its ends is the rectangle: the ends are opposite corners of it.
        "diagonal-rectangle" => {
            fig.pen.path(polygon(&[(s("0"), s("0")), (s("Width"), s("0")), (s("Width"), s("Height")), (s("0"), s("Height"))]));
        }
        "chamfered-rectangle" => {
            let c = format!("MIN(ABS({h1x}),Width*0.5,Height*0.5)");
            fig.pen.path(polygon(&[
                (c.clone(), s("0")),
                (format!("Width-{c}"), s("0")),
                (s("Width"), c.clone()),
                (s("Width"), format!("Height-{c}")),
                (format!("Width-{c}"), s("Height")),
                (c.clone(), s("Height")),
                (s("0"), format!("Height-{c}")),
                (s("0"), c),
            ]));
        }
        "chamfered-corner" => {
            let c = format!("MIN(ABS({h1x}),Width,Height)");
            fig.pen.path(polygon(&[(c.clone(), s("0")), (s("Width"), s("0")), (s("Width"), s("Height")), (s("0"), s("Height")), (s("0"), c)]));
        }
        "multigon-edge" | "multigon-center" => multigon(short, fig),
        _ => looks::plain(facts, fig),
    }
}

/// The three tangent masters (S-R8). The circles stand at the two ends, and handle 1 and handle 2 set their radii.
///
/// * Our rule, on S-R8: every connection point on a circle is the end of its tangent line, worked out by the formulas that draw the line, so it follows a radius and an
///   end; the other two points are the centres. Where the circles have no such tangent (one holds the other, or the two cross where the inner one is asked for), the line is not drawn
///   and its ends stand on their circles at the angle held at a quarter turn.
/// * S-R8: Arc tangents draws each circle's outer arc between its two tangent points, joined by the two tangents into one closed outline. Where the circles hold one
///   another there is no tangent, and both circles are drawn whole.
fn tangents(short: &str, spec: &MasterSpec, fig: &mut Figure) {
    let (r1, r2) = ("ABS(Controls.Row_1.Y)", "ABS(Controls.Row_2.Y)");
    let crossing = short == "opposite-tangent";
    // The angle of a tangent's radius from the upright: both radii of a tangent are square to it, so they are turned alike.
    let sum = if crossing { format!("{r1}+{r2}") } else { format!("{r1}-{r2}") };
    fig.pen.user("TangentAngle", UserValue::Number(f(format!("IF(Width>0,ASIN(MIN(1,MAX(-1,({sum})/Width))),0)"))));
    let turn = "User.TangentAngle";
    // Where a tangent touches each circle: the upper side (`sign` empty) or the lower. The crossing tangent comes to the second circle on its other side.
    let (x1, x2) = (format!("{r1}*SIN({turn})"), format!("Width{}{r2}*SIN({turn})", if crossing { "-" } else { "+" }));
    let y1 = |sign: &str| format!("{sign}{r1}*COS({turn})");
    let y2 = |sign: &str| format!("{sign}{r2}*COS({turn})");
    let on_first = |sign: &str| (f(x1.clone()), f(y1(sign)));
    let on_second = |sign: &str| (f(x2.clone()), f(y2(sign)));
    let tangent = |from: (E, E), to: (E, E)| Path::from(from.0, from.1).line(to.0, to.1).open();
    // The connection points in the reference's order (S-R8), the centres last.
    let centres = [(n(0.0), n(0.0)), (w(1.0), n(0.0))];
    let ends = match short {
        "circle-tangents" => vec![on_first(""), on_second(""), on_first("-"), on_second("-")],
        "arc-tangents" => vec![on_second(""), on_second("-"), on_first("-"), on_first("")],
        _ => vec![on_first(""), on_second("-")],
    };
    for (at, (x, y)) in ends.into_iter().chain(centres).enumerate() {
        fig.pen.point_at(at, x, y);
    }
    if short == "arc-tangents" {
        let inside = format!("OR(Width<=0,ABS({r1}-{r2})>={BELT_LIMIT})");
        fig.pen.path(circle("0", "0", r1).hidden_when(format!("NOT({inside})")));
        fig.pen.path(circle("Width", "0", r2).hidden_when(format!("NOT({inside})")));
        let (upper_first, upper_second) = (on_first(""), on_second(""));
        let (lower_first, lower_second) = (on_first("-"), on_second("-"));
        let belt = Path::from(upper_first.0.clone(), upper_first.1.clone())
            .line(upper_second.0, upper_second.1)
            .arc(lower_second, (f(format!("Width+{r2}")), n(0.0)), n(1.0))
            .line(lower_first.0, lower_first.1)
            .arc(upper_first, (f(format!("-{r1}")), n(0.0)), n(1.0));
        fig.pen.path(belt.open().hidden_when(inside));
        return;
    }
    fig.pen.path(circle("0", "0", r1));
    fig.pen.path(circle("Width", "0", r2));
    if crossing {
        // Circles that reach into each other have no tangent that passes between them (the held angle would cross both): the line is not drawn.
        fig.pen.path(tangent(on_first(""), on_second("-")).hidden_when(format!("OR(Width<=0,{r1}+{r2}>Width)")));
        return;
    }
    // A circle that lies inside the other has no tangent that touches both (the held angle would draw a line to a point): the lines are not drawn.
    let inside = format!("OR(Width<=0,ABS({r1}-{r2})>Width)");
    let menu = spec.catalog().is_some_and(|c| c.user.iter().any(|row| row.name == "Tangents"));
    for (sign, by_menu) in [("", "User.Tangents=2"), ("-", "User.Tangents=1")] {
        let hidden = if menu { format!("OR({by_menu},{inside})") } else { inside.clone() };
        fig.pen.path(tangent(on_first(sign), on_second(sign)).hidden_when(hidden));
    }
}

/// A regular polygon of `User.Sides` sides: on the segment between the ends, or about the begin end through the end.
fn multigon(short: &str, fig: &mut Figure) {
    let sides = "MAX(3,MIN(8,User.Sides))";
    let points: Vec<(String, String)> = (0..8)
        .map(|k| {
            let kk = format!("MIN({k},{sides})");
            if short == "multigon-edge" {
                // The corners of a polygon whose first side is the segment: a chord of the walk round it.
                let e = format!("(2*PI()/{sides})");
                let chord = format!("IF({kk}=0,0,SIN({kk}*{e}/2)/SIN({e}/2))");
                (format!("Width*{chord}*COS(({kk}-1)*{e}/2)"), format!("Width*{chord}*SIN(({kk}-1)*{e}/2)"))
            } else {
                let a = format!("(2*PI()*{kk}/{sides})");
                (format!("Width*COS({a})"), format!("Width*SIN({a})"))
            }
        })
        .collect();
    fig.pen.path(polygon(&points));
}
