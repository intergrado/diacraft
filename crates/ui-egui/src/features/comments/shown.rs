//! The cards of the Comments pane: the threads the Filter by entry lists, drawn in full only where they are in view.
//!
//! The threads are worked out again when the drawing, its revision, the filter or the page on view changes. A card out of view takes the height it
//! had when it was last drawn, so the scroll bar does not move.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_i18n::tl;
use egui::{RichText, Ui};

use super::typed::Typed;
use super::{Filter, Listing, Row};
use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};

/// How far above and below the view a card is still drawn, in points, so that the keyboard can step onto the card next to the last one seen.
const BESIDE: f32 = 200.0;

/// What the pane last listed, and the height of each card as it was last drawn.
#[derive(Default)]
pub(super) struct Shown {
    key: Option<Key>,
    threads: Arc<Vec<Thread>>,
    /// The height of each card by the id of its comment, with the space under it.
    heights: HashMap<u32, f32>,
}

/// A thread the pane lists: the place of its comment in the listing's rows, whether that comment shows, and the places of the replies that show.
struct Thread {
    root: usize,
    shows_root: bool,
    replies: Vec<usize>,
}

/// What the threads were made from: the drawing's generation and revision, Show Markup, the filter, the page on view, the comment that has had Expand Comment
/// and the boxes that hold text.
type Key = (u64, u64, bool, Filter, Option<u32>, Option<u32>, Typed);

impl DiacraftApp {
    /// The cards of the threads the Filter by entry lists, or the words that say why there are none.
    pub(super) fn comment_cards(&mut self, ui: &mut Ui, t: &Tokens, listing: &Listing, on_view: Option<u32>) {
        let filter = self.ui.comments.filter.clone();
        let (expanded, typed) = (self.ui.comments.expanded, self.typed_boxes());
        let key = (listing.generation, listing.revision, listing.markers, filter.clone(), on_view, expanded, typed);
        let shown = &mut self.ui.comments.shown;
        if shown.key.as_ref() != Some(&key) {
            // Another entry shows other replies, so the cards are other heights.
            if shown.key.as_ref().is_some_and(|k| k.3 != filter) {
                shown.heights.clear();
            }
            shown.threads = Arc::new(threads_of(listing, &filter, on_view, expanded, typed));
            shown.key = Some(key);
        }
        let threads = Arc::clone(&shown.threads);
        if threads.is_empty() && self.ui.comments.composing.is_none() {
            let words = if listing.rows.is_empty() {
                tl!("No comments yet. New Comment adds one to the shape selected, or to the page.")
            } else {
                filter.none_listed()
            };
            ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
        }
        for Thread { root, shows_root, replies } in threads.iter() {
            let Some(root) = listing.rows.get(*root) else { continue };
            let start = ui.cursor().top();
            if let Some(height) = self.card_away(ui, root.id, replies, listing, start) {
                ui.add_space(height);
                continue;
            }
            crate::work::count(|w| w.comment_cards_laid += 1);
            let replies: Vec<&Row> = replies.iter().filter_map(|&at| listing.rows.get(at)).collect();
            self.card(ui, t, root, &replies, *shows_root);
            self.ui.comments.shown.heights.insert(root.id, ui.cursor().top() - start);
        }
    }

    /// The height to leave for the card of `root`, whose top is at `start`, when it is out of view and holds no box; `None` when it is to be drawn.
    fn card_away(&self, ui: &Ui, root: u32, replies: &[usize], listing: &Listing, start: f32) -> Option<f32> {
        let comments = &self.ui.comments;
        let height = *comments.shown.heights.get(&root)?;
        let view = ui.clip_rect();
        if start + height >= view.top() - BESIDE && start <= view.bottom() + BESIDE {
            return None;
        }
        let in_thread = |id: u32| id == root || replies.iter().any(|&at| listing.rows.get(at).is_some_and(|r| r.id == id));
        let boxed = comments.reply.as_ref().is_some_and(|(to, _)| *to == root) || comments.edit.as_ref().is_some_and(|(id, _)| in_thread(*id));
        (comments.scroll_to != Some(root) && !boxed).then_some(height)
    }
}

/// The threads `filter` lists while the page `on_view` shows, each with what of it shows: one pass over the rows. A box that holds text stays on view.
fn threads_of(listing: &Listing, filter: &Filter, on_view: Option<u32>, expanded: Option<u32>, typed: Typed) -> Vec<Thread> {
    let mut replies: HashMap<u32, Vec<usize>> = HashMap::new();
    for (at, row) in listing.rows.iter().enumerate() {
        if let Some(parent) = row.parent {
            replies.entry(parent).or_default().push(at);
        }
    }
    let shows = |row: &Row| filter.shows(row, expanded) || typed.edit_of == Some(row.id);
    let mut threads = Vec::new();
    for (at, root) in listing.rows.iter().enumerate().filter(|(_, r)| r.parent.is_none()) {
        let mut under = replies.remove(&root.id).unwrap_or_default();
        under.retain(|&r| listing.rows.get(r).is_some_and(shows));
        let shows_root = shows(root);
        if filter.lists(root, shows_root || !under.is_empty() || typed.reply_to == Some(root.id), on_view) {
            threads.push(Thread { root: at, shows_root, replies: under });
        }
    }
    threads
}
