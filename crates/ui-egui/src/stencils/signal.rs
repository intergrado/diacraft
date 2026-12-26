//! The tile of a line whose pattern is a master (`LinePattern` 254: a signal line with its slashes, circles or waves).

use super::outside::outside;
use super::page_paths::{PagePath, page_paths};
use super::{Accents, Figure, MAX_TILE_POINTS, Pen, closes, cut_to, tile_figure};
use crate::edit::geom::{P, bounds_of};
use crate::edit::scene::{Item, Scene};

/// The number of a pattern that is a master.
const A_MASTER: u8 = 254;

/// The figure of the one-dimensional shape `line`, alone on `scene`'s page and drawn in `frame`, with the marks the page puts along it: what the page draws, in the thin pen, for the marks stand close
/// on a tile. `None` for a line of any other pattern, and one of which the page draws nothing.
pub(super) fn drawn_with_marks(scene: &Scene, line: &Item, frame: (P, P)) -> Option<Figure> {
    if line.dress.pattern != A_MASTER {
        return None;
    }
    let mut paths = uncovered(page_paths(scene, frame));
    let around = bounds_of(paths.iter().flat_map(|one| &one.points))?;
    let longest = (around.1.0 - around.0.0).max(around.1.1 - around.0.1);
    // The solid marks go last, so that their places among the figure's areas are known.
    let solid_from = paths.iter().filter(|one| !(one.filled && one.dark) && closes(&one.points, longest)).count();
    paths.sort_by_key(|one| one.filled && one.dark);
    let points = cut_to(paths.into_iter().map(|one| one.points).collect(), MAX_TILE_POINTS);
    let mut figure = tile_figure(around, &points, None, false)?;
    figure.accents = Accents { solid: (solid_from..figure.areas.len()).collect(), pen: Pen::Thin, ..Accents::default() };
    Some(figure)
}

/// What is seen of `paths`, which lie over one another in this order. **The page breaks a line by white areas laid over it**, and sets a ring on one that hides the line inside it. A picture of
/// lines draws no such area: it draws the lines without the stretches that lie under one.
fn uncovered(paths: Vec<PagePath>) -> Vec<PagePath> {
    let mut seen: Vec<PagePath> = Vec::with_capacity(paths.len());
    for over in paths {
        if !over.filled || over.dark {
            seen.push(over);
        } else if over.covers {
            let left = |one: PagePath| -> Vec<PagePath> {
                if one.filled {
                    return vec![one];
                }
                outside(&one.points, &over.points).into_iter().map(|points| PagePath { points, ..one }).collect()
            };
            seen = seen.into_iter().flat_map(left).collect();
        }
    }
    seen
}
