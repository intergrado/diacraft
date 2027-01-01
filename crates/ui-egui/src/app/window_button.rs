//! One of the window's own buttons, drawn in code where the desktop leaves the window's frame to the app.

use diacraft_i18n::tl;
use egui::{Role, Sense, Stroke, Ui, Vec2, ViewportCommand, WidgetInfo};

use super::WindowButton;
use crate::help::ScreenTips as _;
use crate::window::theme::Tokens;

/// One window button, drawn in code: a minus, a square or a cross.
pub(crate) fn window_button(ui: &mut Ui, button: WindowButton, t: Tokens) {
    let maximized = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
    let label = match button {
        // i18n: A button of the window's title bar, and its tip: it puts the window away.
        WindowButton::Minimize => tl!("Minimize"),
        // i18n: A button of the window's title bar, and its tip: it makes a maximized window smaller again.
        WindowButton::Maximize if maximized => tl!("Restore"),
        // i18n: A button of the window's title bar, and its tip: it makes the window as large as the screen.
        WindowButton::Maximize => tl!("Maximize"),
        // i18n: A button of the window's title bar, and its tip: it closes the window.
        WindowButton::Close => tl!("Close"),
    };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(32.0, 24.0), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    let response = response.screen_tip(label);
    let closing = button == WindowButton::Close;
    let (fill, ink) = match (response.hovered(), closing) {
        (true, true) => (t.close_hover_fill, t.close_hover_icon),
        (true, false) => (t.top_bar_hover, t.top_bar_text),
        (false, _) => (t.control_idle_fill, t.top_bar_text),
    };
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.rect_filled(rect, 3.0, fill);
        let c = rect.center();
        let stroke = Stroke::new(1.25, ink);
        let r = 5.0;
        match button {
            WindowButton::Minimize => {
                painter.hline(c.x - r..=c.x + r, c.y + 2.0, stroke);
            }
            WindowButton::Maximize => {
                painter.rect_stroke(egui::Rect::from_center_size(c, Vec2::splat(2.0 * r)), 1.0, stroke, egui::StrokeKind::Inside);
            }
            WindowButton::Close => {
                painter.line_segment([c + Vec2::new(-r, -r), c + Vec2::new(r, r)], stroke);
                painter.line_segment([c + Vec2::new(-r, r), c + Vec2::new(r, -r)], stroke);
            }
        }
    }
    if response.clicked() {
        let ctx = ui.ctx();
        ctx.send_viewport_cmd(match button {
            WindowButton::Minimize => ViewportCommand::Minimized(true),
            WindowButton::Maximize => ViewportCommand::Maximized(!maximized),
            WindowButton::Close => ViewportCommand::Close,
        });
    }
}
