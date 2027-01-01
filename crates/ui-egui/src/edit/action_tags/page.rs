//! The action tags of the page's own sheet: which show and where, and the pointer that makes those of `DisplayMode` 0 show. A page's button stands where its `X` and `Y` say, as a shape's
//! does, and behind every button of a shape.

use std::rc::Rc;

use diacraft_engine::draw::actions::{SheetTag, Shows, page_sheet_tags};
use egui::{Context, Pos2, Rect};

use super::button::{Button, Of};
use super::in_view;
use super::seat::{clear_of, has_place, seat};
use super::when::page_tag_shows;
use crate::app::DiacraftApp;
use crate::edit::Cx;

impl DiacraftApp {
    /// Whether the pointer is on the paper of the page or on a button of one of its tags; while it crosses from the one to the other it stays there.
    pub(super) fn on_the_page(&self, cx: &Cx, previous: &[Button], latest: Option<Pos2>, over: Option<Pos2>) -> bool {
        let paper = paper_of(cx);
        let mut buttons = previous.iter().filter(|button| button.shape().is_none());
        if over.is_some_and(|at| paper.contains(at)) || latest.is_some_and(|at| buttons.clone().any(|button| button.rect.contains(at))) {
            return true;
        }
        let was = self.ui.edit.tags.on_page;
        was && latest.is_some_and(|at| buttons.any(|button| between(paper, button.rect).contains(at)))
    }

    /// The buttons of the page's own tags that show, kept off the buttons `shapes` of the shapes and off one another.
    pub(super) fn page_tag_buttons(&self, ctx: &Context, cx: &Cx, shapes: &[Button]) -> Vec<Button> {
        let tags = &self.ui.edit.tags;
        let Some(read) = tags.read.as_ref() else { return Vec::new() };
        let mut taken: Vec<Rect> = shapes.iter().map(|button| button.rect).collect();
        let mut out = Vec::new();
        for own in &read.own {
            let Some(at) = own.at.filter(|&at| has_place(at, cx.settings.size)) else { continue };
            let button = Button { of: Of::Page(Rc::clone(own)), rect: seat(cx.screen_at(at), own.tag.x_justify, own.tag.y_justify) };
            let asked = button.is(&tags.asked) || egui::Popup::is_id_open(ctx, button.id().with("popup"));
            // A tag that is disabled never shows.
            if own.tag.disabled || !(asked || page_tag_shows(own.tag.shows, tags.on_page)) {
                continue;
            }
            let Some(mut button) = in_view(cx.area, button, asked) else { continue };
            button.rect = clear_of(button.rect, &taken);
            taken.push(button.rect);
            out.push(button);
        }
        out
    }

    /// The page's tag after the one the keyboard opened last, round: of those that can show, in the order of their rows. One of `DisplayMode` 1 never shows on a page.
    pub(super) fn next_page_tag(&self, page: u32) -> Option<String> {
        if self.group_on_view(page).is_some() {
            return None;
        }
        let tags = page_sheet_tags(self.session.document()?, page);
        let list: Vec<&SheetTag> = tags.iter().filter(|own| !own.tag.disabled && own.tag.shows != Shows::Selected && own.at.is_some()).collect();
        let last = self.ui.edit.tags.last_asked.as_ref();
        let after = list.iter().position(|own| last.is_some_and(|(shape, row)| shape.is_none() && *row == own.tag.row));
        let next = list.get(after.map_or(0, |at| at.saturating_add(1)).checked_rem(list.len())?)?;
        Some(next.tag.row.clone())
    }
}

/// The paper of the page on the screen.
fn paper_of(cx: &Cx) -> Rect {
    Rect::from_two_pos(cx.screen_at((0.0, 0.0)), cx.screen_at(cx.settings.size))
}

/// The room from a button to the paper it belongs to, which the pointer may cross.
fn between(paper: Rect, button: Rect) -> Rect {
    let nearest = paper.clamp(button.center());
    button.union(Rect::from_min_max(nearest, nearest)).expand(2.0)
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/edit/action_tags/page/kani_proofs.rs"]
mod kani_proofs;
