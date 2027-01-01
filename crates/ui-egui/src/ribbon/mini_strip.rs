//! The controls of the mini toolbar, of shapes and of an open text, taken from the ribbon's own table.
//!
//! Each control of the strip is a control of the Home tab with its command, its menu and its state, so that a menu has one copy only. The strip changes these things, all
//! declared beside the ribbon's own table in `spec/home.rs` and `spec/ctl.rs`: Styles and Align have ids of their own because they stay live where the ribbon's are greyed
//! (`mini_toolbar.rs`), Styles ends in Fill, Line, Font Color and Effects, Align starts with Auto Align, Drawing Tools lists the text boxes too, Bring to Front and Send to Back are split
//! buttons, Align Text is a menu of nine places, and Connector has no arrow where the ribbon's has one. The text strip
//! takes its controls from the Home tab too: its three colour controls are split buttons, and its two order buttons are the ribbon menu's rows as buttons of their own.

use std::sync::OnceLock;

use super::spec::{self, Ctl, Kind, home_control};

/// The id of the strip's Styles menu.
pub(crate) const STYLES: &str = spec::MINI_STYLES.id;
/// The id of the strip's Align menu.
pub(crate) const ALIGN: &str = spec::MINI_ALIGN.id;
/// The id of the strip's Bring to Front split button.
pub(crate) const BRING_TO_FRONT: &str = spec::MINI_BRING_TO_FRONT.id;
/// The id of the strip's Send to Back split button.
pub(crate) const SEND_TO_BACK: &str = spec::MINI_SEND_TO_BACK.id;
/// The id of the text strip's Bring Forward button.
pub(crate) const BRING_FORWARD: &str = spec::MINI_BRING_FORWARD.id;
/// The id of the text strip's Send Backward button.
pub(crate) const SEND_BACKWARD: &str = spec::MINI_SEND_BACKWARD.id;

/// The band of the strip a control stands in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Band {
    Top,
    Bottom,
    /// Styles: as tall as both bands, at their right.
    Tall,
}

/// A control of the strip and the band it stands in.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Place {
    pub band: Band,
    pub ctl: Ctl,
}

/// The controls of the shape strip in reading order: the top band left to right, Styles, then the bottom band left to right ("Styles stands between the bands").
pub(crate) fn shape_strip() -> &'static [Place] {
    static STRIP: OnceLock<Vec<Place>> = OnceLock::new();
    STRIP.get_or_init(build).as_slice()
}

/// The controls of the text strip in reading order: the top band, then the bottom band.
pub(crate) fn text_strip() -> &'static [Place] {
    static STRIP: OnceLock<Vec<Place>> = OnceLock::new();
    STRIP.get_or_init(build_text).as_slice()
}

fn home(id: &str) -> Option<Ctl> {
    home_control(id).copied()
}

fn build() -> Vec<Place> {
    let mut strip = Vec::with_capacity(13);
    let mut put = |band: Band, ctl: Option<Ctl>| strip.extend(ctl.map(|ctl| Place { band, ctl }));
    // The strip's Drawing Tools lists the two text boxes before the drawing tools.
    put(Band::Top, home("DrawingToolsMenu").map(|ctl| Ctl { items: spec::MINI_DRAWING_TOOLS, ..ctl }));
    put(Band::Top, home("FontSizeIncrease"));
    put(Band::Top, home("FontSizeDecrease"));
    put(Band::Top, home("Bold"));
    put(Band::Top, home("Italic"));
    put(Band::Top, home("FormatPainter"));
    put(Band::Top, home("ReplaceShape"));
    put(Band::Tall, Some(spec::MINI_STYLES));
    // The strip's Connector has no arrow, where the ribbon's has one.
    put(Band::Bottom, home("ConnectorTool").map(|ctl| Ctl { kind: Kind::Button, items: &[], ..ctl }));
    put(Band::Bottom, Some(spec::MINI_ALIGN_TEXT));
    put(Band::Bottom, Some(spec::MINI_ALIGN));
    put(Band::Bottom, Some(spec::MINI_BRING_TO_FRONT));
    put(Band::Bottom, Some(spec::MINI_SEND_TO_BACK));
    strip
}

fn build_text() -> Vec<Place> {
    let mut strip = Vec::with_capacity(15);
    let mut put = |band: Band, ctl: Option<Ctl>| strip.extend(ctl.map(|ctl| Place { band, ctl }));
    put(Band::Top, home("Font"));
    put(Band::Top, home("FontSize"));
    put(Band::Top, home("FontSizeIncrease"));
    put(Band::Top, home("FontSizeDecrease"));
    put(Band::Top, Some(spec::MINI_BRING_FORWARD));
    put(Band::Top, Some(spec::MINI_SEND_BACKWARD));
    for id in ["Bold", "Italic", "AlignLeft", "AlignCenter", "AlignRight"] {
        put(Band::Bottom, home(id));
    }
    // The colour controls have an own part that runs the colour on their bar, and an arrow that opens the palette.
    for id in ["FontColorGallery", "FillColorGallery", "LineColorGallery"] {
        put(Band::Bottom, home(id).map(|ctl| Ctl { kind: Kind::Split, ..ctl }));
    }
    put(Band::Bottom, home("FormatPainter"));
    strip
}
