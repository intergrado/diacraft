//! The styles and the fonts of the document: the built-in styles of the shared model with DiaCraft's fonts and colours.
//!
//! The built-in styles name fonts that come with Word. The body and the headings are Arial and code is Courier New, whose open twins are on Linux, in the defaults, every
//! style, the theme and, through them, the font table. No complex script or East Asian family is named.

use std::sync::Arc;

use craft_wordmodel::props::{CharProps, LineSpacing};
use craft_wordmodel::{Document, ParaProps, Rgb, Style, TextColor};
use diacraft_report::html::lang_attr;

/// The family of the body and the headings, and that of code.
const FAMILY: &str = "Arial";
const FIXED_FAMILY: &str = "Courier New";

/// The colour of headings, and that of text that stands back.
const DARK: Rgb = Rgb(0x1b, 0x1b, 0x1b);
const MUTED: Rgb = Rgb(0x4a, 0x4a, 0x4a);

/// Sets the fonts, the colours and the language of `document`.
pub(crate) fn apply(document: &mut Document, lang: Option<&str>) {
    let styles = Arc::make_mut(&mut document.styles);
    set_family(&mut styles.default_chr);
    if let Some(tag) = lang_attr(lang) {
        styles.default_chr.lang = Some(tag.to_owned());
    }
    styles.latent_styles = None;
    for style in &mut styles.styles {
        restyle(style);
    }
    document.settings.major_font = FAMILY.to_owned();
    document.settings.minor_font = FAMILY.to_owned();
    document.settings.theme_name = "DiaCraft".to_owned();
}

/// The family of a style that names one: code keeps its fixed width, and no other script has a family of its own.
fn set_family(chr: &mut CharProps) {
    if chr.font.as_deref().is_some_and(|font| font != FIXED_FAMILY) {
        chr.font = Some(FAMILY.to_owned());
    }
    chr.font_ea = None;
    chr.font_cs = None;
}

fn restyle(style: &mut Style) {
    set_family(&mut style.chr);
    let heading = style.id.strip_prefix("Heading").is_some_and(|level| level.parse::<u8>().is_ok());
    if heading {
        // The character style a heading links to is not defined here.
        style.linked = None;
        style.chr.color = Some(TextColor::Rgb(DARK));
        style.chr.italic = None;
    }
    match style.id.as_str() {
        "Title" => style.chr.color = Some(TextColor::Rgb(DARK)),
        "Subtitle" => style.chr.color = Some(TextColor::Rgb(MUTED)),
        "Quote" => {
            style.para = ParaProps { space_before: Some(8.0), indent_left: Some(18.0), ..ParaProps::default() };
            style.chr.color = Some(TextColor::Rgb(MUTED));
        }
        // Not a heading, so that it has no number and does not stand in the contents itself.
        "TOCHeading" => {
            style.based_on = Some("Normal".to_owned());
            style.para = ParaProps {
                space_before: Some(12.0),
                space_after: Some(6.0),
                keep_next: Some(true),
                line_spacing: Some(LineSpacing::Multiple(1.0)),
                ..ParaProps::default()
            };
            let color = Some(TextColor::Rgb(DARK));
            style.chr = CharProps { font: Some(FAMILY.to_owned()), size: Some(16.0), bold: Some(true), color, ..CharProps::default() };
        }
        _ => {}
    }
}
