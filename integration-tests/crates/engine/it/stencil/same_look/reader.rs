//! Reads what a drop draws from the shapes it made: their places, their shown `Geometry` and line ends, and the way it is written.

use diacraft_calc::{Budget, EvalCtx, EvalOptions, Locator};
use diacraft_doc::{CellAddr, Document, FormulaSlot, Member, Resolver, SectionKey, ShapeRef, SheetRef};
use diacraft_engine::draw::worked::Worked;
use diacraft_geom::kurbo::{Affine, PathEl, Size};
use diacraft_geom::{build_paths, is_closed};

use super::drawing::{Drawing, Stroke};
use super::written::Written;

/// The most shapes of one drop that are read: a figure past it is a mistake of the test, not a drawing.
const MAX_SHAPES: usize = 4096;

/// The steps a drawing's references may cost: far more than a figure needs.
const LOCATE_STEPS: u64 = 1_000_000;

/// The shapes of a drop and their members, the master's own first, in preorder.
pub(super) struct Reader<'d> {
    doc: &'d Document,
    pub(super) res: Resolver<'d>,
    pub(super) worked: Worked<'d>,
    pub(super) shapes: Vec<Placed>,
}

/// One of the shapes read: where it is, and the way from its own coordinates to those of the page.
pub(super) struct Placed {
    pub(super) at: ShapeRef,
    pub(super) to_page: Affine,
}

/// A `Geometry` section that draws something: which, and whether it fills and draws a line.
pub(super) struct Shown {
    pub(super) key: SectionKey,
    pub(super) fill: bool,
    pub(super) line: bool,
}

impl<'d> Reader<'d> {
    /// Reads the shapes of `made` and their members. `made` holds the master's own shape first.
    pub(super) fn new(doc: &'d Document, made: &[ShapeRef]) -> Reader<'d> {
        let mut reader = Reader { doc, res: Resolver::new(doc), worked: Worked::new(doc), shapes: Vec::new() };
        let mut stack: Vec<(ShapeRef, Affine)> = made.iter().rev().map(|at| (at.clone(), Affine::IDENTITY)).collect();
        while let Some((at, parent)) = stack.pop() {
            assert!(reader.shapes.len() < MAX_SHAPES, "more than {MAX_SHAPES} shapes in one drop");
            let to_page = parent * reader.place(&SheetRef::Shape(at.clone()));
            let members = reader.res.effective_members(&at).unwrap_or_default();
            for member in members.into_iter().rev() {
                let (Member::Local(child) | Member::Omitted(child)) = member;
                stack.push((child, to_page));
            }
            reader.shapes.push(Placed { at, to_page });
        }
        reader
    }

    /// What the shapes draw.
    pub(super) fn drawing(&self) -> Drawing {
        let Some(top) = self.shapes.first() else { return Drawing::default() };
        let to_top = self.to_top_box(top);
        let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::with_steps(LOCATE_STEPS));
        let mut written = Written::new(self, Locator::new(self.doc, &mut ctx));
        let mut strokes = Vec::new();
        let mut ends = Vec::new();
        for (index, shape) in self.shapes.iter().enumerate() {
            let sheet = SheetRef::Shape(shape.at.clone());
            if index > 0 {
                written.placement(index, &sheet);
            }
            let size = Size::new(self.number(&sheet, &CellAddr::direct("Width")), self.number(&sheet, &CellAddr::direct("Height")));
            let (mut lines, mut fills, mut open) = (false, false, false);
            for shown in self.shown(&sheet) {
                let path = self.path(&sheet, &shown.key, size);
                if path.is_empty() {
                    continue;
                }
                lines |= shown.line;
                fills |= shown.fill;
                open |= shown.line && has_open_run(&path);
                written.section(index, &sheet, &shown);
                let from_shape = to_top * shape.to_page;
                strokes.push(Stroke { fill: shown.fill, line: shown.line, path: path.into_iter().map(|el| from_shape * el).collect() });
            }
            ends.extend(self.ends(&sheet, lines, fills, open));
            ends.extend(self.picture(&shape.at));
        }
        ends.sort();
        Drawing::new(strokes, ends.clone(), written.finish(&ends))
    }

    /// The number the cell at `addr` of `sheet` holds, 0 for a cell that holds none.
    pub(super) fn number(&self, sheet: &SheetRef, addr: &CellAddr) -> f64 {
        self.worked.number_at(&self.res, sheet, addr).unwrap_or(0.0)
    }

    /// The sections of `sheet` that are shown and draw something.
    pub(super) fn shown(&self, sheet: &SheetRef) -> Vec<Shown> {
        let keys = self.res.effective_sections(sheet, "Geometry").unwrap_or_default();
        let flag = |ix, name| self.number(sheet, &CellAddr::in_section("Geometry", ix, name)) != 0.0;
        keys.into_iter()
            .filter(|key| !flag(key.ix, "NoShow"))
            .map(|key| Shown { fill: !flag(key.ix, "NoFill"), line: !flag(key.ix, "NoLine"), key })
            .filter(|shown| shown.fill || shown.line)
            .collect()
    }

    /// The path the rows of the section `key` draw, in the shape's own coordinates.
    fn path(&self, sheet: &SheetRef, key: &SectionKey, size: Size) -> Vec<PathEl> {
        let rows = self.res.effective_rows(sheet, key).unwrap_or_default();
        let (rows, _) = self.worked.geom_rows(sheet, key, &rows);
        let built = build_paths(&rows, size).unwrap_or_else(|e| panic!("a section cannot be drawn: {e}"));
        built.stroke.elements().to_vec()
    }

    /// The way from page coordinates to shares of the box of the shape `top`: a shape with no height takes the shares of its length for both.
    fn to_top_box(&self, top: &Placed) -> Affine {
        let sheet = SheetRef::Shape(top.at.clone());
        let width = self.number(&sheet, &CellAddr::direct("Width"));
        let height = self.number(&sheet, &CellAddr::direct("Height"));
        let flat = |side: f64| side.abs() < 1e-9;
        let across = if !flat(width) {
            width
        } else if !flat(height) {
            height
        } else {
            1.0
        };
        let up = if !flat(height) { height } else { across };
        Affine::scale_non_uniform(across.recip(), up.recip()) * top.to_page.inverse()
    }

    /// The way from the coordinates of the shape of `sheet` to those of its parent (`PinX`, `PinY`, `Angle`, flips).
    fn place(&self, sheet: &SheetRef) -> Affine {
        let n = |name: &str| self.number(sheet, &CellAddr::direct(name));
        let mirror = |name: &str| if n(name) == 0.0 { 1.0 } else { -1.0 };
        Affine::translate((n("PinX"), n("PinY")))
            * Affine::rotate(n("Angle"))
            * Affine::scale_non_uniform(mirror("FlipX"), mirror("FlipY"))
            * Affine::translate((-n("LocPinX"), -n("LocPinY")))
    }

    /// The formula of the cell at `addr` of `sheet` where it calls `USE`: a custom pattern or line end.
    fn used(&self, sheet: &SheetRef, addr: &CellAddr) -> Option<String> {
        let found = self.res.resolve(sheet, addr)?;
        match &found.formula.cell?.formula {
            FormulaSlot::Local(f) if f.source.to_ascii_uppercase().contains("USE(") => Some(f.source.to_string()),
            _ => None,
        }
    }

    /// The line ends of a shape that draws an open line, and the custom patterns of what it draws and fills.
    fn ends(&self, sheet: &SheetRef, lines: bool, fills: bool, open: bool) -> Vec<String> {
        let mut found = Vec::new();
        if open {
            for name in ["BeginArrow", "EndArrow"] {
                let addr = CellAddr::direct(name);
                let number = self.number(sheet, &addr);
                if let Some(pattern) = self.used(sheet, &addr) {
                    found.push(format!("{name} {pattern}"));
                } else if number != 0.0 {
                    found.push(format!("{name} {number:.0}"));
                }
            }
        }
        for (drawn, name) in [(lines, "LinePattern"), (fills, "FillPattern")] {
            if drawn && let Some(pattern) = self.used(sheet, &CellAddr::direct(name)) {
                found.push(format!("{name} {pattern}"));
            }
        }
        found
    }

    /// The picture a shape shows, by a hash of its bytes.
    fn picture(&self, at: &ShapeRef) -> Option<String> {
        let picture = self.res.shape(at)?.foreign.as_ref()?.picture.clone()?;
        Some(format!("picture {} {:08x}", picture.bytes.len(), super::facts::hash(&picture.bytes)))
    }
}

/// Whether a run of `path` ends elsewhere than it starts, so that line ends are drawn on it.
fn has_open_run(path: &[PathEl]) -> bool {
    let mut run: Option<(diacraft_geom::kurbo::Point, diacraft_geom::kurbo::Point)> = None;
    let mut open = false;
    for el in path {
        match *el {
            PathEl::MoveTo(p) => {
                open |= run.is_some_and(|(start, end)| !is_closed(start, end));
                run = Some((p, p));
            }
            PathEl::ClosePath => run = None,
            PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => {
                if let Some((_, end)) = run.as_mut() {
                    *end = p;
                }
            }
        }
    }
    open || run.is_some_and(|(start, end)| !is_closed(start, end))
}
