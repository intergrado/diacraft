//! The order the shapes of a list are drawn in: which of the paired shapes the file puts before or behind the others.

use diacraft_doc::ShapeList;

use super::super::class::Class;
use super::super::meter::Stop;
use super::Compare;
use super::parts::Places;

impl Compare<'_, '_> {
    /// Counts as shapes the pairs of one list, `before` of the drawing, that the file draws in another order: all but the longest run whose places in the file rise as they do in the drawing.
    ///
    /// **A save into the drawing's own `.odg` is not asked**: its shapes are paired by place where the file holds as many, and by numbers that are places where it does not, so no
    /// order can be read from the pairs; a shape that moved in such a file differs in its cells.
    pub(super) fn drawn_order(&mut self, before: &ShapeList, pairs: &[Places]) -> Result<(), Stop> {
        // A list in the drawing's order is told by one pass, which the step of each pair of the walk covers.
        let live = || pairs.iter().filter(|(at, _)| before.get(*at).is_some_and(|shape| !shape.del)).copied();
        if self.splice.is_some() || live().is_sorted_by(|a, b| a.0 < b.0 && a.1 < b.1) {
            return Ok(());
        }
        // A step for each pair to sort it and one to place it.
        self.step(pairs.len().saturating_mul(2))?;
        let mut places: Vec<(usize, usize)> = live().collect();
        places.sort_unstable();
        // For each length of a rising run, the lowest place in the file that ends one.
        let mut ends: Vec<usize> = Vec::with_capacity(places.len());
        for &(_, place) in &places {
            let at = ends.partition_point(|end| *end < place);
            match ends.get_mut(at) {
                Some(end) => *end = place,
                None => ends.push(place),
            }
        }
        let moved = places.len().saturating_sub(ends.len());
        self.count(Class::Shapes, u64::try_from(moved).unwrap_or(u64::MAX), || {
            format!("{moved} shapes are drawn before or behind others than in the drawing")
        });
        Ok(())
    }
}
