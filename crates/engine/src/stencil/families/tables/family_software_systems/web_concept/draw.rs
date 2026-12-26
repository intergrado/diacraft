//! **Our own geometry of the 19 Conceptual Web Site Shapes**, written from the words about each look
//! (M18) and the points, handles and `User` rows it records (`facts.rs`).
//!
//! * Our rule: a page, an element and a pop-up are boxes; a group of pages or of elements is two of them, one `User.offset` behind the other; a site map node has a notch
//!   `User.notchsize` deep at its left end (small) or its top left corner (large).
//! * Our rule: the line-curve connector is an arc through its "Modify Curvature" handle, straight while `User.Straight` is true (Set As Straight Line).

use diacraft_doc::Cell;

use super::super::kit::{cloud, group, line, line_e, member_in, page, poly, rect};
use crate::stencil::family_general::figure::{E, Member, Path, Pen, UserValue, Z, f, h, mm, mm_member, w};
use crate::stencil::family_software_systems::look::Sys;

/// Draws the Conceptual Web Site master of `sys`.
pub(in crate::stencil) fn draw(sys: &Sys, p: &mut Pen) {
    match sys.facts.id {
        "conceptual-web-site.home-page" => {
            p.member(Member::new("Page", page(0.0, 0.0, 1.0, 1.0, 0.25)));
            p.member(member_in("House", house(), (0.25, 0.15, 0.75, 0.65)));
        }
        "conceptual-web-site.home" => {
            p.member(member_in("Roof", vec![poly(&[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0)])], (0.0, 0.6, 1.0, 1.0)));
            p.member(member_in("Walls", vec![rect(0.0, 0.0, 1.0, 1.0)], (0.12, 0.0, 0.88, 0.6)));
            p.member(member_in("Door", vec![rect(0.0, 0.0, 1.0, 1.0)], (0.42, 0.0, 0.58, 0.35)));
            p.member(member_in("Window", vec![rect(0.0, 0.0, 1.0, 1.0)], (0.62, 0.3, 0.78, 0.45)));
        }
        "conceptual-web-site.main-object" => {
            p.path(rounded_box());
            // Three times the outline of a web page, which tells the two apart.
            p.line_points(3.0 * 0.75);
        }
        "conceptual-web-site.group" => {
            let band = 6.0;
            p.path(rect(0.0, 0.0, 1.0, 1.0));
            let y = format!("Height-{}", mm(band));
            p.path(line_e(vec![(Z, f(y.clone())), (w(1.0), f(y))]));
            let g = |s: &str| group(s);
            let frame = [g("Width*0.5"), format!("{}-{}*0.5", g("Height"), mm_member(band)), g("Width"), mm_member(band)];
            let name = Member { frame: Some(frame), text: Some("Group"), ..Member::new("Name", vec![rect(0.0, 0.0, 1.0, 1.0).open().unlined()]) };
            p.member(name.text_size(12.0));
        }
        "conceptual-web-site.web-page" | "conceptual-web-site.page-element" => {
            p.path(if sys.look.rounding_in > 0.0 { rounded_box() } else { rect(0.0, 0.0, 1.0, 1.0) });
            if sys.facts.id.ends_with("element") {
                p.number("LinePattern", 2.0);
            }
        }
        "conceptual-web-site.page-group" => two_boxes(p, false),
        "conceptual-web-site.page-element-group" => two_boxes(p, true),
        "conceptual-web-site.pop-up" => {
            p.path(rounded_box());
            p.path(line(&[(0.0, 0.8), (1.0, 0.8)]));
        }
        "conceptual-web-site.form" => {
            p.member(Member::new("Form", vec![rect(0.0, 0.0, 1.0, 1.0)]));
            p.member(Member::new(
                "Fields",
                vec![line(&[(0.15, 0.78), (0.85, 0.78)]), line(&[(0.15, 0.58), (0.85, 0.58)]), rect(0.5, 0.15, 0.85, 0.35)],
            ));
        }
        "conceptual-web-site.small-site-map-node" => {
            let n = "User.notchsize";
            p.path(Path::polygon(vec![(Z, Z), (w(1.0), Z), (w(1.0), h(1.0)), (Z, h(1.0)), (f(n.to_owned()), h(0.5))]));
        }
        "conceptual-web-site.large-site-map-node" => {
            let n = "User.notchsize";
            p.path(Path::polygon(vec![
                (Z, Z),
                (w(1.0), Z),
                (w(1.0), h(1.0)),
                (f(n.to_owned()), h(1.0)),
                (f(n.to_owned()), f(format!("Height-{n}"))),
                (Z, f(format!("Height-{n}"))),
            ]));
        }
        "conceptual-web-site.cloud" => p.path(cloud(0.0, 0.0, 1.0, 1.0, 11)),
        "conceptual-web-site.page-jump" => {
            p.member(member_in("Page", page(0.0, 0.0, 1.0, 1.0, 0.3), (0.3, 0.0, 1.0, 0.75)));
            let arrow = Path::from(w(0.0), h(0.95)).arc((w(0.6), h(0.45)), (w(0.45), h(0.85)), E::N(1.0)).open();
            p.member(Member::new("Jump", vec![arrow, line(&[(0.42, 0.52), (0.6, 0.45), (0.62, 0.64)])]));
        }
        "conceptual-web-site.gateway" => {
            p.path(line(&[(0.0, 0.5), (1.0, 0.5)]));
            p.path(rect(0.4, 0.2, 0.6, 0.8).open());
            p.path(line(&[(0.5, 0.2), (0.5, 0.8)]));
        }
        "conceptual-web-site.1-way-data-connection" | "conceptual-web-site.2-way-data-connection" => p.path(line_e(vec![(Z, Z), (w(1.0), Z)])),
        "conceptual-web-site.line-curve-connector" => line_curve(p),
        _ => {}
    }
}

/// A box whose corners are rounded by the observed 0.125 inch (`Rounding`, M13), drawn so that every view of it draws the same.
fn rounded_box() -> Path {
    let r = mm(3.175);
    let k = 1.0 - std::f64::consts::FRAC_1_SQRT_2;
    let cut = format!("{r}*{}", crate::stencil::number_text(k));
    let (rx, ry) = (f(r.clone()), f(r.clone()));
    let (wr, hr) = (f(format!("Width-{r}")), f(format!("Height-{r}")));
    Path::from(rx.clone(), Z)
        .line(wr.clone(), Z)
        .arc((w(1.0), ry.clone()), (f(format!("Width-{cut}")), f(cut.clone())), E::N(1.0))
        .line(w(1.0), hr.clone())
        .arc((wr, h(1.0)), (f(format!("Width-{cut}")), f(format!("Height-{cut}"))), E::N(1.0))
        .line(rx.clone(), h(1.0))
        .arc((Z, hr), (f(cut.clone()), f(format!("Height-{cut}"))), E::N(1.0))
        .line(Z, ry)
        .arc((rx.clone(), Z), (f(cut.clone()), f(cut)), E::N(1.0))
        .line(rx, Z)
}

/// A small house in shares of its box.
pub(in crate::stencil) fn house() -> Vec<Path> {
    vec![poly(&[(0.1, 0.0), (0.9, 0.0), (0.9, 0.55), (0.5, 1.0), (0.1, 0.55)]), rect(0.42, 0.0, 0.58, 0.3)]
}

/// Two boxes, one `User.offset` behind and above the other, dashed for elements.
fn two_boxes(p: &mut Pen, dashes: bool) {
    let off = group("User.offset");
    let (gw, gh) = (group("Width"), group("Height"));
    let back = [format!("({gw}+{off})*0.5"), format!("({gh}+{off})*0.5"), format!("{gw}-{off}"), format!("{gh}-{off}")];
    let front = [format!("({gw}-{off})*0.5"), format!("({gh}-{off})*0.5"), format!("{gw}-{off}"), format!("{gh}-{off}")];
    for (name, frame) in [("Back", back), ("Front", front)] {
        let member = Member { frame: Some(frame), ..Member::new(name, vec![rect(0.0, 0.0, 1.0, 1.0)]) };
        p.member(if dashes { member.cell("LinePattern", Cell::with_formula("2", None)) } else { member });
    }
}

/// The line-curve connector.
pub(in crate::stencil) fn line_curve(p: &mut Pen) {
    p.user("Straight", UserValue::Flag(false));
    let (x, y) = (f(p.hx(0)), f(p.hy(0)));
    p.path(Path::from(Z, Z).arc((w(1.0), Z), (x, y), E::N(1.0)).open().hidden_when("User.Straight"));
    p.path(line_e(vec![(Z, Z), (w(1.0), Z)]).hidden_when("NOT(User.Straight)"));
}
