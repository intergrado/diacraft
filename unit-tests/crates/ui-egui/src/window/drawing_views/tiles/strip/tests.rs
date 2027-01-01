use super::*;
use egui::{Color32, Theme};

/// How light a colour is, from 0 to 1, as WCAG 2 defines it.
fn lightness(colour: Color32) -> f32 {
    let linear = egui::Rgba::from(colour);
    0.2126 * linear.r() + 0.7152 * linear.g() + 0.0722 * linear.b()
}

/// The contrast of two colours as WCAG 2 defines it: 1 for the same, 21 for black on white.
fn contrast(a: Color32, b: Color32) -> f32 {
    let (a, b) = (lightness(a), lightness(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The strip in front differs in lightness from the others by the least that WCAG asks of a mark, and each name can be read on its strip: a person who sees no colours tells them apart.
#[test]
fn the_strip_in_front_is_told_by_its_lightness_in_every_theme() {
    for theme in [Theme::Light, Theme::Dark] {
        let t = Tokens::for_theme(theme);
        assert!(contrast(t.accent, t.top_bar_fill) >= 3.0, "{theme:?}: {}", contrast(t.accent, t.top_bar_fill));
        assert!(contrast(t.accent, t.canvas_fill) >= 3.0, "{theme:?}, the frame: {}", contrast(t.accent, t.canvas_fill));
        assert!(contrast(t.accent_text, t.accent) >= 4.5, "{theme:?}, the name in front: {}", contrast(t.accent_text, t.accent));
        assert!(contrast(t.text_dim, t.top_bar_fill) >= 4.5, "{theme:?}, another name: {}", contrast(t.text_dim, t.top_bar_fill));
    }
}
