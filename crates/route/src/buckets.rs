//! The obstacles and the wires, in the buckets of a uniform grid (the layout of the engine's snap index: uniform cells, a list of big boxes every query looks at, and
//! each visit counted), and the bounded queries the search asks of them.
//!
//! Nothing here iterates a hash map: the buckets are a `BTreeMap`, so every answer is the same on every machine.

mod index;
mod leg;
mod obstacles;
mod slants;
mod wires;

pub use index::bucket_of;
pub use obstacles::{Obstacle, Obstacles, Query};
pub use wires::{Wire, Wires};

pub(crate) use leg::Leg;

use crate::geom::Rect;

/// The most bucket entries one query visits (a box in several buckets is an entry in each). A query that reaches it is cut, and says so. A question of the search about
/// the wires of its area looks at no more legs than this either.
pub const MAX_QUERY_VISITS: usize = 4_096;
/// The most entries one gather for the search's area visits: every box of the area, at most 2,048, a few buckets each, and every leg round it.
pub(crate) const MAX_AREA_VISITS: usize = 16_384;
/// The most buckets the extent of the legs is cut into along a side.
const MOST_BUCKETS_A_SIDE: u32 = 32;

/// The size of a bucket for boxes with these longer sides: twice the median, and never below a millionth.
fn cell_for(mut sides: Vec<f64>) -> f64 {
    sides.retain(|s| s.is_finite() && *s > 0.0);
    sides.sort_by(f64::total_cmp);
    let median = sides.get(sides.len() / 2).copied().unwrap_or(1.0);
    (2.0 * median).clamp(1.0e-6, 1.0e6)
}

/// The widest bucket for `count` legs: their extent over the root of their number, over [`MOST_BUCKETS_A_SIDE`] at most, so that on a page of long connectors no bucket
/// holds most of the page.
fn widest_bucket(extent: &Rect, count: usize) -> f64 {
    let across = u32::try_from(count.isqrt()).map_or(MOST_BUCKETS_A_SIDE, |root| root.clamp(1, MOST_BUCKETS_A_SIDE));
    extent.width().max(extent.height()) / f64::from(across)
}

/// Whether the buckets made for `built_for` entries are to be made again for the `live` there are now: four times as many, or a quarter.
fn outgrown(live: usize, built_for: usize) -> bool {
    live > built_for.saturating_mul(4).saturating_add(64) || (built_for > 64 && live.saturating_mul(4) < built_for)
}

#[cfg(kani)]
#[path = "../../../kani-tests/crates/route/src/buckets/kani_k9.rs"]
mod kani_k9;
