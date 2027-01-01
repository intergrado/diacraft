//! The lines of one link of the layers: the connectors between the same two shapes, whichever way they point, side by side across the flow.

/// The most lines of one pair of shapes that have lanes of their own. The rest lie on the first, so a thousand connectors between two shapes widen the drawing no more than these do.
const MOST: u32 = 64;

/// Where the lines of each link stand across the flow.
pub(super) struct Bundles {
    /// The room across the flow of each link: its lines side by side, or the room of its one label.
    pub(super) width: Vec<f64>,
    /// Whether a link holds more than one line.
    pub(super) shared: Vec<bool>,
    /// For each line, how far across from the middle of its link it runs, and the room its label has there: 0 for none, and for a line past [`MOST`].
    pub(super) lines: Vec<(f64, f64)>,
}

impl Bundles {
    /// The lines of `links` links, where `of` names the link of each line, `rooms` the room its label asks for, and `gap` is the space across the flow between two shapes.
    /// The lines of a link stand half that space apart, as two lanes of a layer do.
    pub(super) fn new(links: usize, of: &[(u32, bool)], rooms: &[f64], gap: f64) -> Bundles {
        let (mut width, mut count, mut first) = (vec![0.0_f64; links], vec![0_u32; links], vec![0.0_f64; links]);
        let mut lines = Vec::with_capacity(of.len());
        for (i, &(link, _)) in of.iter().enumerate() {
            let (link, room) = (link as usize, rooms.get(i).copied().unwrap_or(0.0));
            let n = count[link];
            // From the left edge of the link, for now.
            if n < MOST {
                let start = if n == 0 { 0.0 } else { width[link] + gap / 2.0 };
                lines.push((start + room / 2.0, room));
                width[link] = start + room;
                if n == 0 {
                    first[link] = room / 2.0;
                }
            } else {
                lines.push((first[link], 0.0));
            }
            count[link] = n.saturating_add(1);
        }
        for (&(link, _), line) in of.iter().zip(&mut lines) {
            line.0 -= width[link as usize] / 2.0;
        }
        Bundles { width, shared: count.iter().map(|&n| n > 1).collect(), lines }
    }
}
