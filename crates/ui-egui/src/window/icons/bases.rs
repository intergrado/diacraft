//! Which strokes and fills each base drawing is, one function a family.

use super::{Base, P, Pen, drawings, effects, hand_drawn};

pub(super) fn draw_base(pen: &Pen<'_>, base: Base) {
    match base {
        Base::Page | Base::Pages | Base::Clipboard | Base::Scissors | Base::Brush | Base::Pointer | Base::Connector => draw_basic(pen, base),
        Base::TextA
        | Base::TextBlock
        | Base::Bold
        | Base::Italic
        | Base::Underline
        | Base::Strike
        | Base::FontUp
        | Base::FontDown
        | Base::CaseAa
        | Base::FontColor
        | Base::Symbol
        | Base::Mark => draw_type(pen, base),
        Base::Bullets
        | Base::TextLeft
        | Base::TextCenter
        | Base::TextRight
        | Base::TextJustify
        | Base::TextTop
        | Base::TextMiddle
        | Base::TextBottom
        | Base::IndentLess
        | Base::IndentMore
        | Base::TextTurn
        | Base::ArrowLeft
        | Base::ArrowRight => draw_lines(pen, base),
        Base::Rect
        | Base::Ellipse
        | Base::Line
        | Base::Freeform
        | Base::Arc
        | Base::Pencil
        | Base::Dot
        | Base::Triangle
        | Base::Diamond
        | Base::Pentagon
        | Base::Hexagon
        | Base::Octagon
        | Base::RightTriangle
        | Base::Parallelogram
        | Base::Trapezoid
        | Base::Cross
        | Base::Arrow
        | Base::Cylinder
        | Base::Star
        | Base::Square
        | Base::Circle => draw_shapes(pen, base),
        Base::Undo
        | Base::Redo
        | Base::Save
        | Base::FolderOpen
        | Base::Collapse
        | Base::Refresh
        | Base::Play
        | Base::Help
        | Base::Person
        | Base::Plus
        | Base::Minus => draw_app(pen, base),
        _ => draw_misc(pen, base),
    }
}

fn draw_basic(pen: &Pen<'_>, base: Base) {
    match base {
        Base::Page => {
            pen.poly(&[(0.22, 0.08), (0.62, 0.08), (0.8, 0.26), (0.8, 0.92), (0.22, 0.92)], pen.fill);
            pen.path(&[(0.62, 0.08), (0.62, 0.26), (0.8, 0.26)]);
            pen.line((0.32, 0.5), (0.7, 0.5));
            pen.line((0.32, 0.66), (0.7, 0.66));
        }
        Base::Pages => {
            pen.rect((0.12, 0.22), (0.58, 0.92), pen.fill);
            pen.rect((0.38, 0.08), (0.88, 0.78), pen.fill);
            pen.line((0.5, 0.28), (0.78, 0.28));
            pen.line((0.5, 0.42), (0.78, 0.42));
        }
        Base::Clipboard => {
            pen.rect((0.2, 0.14), (0.8, 0.92), pen.fill);
            pen.acc_rect((0.36, 0.06), (0.64, 0.26));
            pen.line((0.32, 0.5), (0.68, 0.5));
            pen.line((0.32, 0.66), (0.68, 0.66));
        }
        Base::Scissors => {
            pen.line((0.3, 0.08), (0.64, 0.66));
            pen.line((0.7, 0.08), (0.36, 0.66));
            pen.circle((0.3, 0.8), 0.1, pen.fill);
            pen.circle((0.7, 0.8), 0.1, pen.fill);
        }
        Base::Brush => {
            pen.acc_rect((0.14, 0.1), (0.7, 0.34));
            pen.line((0.7, 0.22), (0.86, 0.22));
            pen.path(&[(0.86, 0.22), (0.86, 0.5), (0.5, 0.5), (0.5, 0.62)]);
            pen.rect((0.42, 0.62), (0.58, 0.92), pen.fill);
        }
        Base::Pointer => {
            pen.poly(&[(0.26, 0.08), (0.26, 0.82), (0.44, 0.65), (0.57, 0.92), (0.68, 0.86), (0.55, 0.6), (0.78, 0.6)], pen.fill);
        }
        _ => {
            pen.rect((0.08, 0.12), (0.38, 0.4), pen.fill);
            pen.rect((0.62, 0.6), (0.92, 0.88), pen.fill);
            pen.acc_path(&[(0.38, 0.26), (0.77, 0.26), (0.77, 0.6)]);
        }
    }
}

fn draw_type(pen: &Pen<'_>, base: Base) {
    let c = (0.5, 0.5);
    match base {
        Base::TextA => pen.text(c, "A", 0.86, pen.ink),
        Base::TextBlock => {
            pen.dashed((0.08, 0.22), (0.92, 0.78));
            pen.text(c, "A", 0.5, pen.ink);
        }
        Base::Bold => {
            pen.text((0.5, 0.5), "B", 0.9, pen.ink);
            pen.text((0.54, 0.5), "B", 0.9, pen.ink);
        }
        Base::Italic => {
            pen.line((0.4, 0.88), (0.64, 0.12));
            pen.line((0.32, 0.88), (0.48, 0.88));
            pen.line((0.56, 0.12), (0.72, 0.12));
        }
        Base::Underline => {
            pen.text((0.5, 0.42), "U", 0.78, pen.ink);
            pen.line((0.2, 0.88), (0.8, 0.88));
        }
        Base::Strike => {
            pen.text((0.5, 0.5), "S", 0.8, pen.ink);
            pen.line((0.16, 0.52), (0.84, 0.52));
        }
        Base::FontUp => {
            pen.text((0.4, 0.58), "A", 0.78, pen.ink);
            pen.acc_path(&[(0.72, 0.4), (0.84, 0.24), (0.96, 0.4)]);
        }
        Base::FontDown => {
            pen.text((0.4, 0.5), "A", 0.62, pen.ink);
            pen.acc_path(&[(0.72, 0.64), (0.84, 0.8), (0.96, 0.64)]);
        }
        Base::CaseAa => {
            pen.text((0.34, 0.5), "A", 0.78, pen.ink);
            pen.text((0.74, 0.58), "a", 0.58, pen.ink);
        }
        Base::FontColor => {
            pen.text((0.5, 0.42), "A", 0.78, pen.ink);
            pen.acc_rect((0.16, 0.8), (0.84, 0.94));
        }
        Base::Symbol => pen.text(c, "\u{03a9}", 0.86, pen.ink),
        _ => {
            pen.text(c, "#", 0.86, pen.ink);
        }
    }
}

fn draw_lines(pen: &Pen<'_>, base: Base) {
    let bars = |xs: [(f32, f32); 4]| {
        for (i, (a, b)) in xs.iter().enumerate() {
            let y = 0.22 + 0.19 * i as f32;
            pen.line((*a, y), (*b, y));
        }
    };
    match base {
        Base::TextLeft => bars([(0.14, 0.86), (0.14, 0.62), (0.14, 0.86), (0.14, 0.5)]),
        Base::TextCenter => bars([(0.14, 0.86), (0.26, 0.74), (0.14, 0.86), (0.3, 0.7)]),
        Base::TextRight => bars([(0.14, 0.86), (0.38, 0.86), (0.14, 0.86), (0.5, 0.86)]),
        Base::TextJustify => bars([(0.14, 0.86), (0.14, 0.86), (0.14, 0.86), (0.14, 0.86)]),
        Base::TextTop | Base::TextMiddle | Base::TextBottom => {
            let y = match base {
                Base::TextTop => 0.18,
                Base::TextMiddle => 0.5,
                _ => 0.82,
            };
            pen.rect((0.12, 0.08), (0.88, 0.92), pen.fill);
            pen.acc_line((0.26, y), (0.74, y));
            pen.acc_line((0.3, y + if y < 0.5 { 0.14 } else { -0.14 }), (0.7, y + if y < 0.5 { 0.14 } else { -0.14 }));
        }
        Base::Bullets => {
            for i in 0..3 {
                let y = 0.22 + 0.28 * i as f32;
                pen.acc_circle((0.18, y), 0.06);
                pen.line((0.36, y), (0.88, y));
            }
        }
        Base::IndentLess | Base::IndentMore => {
            let a = if base == Base::IndentLess { 0.32 } else { 0.12 };
            pen.line((0.5, 0.18), (0.9, 0.18));
            pen.line((0.5, 0.5), (0.9, 0.5));
            pen.line((0.5, 0.82), (0.9, 0.82));
            pen.acc_line((a, 0.5), (a + 0.2, 0.5));
            pen.acc_path(&[
                (a + if base == Base::IndentLess { 0.06 } else { 0.14 }, 0.4),
                (if base == Base::IndentLess { a } else { a + 0.2 }, 0.5),
                (a + if base == Base::IndentLess { 0.06 } else { 0.14 }, 0.6),
            ]);
        }
        Base::TextTurn => {
            pen.text((0.4, 0.5), "A", 0.7, pen.ink);
            pen.acc_path(&[(0.78, 0.2), (0.9, 0.5), (0.78, 0.8)]);
        }
        Base::ArrowLeft | Base::ArrowRight => {
            let (a, b) = if base == Base::ArrowLeft { (0.84, 0.16) } else { (0.16, 0.84) };
            pen.line((a, 0.5), (b, 0.5));
            let d = if base == Base::ArrowLeft { 0.16 } else { -0.16 };
            pen.path(&[(b + d, 0.32), (b, 0.5), (b + d, 0.68)]);
        }
        _ => {}
    }
}

pub(super) fn draw_shapes(pen: &Pen<'_>, base: Base) {
    match base {
        Base::Rect => pen.rect((0.1, 0.2), (0.9, 0.8), pen.fill),
        Base::Square => pen.rect((0.2, 0.2), (0.8, 0.8), pen.fill),
        Base::Circle => {
            let pts = pen.ellipse_pts((0.5, 0.5), 0.36, 0.36, 0.0, std::f32::consts::TAU);
            pen.poly(&pts, pen.fill);
        }
        Base::Ellipse => {
            let pts = pen.ellipse_pts((0.5, 0.5), 0.4, 0.3, 0.0, std::f32::consts::TAU);
            pen.poly(&pts, pen.fill);
        }
        Base::Line => pen.line((0.12, 0.88), (0.88, 0.12)),
        Base::Freeform => pen.path(&[(0.1, 0.7), (0.26, 0.3), (0.42, 0.7), (0.58, 0.3), (0.74, 0.7), (0.9, 0.3)]),
        Base::Arc => {
            let pts = pen.ellipse_pts((0.12, 0.88), 0.76, 0.76, -std::f32::consts::FRAC_PI_2, 0.0);
            pen.path(&pts);
        }
        Base::Pencil => {
            pen.poly(&[(0.7, 0.08), (0.92, 0.3), (0.34, 0.88), (0.1, 0.9), (0.12, 0.66)], pen.fill);
            pen.acc_line((0.58, 0.2), (0.8, 0.42));
        }
        Base::Dot => {
            pen.line((0.5, 0.1), (0.5, 0.9));
            pen.line((0.1, 0.5), (0.9, 0.5));
            pen.acc_circle((0.5, 0.5), 0.1);
        }
        Base::Triangle => pen.poly(&[(0.5, 0.1), (0.92, 0.86), (0.08, 0.86)], pen.fill),
        Base::RightTriangle => pen.poly(&[(0.14, 0.12), (0.14, 0.86), (0.88, 0.86)], pen.fill),
        Base::Diamond => pen.poly(&[(0.5, 0.06), (0.92, 0.5), (0.5, 0.94), (0.08, 0.5)], pen.fill),
        Base::Pentagon => pen.poly(&[(0.5, 0.08), (0.92, 0.4), (0.76, 0.88), (0.24, 0.88), (0.08, 0.4)], pen.fill),
        Base::Hexagon => pen.poly(&[(0.26, 0.14), (0.74, 0.14), (0.94, 0.5), (0.74, 0.86), (0.26, 0.86), (0.06, 0.5)], pen.fill),
        Base::Octagon => {
            pen.poly(&[(0.32, 0.08), (0.68, 0.08), (0.92, 0.32), (0.92, 0.68), (0.68, 0.92), (0.32, 0.92), (0.08, 0.68), (0.08, 0.32)], pen.fill)
        }
        Base::Parallelogram => pen.poly(&[(0.3, 0.2), (0.94, 0.2), (0.7, 0.8), (0.06, 0.8)], pen.fill),
        Base::Trapezoid => pen.poly(&[(0.28, 0.2), (0.72, 0.2), (0.94, 0.8), (0.06, 0.8)], pen.fill),
        Base::Cross => pen.poly(
            &[
                (0.34, 0.08),
                (0.66, 0.08),
                (0.66, 0.34),
                (0.92, 0.34),
                (0.92, 0.66),
                (0.66, 0.66),
                (0.66, 0.92),
                (0.34, 0.92),
                (0.34, 0.66),
                (0.08, 0.66),
                (0.08, 0.34),
                (0.34, 0.34),
            ],
            pen.fill,
        ),
        Base::Arrow => pen.poly(&[(0.08, 0.36), (0.56, 0.36), (0.56, 0.14), (0.94, 0.5), (0.56, 0.86), (0.56, 0.64), (0.08, 0.64)], pen.fill),
        Base::Cylinder => {
            let top = pen.ellipse_pts((0.5, 0.22), 0.38, 0.13, 0.0, std::f32::consts::TAU);
            pen.poly(&top, pen.fill);
            pen.line((0.12, 0.22), (0.12, 0.78));
            pen.line((0.88, 0.22), (0.88, 0.78));
            let bottom = pen.ellipse_pts((0.5, 0.78), 0.38, 0.13, 0.0, std::f32::consts::PI);
            pen.path(&bottom);
        }
        Base::Star => {
            let mut v = Vec::new();
            for i in 0..10 {
                let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                let r = if i % 2 == 0 { 0.42 } else { 0.18 };
                v.push((0.5 + r * a.cos(), 0.52 + r * a.sin()));
            }
            pen.poly(&v, pen.fill);
        }
        _ => {}
    }
}

fn draw_app(pen: &Pen<'_>, base: Base) {
    match base {
        Base::Undo | Base::Redo => {
            let flip = base == Base::Redo;
            let x = |v: f32| if flip { 1.0 - v } else { v };
            let arc: Vec<P> = pen
                .ellipse_pts((0.5, 0.62), 0.32, 0.3, std::f32::consts::PI, std::f32::consts::TAU * 0.95)
                .into_iter()
                .map(|(a, b)| (x(a), b))
                .collect();
            pen.path(&arc);
            pen.path(&[(x(0.18), 0.4), (x(0.18), 0.64), (x(0.42), 0.64)]);
        }
        Base::Save => {
            pen.poly(&[(0.12, 0.12), (0.76, 0.12), (0.88, 0.24), (0.88, 0.88), (0.12, 0.88)], pen.fill);
            pen.rect((0.3, 0.12), (0.64, 0.38), pen.fill);
            pen.acc_rect((0.28, 0.58), (0.72, 0.88));
        }
        Base::FolderOpen => {
            pen.poly(&[(0.08, 0.2), (0.38, 0.2), (0.46, 0.3), (0.86, 0.3), (0.86, 0.84), (0.08, 0.84)], pen.fill);
            pen.line((0.08, 0.5), (0.86, 0.5));
        }
        Base::Collapse => pen.path(&[(0.2, 0.62), (0.5, 0.34), (0.8, 0.62)]),
        Base::Plus | Base::Minus => {
            pen.circle((0.5, 0.5), 0.4, pen.fill);
            pen.line((0.28, 0.5), (0.72, 0.5));
            if base == Base::Plus {
                pen.line((0.5, 0.28), (0.5, 0.72));
            }
        }
        Base::Refresh => {
            let arc = pen.ellipse_pts((0.5, 0.5), 0.34, 0.34, 0.3, std::f32::consts::TAU - 0.5);
            pen.path(&arc);
            pen.acc_path(&[(0.74, 0.1), (0.8, 0.34), (0.56, 0.34)]);
        }
        Base::Play => pen.poly(&[(0.28, 0.14), (0.28, 0.86), (0.84, 0.5)], pen.fill),
        Base::Help => {
            pen.circle((0.5, 0.5), 0.4, pen.fill);
            pen.text((0.5, 0.52), "?", 0.7, pen.ink);
        }
        _ => {
            pen.circle((0.5, 0.32), 0.18, pen.fill);
            let body = pen.ellipse_pts((0.5, 0.98), 0.36, 0.4, std::f32::consts::PI, std::f32::consts::TAU);
            pen.path(&body);
        }
    }
}

fn draw_misc(pen: &Pen<'_>, base: Base) {
    match base {
        Base::PagePortrait => drawings::page_portrait(pen),
        Base::PageLandscape => drawings::page_landscape(pen),
        Base::Printer => drawings::printer(pen),
        Base::Swatches => drawings::swatches(pen),
        Base::Bucket => drawings::bucket(pen),
        Base::PenLine => drawings::pen_line(pen),
        Base::Shadow => drawings::shadow(pen),
        Base::Align => drawings::align(pen),
        Base::Move => drawings::move_arrows(pen),
        Base::Front | Base::Back => drawings::front_back(pen, base),
        Base::Group => drawings::group(pen),
        Base::Swap => drawings::swap(pen),
        Base::Magnifier => drawings::magnifier(pen),
        Base::Layers => drawings::layers(pen),
        Base::Select => drawings::select(pen),
        Base::Picture => drawings::picture(pen),
        Base::Chart => drawings::chart(pen),
        Base::Container => drawings::container(pen),
        Base::Callout | Base::Bubble => drawings::callout_bubble(pen),
        Base::Link => drawings::link(pen),
        Base::Palette => drawings::palette(pen),
        Base::Resize => drawings::resize(pen),
        _ => draw_misc_more(pen, base),
    }
}

fn draw_misc_more(pen: &Pen<'_>, base: Base) {
    match base {
        Base::Gear => drawings::gear(pen),
        Base::Window => drawings::window(pen),
        Base::Eye => drawings::eye(pen),
        Base::Fit => drawings::fit(pen),
        Base::Spelling => drawings::spelling(pen),
        Base::Book => drawings::book(pen),
        Base::Globe => drawings::globe(pen),
        Base::Ruler => drawings::ruler(pen),
        Base::Grid => drawings::grid(pen),
        Base::Magnet => drawings::magnet(pen),
        Base::Database => drawings::database(pen),
        Base::Table => drawings::table(pen),
        Base::Pause => drawings::pause(pen),
        Base::Stop => pen.rect((0.2, 0.2), (0.8, 0.8), pen.fill),
        Base::TurnLeft | Base::TurnRight => drawings::turn_left_right(pen, base),
        Base::AlignCenter => drawings::align_center(pen),
        Base::AlignRight => drawings::align_right(pen),
        Base::AlignTop => drawings::align_top(pen),
        Base::AlignMiddle => drawings::align_middle(pen),
        Base::AlignBottom => drawings::align_bottom(pen),
        Base::FlipH => drawings::flip_h(pen),
        Base::FlipV => drawings::flip_v(pen),
        Base::Reflection | Base::Glow | Base::SoftEdges | Base::Bevel | Base::Rotation3d => effects::draw(pen, base),
        Base::HandDrawn => hand_drawn::draw(pen),
        _ => {
            // A plain rounded tile for a control with no drawing of its own.
            pen.rect((0.14, 0.14), (0.86, 0.86), pen.fill);
            pen.acc_circle((0.5, 0.5), 0.1);
        }
    }
}
