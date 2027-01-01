//! The licence line of the splash and the About panel: one sentence with its two links, in two rows that break between them.

use diacraft_i18n::tl;
use egui::{Color32, FontId, Rect, Ui, Vec2};

use super::{APACHE_URL, MIT_URL, line, link};
use crate::window::i18n::around;

/// The two licences: the name the link shows and its page.
const LICENCES: [(&str, &str); 2] = [("MIT License", MIT_URL), ("Apache License 2.0", APACHE_URL)];

/// The words around the two links, in the order of the sentence: before the first, between them and after the second, and which link comes first.
pub(super) fn parts() -> (String, String, String, usize) {
    // i18n: The licence line of the About panel. {mit} and {apache} are the names of the two licences, which stay English.
    let (lead, rest) = around(tl!("Licensed under the {mit} or the {apache}."), &["mit", "apache"]);
    let first = rest.first().map_or(0, |(n, _)| *n);
    let mut after = rest.into_iter().map(|(_, words)| words);
    let (between, tail) = (after.next().unwrap_or_default(), after.next().unwrap_or_default());
    (lead, between, tail, first)
}

/// The words of the two rows as they stand, for the height of the block.
pub(super) fn row_words() -> [String; 2] {
    let (lead, between, tail, first) = parts();
    let name = |n: usize| LICENCES.get(n).map_or("", |(name, _)| *name);
    [format!("{lead} {}", name(first)), format!("{between} {}{tail}", name(1 - first.min(1)))]
}

/// `words` and a blank before the link that follows them; nothing where the sentence has no word there.
fn before(words: &str) -> String {
    if words.is_empty() { String::new() } else { format!("{words} ") }
}

/// The two rows: the rect of the whole, and for each licence, the MIT one first, its link's rect and whether it was pressed.
pub(super) fn rows(ui: &mut Ui, gap: f32, font: &FontId, ink: Color32, linked: Color32) -> (Rect, [(Rect, bool); 2]) {
    let (lead, between, tail, first) = parts();
    let order = [first.min(1), 1 - first.min(1)];
    let shown = ui.scope(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(0.0, gap);
        let mut links = [(Rect::NOTHING, false); 2];
        for (row, (n, words)) in order.into_iter().zip([lead, between]).enumerate() {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                ui.add(line(before(&words), font.clone(), ink));
                if let Some((name, url)) = LICENCES.get(n) {
                    let pressed = link(ui, name, url, font.clone(), linked);
                    if let Some(slot) = links.get_mut(n) {
                        *slot = pressed;
                    }
                }
                if row == 1 {
                    ui.add(line(tail.clone(), font.clone(), ink));
                }
            });
        }
        links
    });
    (shown.response.rect, shown.inner)
}
