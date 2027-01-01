//! The mark that DiaCraft's own copy wrote before a bulleted paragraph, read back from rich text.

use diacraft_container::text::turns_text_round;

use super::super::words::MAX_SIGN_CHARS;
use crate::formatting::BulletSize;

/// The mark that DiaCraft's own copy wrote before a bulleted paragraph.
#[derive(Default)]
pub(super) struct OwnMark {
    pub(super) bullet: u8,
    pub(super) sign: String,
    pub(super) size: Option<BulletSize>,
}

impl OwnMark {
    /// A control word of the mark: `\diacraftbulletN`, and `\diacraftpercentN` or `\diacraftpointsN` where the mark has a size of its own.
    pub(super) fn word(&mut self, name: &str, number: Option<i64>) {
        let value = number.unwrap_or(0).clamp(0, 7_200);
        #[expect(clippy::cast_precision_loss, reason = "a size is at most 7,200")]
        let amount = value as f64;
        match name {
            "diacraftbullet" => self.bullet = u8::try_from(value.clamp(0, 7)).unwrap_or(0),
            "diacraftpercent" => self.size = (value > 0).then(|| BulletSize::Percent(amount.min(1_000.0))),
            "diacraftpoints" => self.size = (value > 0).then_some(BulletSize::Points(amount)),
            _ => {}
        }
    }

    /// A character of the sign of the person's own.
    pub(super) fn push_sign(&mut self, c: char) {
        if !c.is_control() && !turns_text_round(c) && self.sign.chars().count() < MAX_SIGN_CHARS {
            self.sign.push(c);
        }
    }
}

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/io/external/rtf/own_mark/kani_proofs.rs"]
mod kani_proofs;
