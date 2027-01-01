//! The scroll bars of the drawing window, the keys that scroll it and the scrolling of a drag held near an edge.
//!
//! All three move the view and nothing else: no cell is written and nothing is undone. An `Axis` says how far the view can go along one axis of the screen. The page and half a view set
//! its range (`axis.rs`). A bar, a key and a drag each take no more than that. Every drawing window has its own pair of bars: the right one in its drawing area's
//! column and the lower one in the row of the page tabs (`row.rs`). The keys act only with nothing selected, but for the arrows, Page Up and Page Down while Scroll Lock is on. The view
//! follows a drag after a rest near an edge (`edge.rs`).

mod axis;
mod bar;
mod content;
mod edge;
mod follow;
mod keys;
mod look;
mod row;
mod state;
mod thumb;
mod view_bars;

pub(crate) use state::ScrollState;
