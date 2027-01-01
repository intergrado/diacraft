//! What a label being read gathers for a paste: the extra format of each run, the list and direction of each paragraph, and the tab stops.

use super::list_look::{OwnMark, declarations};
use crate::html::css::{self, Ctx};
use crate::html::{ListMark, ParaExtra, RunExtra, RunFmt, Tab, TabKind};

/// The most tab stops that are kept.
const MAX_TABS: usize = 60;

/// What is gathered for a paste.
#[derive(Debug, Default)]
pub(super) struct Pasting {
    pub(super) runs: Vec<RunExtra>,
    pub(super) paras: Vec<ParaExtra>,
    /// The extra formats of the runs of the paragraph being built, and what the paragraph says.
    pub(super) current: Vec<RunExtra>,
    pub(super) para: ParaExtra,
    pub(super) tabs: Vec<Tab>,
    pub(super) dropped: bool,
    /// A picture was dropped, and no run has begun since.
    pub(super) picture: bool,
    /// The paragraph holds a list item's sign and no words yet: a block that opens inside the item goes on in it.
    pub(super) sign_only: bool,
}

impl Pasting {
    /// Takes into `extra` and `fmt` what the `style` of an element says that a label does not read.
    pub(super) fn style(&mut self, style: &str, ctx: &Ctx, extra: &mut RunExtra, fmt: &mut RunFmt) {
        for (name, value) in declarations(style) {
            let lower = value.to_ascii_lowercase();
            match name.as_str() {
                "text-decoration" | "text-decoration-line" => {
                    let double = lower.split_whitespace().any(|word| word == "double");
                    extra.double_underline |= double && lower.contains("underline");
                    extra.double_strike |= double && lower.contains("line-through");
                }
                "text-line-through" => extra.double_strike |= lower.starts_with("double"),
                "text-transform" => (extra.caps, extra.initial_caps) = (lower == "uppercase", lower == "capitalize"),
                "font-variant" | "font-variant-caps" => extra.small_caps = lower.contains("small-caps"),
                "display" | "mso-hide" if matches!(lower.as_str(), "none" | "all") => fmt.size_px = Some(0.0),
                "tab-stops" => self.tab_stops(value, ctx),
                _ => {}
            }
        }
    }

    /// The stops of a word processor's `tab-stops`: a word of how text stands, then a place, for each.
    fn tab_stops(&mut self, value: &str, ctx: &Ctx) {
        let mut kind = TabKind::Left;
        for word in value.split_whitespace() {
            let lower = word.to_ascii_lowercase();
            match lower.as_str() {
                "center" => kind = TabKind::Center,
                "right" => kind = TabKind::Right,
                "decimal" => kind = TabKind::Decimal,
                "left" | "list" | "bar" => kind = TabKind::Left,
                _ => {
                    if let Some(px) = css::length_px(&lower, ctx.parent_px, ctx.max_px)
                        && self.tabs.len() < MAX_TABS
                        && !self.tabs.iter().any(|stop| (stop.px - px).abs() < 0.01)
                    {
                        self.tabs.push(Tab { px, kind });
                    }
                    kind = TabKind::Left;
                }
            }
        }
    }

    /// The paragraph being built ends: what it and its runs say goes with it.
    pub(super) fn end_paragraph(&mut self, runs: usize) {
        self.sign_only = false;
        self.current.truncate(runs);
        self.runs.append(&mut self.current);
        self.paras.push(std::mem::take(&mut self.para));
    }

    /// The paragraph being built is in the list `look`, of `own` mark where it carries one, its first line at `first` px.
    pub(super) fn item(&mut self, own: Option<OwnMark>, first: f64) {
        self.para.list = Some(match own {
            Some((bullet, sign, size)) => ListMark::Own { bullet, sign, size, first },
            None => ListMark::Signed,
        });
    }
}
