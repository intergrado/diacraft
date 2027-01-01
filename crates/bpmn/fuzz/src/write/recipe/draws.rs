//! Where a recipe puts its things: the pages, the boxes and the lines, whose numbers may stand in a file but need make no sense.

use diacraft_bpmn::write::model::{Bounds, Diagram, Edge, Key, Look, Shape, Text};

use super::Recipe;

/// The limit of a place on both sides is among them, and numbers that are not written as they are.
const PLACES: [f64; 10] = [0.0, 1.0, 96.5, -7.25, 0.000_4, 300.0, 1_000_000.0, -1_000_000.0, -0.0, 1.0 / 3.0];
const SIZES: [(f64, f64); 7] = [(80.0, 60.0), (30.0, 30.0), (400.0, 200.0), (0.0, 0.0), (-1.0, 5.0), (0.000_1, 9.0), (1_000_000.0, 1_000_000.0)];
const RESOLUTIONS: [f64; 6] = [96.0, 72.5, 1.0, 0.0, -3.0, 1_000_000_000.0];

impl Recipe<'_> {
    /// A diagram on which nothing is drawn yet.
    pub(super) fn diagram(&mut self) -> Option<Diagram> {
        let (name, documentation) = (self.word()?, self.word()?);
        let (resolution, page) = (self.bytes.one_of(&RESOLUTIONS)?, self.bounds()?);
        Some(Diagram { name, documentation, resolution, page, shapes: Vec::new(), edges: Vec::new() })
    }

    /// Draws the thing of `of` on the page at `page`.
    pub(super) fn draw(&mut self, page: usize, of: Key, is_expanded: Option<bool>) -> Option<()> {
        let (bounds, label, look, says) = (self.bounds()?, self.label()?, self.look()?, self.bytes.byte()?);
        let answer = |says: u8| [None, Some(true), Some(false)].get(usize::from(says % 3)).copied().flatten();
        let shape = Shape { of, bounds, is_horizontal: answer(says), is_expanded, has_marker: answer(says / 3), label, look };
        self.file.pages.get_mut(page)?.diagram.shapes.push(shape);
        Some(())
    }

    /// The line of `key`, which no page draws yet.
    pub(super) fn line(&mut self, key: Key) -> Option<Edge> {
        let mut points = vec![self.point()?, self.point()?];
        for _ in 0..self.bytes.below(3)? {
            points.push(self.point()?);
        }
        let (label, look) = (self.label()?, self.look()?);
        Some(Edge { key, names_element: true, points, from: None, to: None, is_initiating: None, name: Text::default(), label, look })
    }

    /// Draws `line` on the page at `page`.
    pub(super) fn trace(&mut self, page: usize, line: Edge) -> Option<()> {
        self.file.pages.get_mut(page)?.diagram.edges.push(line);
        Some(())
    }

    fn point(&mut self) -> Option<(f64, f64)> {
        Some((self.bytes.one_of(&PLACES)?, self.bytes.one_of(&PLACES)?))
    }

    fn bounds(&mut self) -> Option<Bounds> {
        let ((x, y), (width, height)) = (self.point()?, self.bytes.one_of(&SIZES)?);
        Some(Bounds { x, y, width, height })
    }

    /// A label or none, and its box or none.
    fn label(&mut self) -> Option<Option<Option<Bounds>>> {
        Some(match self.bytes.byte()? % 3 {
            0 => None,
            1 => Some(None),
            _ => Some(Some(self.bounds()?)),
        })
    }

    fn look(&mut self) -> Option<Look> {
        let says = self.bytes.byte()?;
        let color = |bit: u8| (says & bit != 0).then_some([says, 0, 255]);
        Some(Look { fill: color(1), line: color(2), text: color(4) })
    }
}
