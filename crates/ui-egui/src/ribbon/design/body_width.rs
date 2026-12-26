//! The width the menu of a control is at least, by what its body draws.

use super::{THEMES_WIDTH, VARIANTS_WIDTH};
use crate::ribbon::spec::Body;

/// The width the menu of a control with this body is at least (the Size menu's is the pickers').
pub(crate) fn body_width(body: Body) -> f32 {
    match body {
        Body::Themes => THEMES_WIDTH,
        Body::Variants => VARIANTS_WIDTH,
        Body::ThemeEffects | Body::ThemeConnectors => crate::ribbon::scheme_tiles::WIDTH,
        Body::Callouts => crate::ribbon::callouts::WIDTH,
        Body::Layouts => crate::features::relayout::WIDTH,
        Body::Masters => crate::ribbon::change_shape::GALLERY_WIDTH,
        Body::QuickStyles => crate::ribbon::quick_styles::WIDTH,
        Body::None
        | Body::PageSizes
        | Body::VariantColours
        | Body::SheetSections
        | Body::ContainerMargins
        | Body::RuleSets
        | Body::RuleSources
        | Body::LinkedRows => 0.0,
        Body::Windows => crate::ribbon::window_rows::WIDTH,
        Body::SubprocessPages => crate::features::subprocess::rows::WIDTH,
        Body::PageBackgrounds | Body::PageBorders => crate::features::page_design::WIDTH,
        Body::OrgStyles => crate::features::org::style::WIDTH,
        Body::OrgFamilies => crate::features::org::family::WIDTH,
        Body::DataGraphics => crate::features::data::graphic::WIDTH,
        Body::ContainerStyles => crate::features::container::menu_width(),
        Body::SwimlaneStyles => crate::features::swimlane::STYLE_MENU_WIDTH,
    }
}
