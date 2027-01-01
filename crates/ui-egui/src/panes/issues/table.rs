//! The Issues pane's table: its empty notice, a row, the more line and the row chosen.

use diacraft_i18n::{tl, tn};
use egui::{Align2, CornerRadius, Rect, RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use serde_json::json;

use super::{IssueView, Listed};
use crate::app::DiacraftApp;
use crate::panes::plural_count;
use crate::panes::title::{fitted, tip_when_cut};
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, label_colour, paint_button_bg};

/// The widths of the table's columns and whether Ignored shows.
pub(super) struct IssueColumns {
    pub(super) width: f32,
    pub(super) rule_w: f32,
    pub(super) category_w: f32,
    pub(super) ignored_w: f32,
    pub(super) ignored_column: bool,
}

impl DiacraftApp {
    /// One row of the table: its rule, category and ignored mark, and the fix button under it when selected. → the row clicked, and the row right-clicked.
    pub(super) fn issue_row(&mut self, ui: &mut Ui, t: &Tokens, issue: &IssueView, columns: &IssueColumns) -> (Option<u32>, Option<u32>) {
        let IssueColumns { width, rule_w, category_w, ignored_w, ignored_column } = *columns;
        let selected = self.ui.panes.issues.selected == Some(issue.id);
        let (rect, resp) = ui.allocate_exact_size(vec2(width, 22.0), Sense::click());
        let note = issue.row_note();
        let label = note.map_or_else(|| issue.rule.clone(), |note| format!("{} ({note})", issue.rule));
        widgets::name_toggle(&resp, true, selected, &label);
        // The pane is narrow and the rule's words are cut: the pointer on a row shows them whole, with the category.
        let resp = resp.on_hover_text(format!("{label} ({})", issue.category));
        let dim = issue.ignored || note.is_some();
        if selected {
            ui.painter().rect_filled(rect, CornerRadius::same(3), t.accent_soft);
            ui.painter().rect_stroke(rect, CornerRadius::same(3), Stroke::new(1.0, t.accent), StrokeKind::Inside);
        } else if issue.ignored {
            ui.painter().rect_filled(rect, CornerRadius::same(3), t.input_fill);
        } else {
            paint_button_bg(ui, rect, &resp, true, false, t, 3);
        }
        let colour = if dim { t.text_dim } else { label_colour(t, true) };
        let font = theme::font(size::LABEL);
        let clip = ui.painter().with_clip_rect(egui::Rect::from_min_size(rect.min, vec2(rule_w - 2.0, rect.height())));
        clip.text(pos2(rect.left() + 6.0, rect.center().y), Align2::LEFT_CENTER, &label, font.clone(), colour);
        let clip =
            ui.painter().with_clip_rect(egui::Rect::from_min_size(pos2(rect.left() + rule_w, rect.top()), vec2(category_w - 2.0, rect.height())));
        clip.text(pos2(rect.left() + rule_w + 6.0, rect.center().y), Align2::LEFT_CENTER, &issue.category, font.clone(), colour);
        if ignored_column && issue.ignored {
            let clip = ui
                .painter()
                .with_clip_rect(egui::Rect::from_min_size(pos2(rect.left() + rule_w + category_w, rect.top()), vec2(ignored_w - 2.0, rect.height())));
            // i18n: The mark in the Ignored column of the Issues table.
            let yes = tl!("Yes");
            clip.text(pos2(rect.left() + rule_w + category_w + 6.0, rect.center().y), Align2::LEFT_CENTER, yes, font, colour);
        }
        self.note(format!("issues.row.{}", issue.id), rect, true);
        let picked = resp.clicked().then_some(issue.id);
        let menu = resp.secondary_clicked().then_some(issue.id);
        self.issue_menu(&resp, issue.id);
        // The row selected shows its one fix button under it.
        if selected && let Some(fix) = &issue.fix {
            self.issue_fix(ui, t, issue, fix);
        }
        (picked, menu)
    }

    /// A right click marks the row it is on, as a click does, so the menu's choices work on it.
    pub(super) fn issue_marked(&mut self, id: Option<u32>) {
        if let Some(id) = id
            && let Err(e) = self.execute("window.showIssue", &json!({"issue": id}))
        {
            self.say_failure(&e);
        }
    }
}

/// A column's head: its words, which in another language than English are cut where the column ends, with the whole of them in a tip.
pub(super) fn issue_heading(ui: &Ui, t: &Tokens, words: &str, column: Rect) {
    let font = theme::font_strong(size::LABEL);
    let shown = fitted(ui, words, &font, column.width() - 8.0);
    ui.painter().text(pos2(column.left() + 6.0, column.center().y), Align2::LEFT_CENTER, &shown, font, t.text);
    if shown != words {
        tip_when_cut(ui.interact(column, ui.scope_id().with(("issue_heading", words)), Sense::hover()), &shown, words);
    }
}

/// The notice that the table is empty.
pub(super) fn issue_empty(ui: &mut Ui, t: &Tokens, listed: &Listed) {
    let line = if listed.last_validated.is_some() { tl!("No issues.") } else { tl!("Choose Check Diagram to list the issues.") };
    ui.add(egui::Label::new(RichText::new(line).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
}

/// The line under the rows that says how many more there are.
pub(super) fn issue_more(ui: &mut Ui, t: &Tokens, more: usize) {
    if more > 0 {
        let line = tn!(plural_count(more), "and {n} more: the command lists them all.", "and {n} more: the command lists them all.");
        ui.add(egui::Label::new(RichText::new(line).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
    }
}
