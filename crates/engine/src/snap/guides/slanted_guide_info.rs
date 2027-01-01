//! A guide that is neither level nor upright, for the commands.

use super::super::index::P;
use super::super::page::SlantedGuide;

/// A guide that is neither level nor upright, for the commands: its `ID`, the angle it runs at in degrees, over -180 up to 180, and its pin in paper inches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlantedGuideInfo {
    pub id: u32,
    pub angle: f64,
    pub pin: P,
}

impl From<SlantedGuide> for SlantedGuideInfo {
    fn from(g: SlantedGuide) -> SlantedGuideInfo {
        SlantedGuideInfo { id: g.id, angle: crate::draw::tidy_angle(g.angle).to_degrees(), pin: g.pin }
    }
}
