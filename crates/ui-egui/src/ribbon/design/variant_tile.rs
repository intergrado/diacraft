//! The tile of one variant in the Design tab's Variants strip and menu, and why it is quiet where the page's colours are a set of the drawing's own.

use diacraft_engine::theme::PreviewRequest;
use diacraft_i18n::context_text;
use diacraft_i18n::tc;

use super::{Look, ThemeTile, Tile, theme_named};
use crate::app::DiacraftApp;

/// What a quiet variant says on a page with a set of the drawing's own, which has no variants.
pub(super) fn own_set_words() -> &'static str {
    tc!("ribbon", "This page has a color set of its own, so the variants of its theme do not apply. Choose one of the theme's color sets first.")
}

/// The tile of variant `place` of the theme the page has, or of the colour set it has (the page's own colours in the Variants strip), or `None` when the list does not hold it.
/// Quiet when the page has no theme. Quiet too, in the theme's own colours under a grey veil, when the page's colours are a set of the drawing's own.
pub(super) fn variant_tile<'a>(app: &DiacraftApp, themes: &'a [ThemeTile], names: &'a [String], place: usize, element: String) -> Option<Tile<'a>> {
    let design = &app.ui.design;
    let own_set = design.page_custom.is_some();
    let held = design.variant_source();
    let enabled = held.is_some() && app.command_enabled("theme.variant").is_ok();
    // The theme the set of the drawing's own stands on, whose colours the greyed tile shows.
    let under = design.selected_theme.as_deref().filter(|_| own_set).and_then(|id| theme_named(themes, id));
    // With no theme there is nothing to vary: the first theme's look stands in, drawn quiet.
    let base = held.or(under).or_else(|| themes.first())?;
    let colours = *base.variants.get(place)?;
    let current = enabled && design.colours as usize == place;
    Some(Tile {
        element,
        label: variant_name(names, place),
        look: Look { accents: colours, ..base.look },
        current,
        enabled,
        veiled: under.is_some(),
        why_quiet: if own_set { own_set_words() } else { tc!("ribbon", "apply a theme first") },
        // A press on the tile that is the page's variant already changes nothing, and nothing is previewed.
        preview: u8::try_from(place)
            .ok()
            .filter(|_| !(design.colours as usize == place && design.styles as usize == place))
            .map(|n| PreviewRequest::Variants { colours: Some(n), styles: Some(n) }),
    })
}

/// The name of the variant at `place` in the window's language, or "Variant" where the list gives none.
pub(super) fn variant_name(names: &[String], place: usize) -> &str {
    names.get(place).map_or(tc!("ribbon", "Variant"), |name| context_text("theme.variant", name))
}
