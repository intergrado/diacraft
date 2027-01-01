//! A style chain, one style at a time: from `next` along the links of a family, never more than [`MAX_STYLE_STEPS`], ending at a link that is none, a style that does not exist and a style it has been through (each of the last two a warning).

use super::plan::StylePlan;
use super::{MAX_STYLE_STEPS, Resolver, Warnings};
use crate::parts::part::Style;

/// A style chain, one style at a time: from `next` along the links of a family, never more than [`MAX_STYLE_STEPS`], ending at a link
/// that is none, a style that does not exist and a style it has been through (each of the last two a warning). With `check_flags`
/// a style that does not take part for the family is passed over and the chain goes on.
pub(super) struct StyleChain<'r, 'a> {
    pub(super) resolver: &'r Resolver<'a>,
    pub(super) along: StylePlan,
    pub(super) next: Option<u32>,
    pub(super) seen: Vec<u32>,
    pub(super) warnings: Warnings,
}

impl<'a> Iterator for StyleChain<'_, 'a> {
    type Item = &'a Style;

    fn next(&mut self) -> Option<&'a Style> {
        loop {
            let id = self.next?;
            if self.seen.len() >= MAX_STYLE_STEPS {
                self.warnings.add(Warnings::STYLE_CHAIN_TOO_LONG);
                self.next = None;
                return None;
            }
            if self.seen.contains(&id) {
                self.warnings.add(Warnings::STYLE_CYCLE);
                self.next = None;
                return None;
            }
            self.seen.push(id);
            self.resolver.walked.one_more();
            let Some(style) = self.resolver.style(id) else {
                self.warnings.add(Warnings::DANGLING_STYLE);
                self.next = None;
                return None;
            };
            self.next = style.sheet.links.get(self.along.family);
            if !self.along.check_flags || self.resolver.style_enabled(style, self.along.family) {
                return Some(style);
            }
        }
    }
}
