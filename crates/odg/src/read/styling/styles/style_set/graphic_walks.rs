//! The walks up the chain of a graphic style for what no cell of a style sheet holds: a picture's mirrors, the colour of an extrusion's sides and what is said of the words.

use super::{Family, File, MAX_CHAIN, OdfStyle, StyleSet};
use crate::read::Reader;
use crate::read::styling::words::{Down, Height, WordsSaid};

/// The common graphic style that a shape's chain goes on to where the shape names no style, and where a style of it has no parent.
const STANDARD: &str = "standard";

impl StyleSet {
    /// The mirrors the graphic style at `at` gives a picture (`style:mirror`), from it, the nearest parent or the default graphic style: none when none says any. The walk is at most
    /// [`MAX_CHAIN`] styles.
    pub(crate) fn mirror_of(&self, r: &mut Reader, at: usize) -> (bool, bool) {
        let mut next = Some(at);
        for _ in 0..MAX_CHAIN {
            let Some(at) = next else { break };
            r.style_step();
            if let Some(mirrors) = self.list.get(at).and_then(|s| s.picture.mirror) {
                return mirrors;
            }
            next = self.parent(r, at).or_else(|| self.default_of(Family::Graphic).filter(|&end| end != at));
        }
        (false, false)
    }

    /// The `draw:secondary-fill-color` the graphic style at `at` gives, from it, the nearest parent or the default graphic style that says one. The walk is at most [`MAX_CHAIN`] styles.
    pub(crate) fn secondary_of(&self, r: &mut Reader, at: usize) -> Option<String> {
        let mut next = Some(at);
        for _ in 0..MAX_CHAIN {
            let at = next?;
            r.style_step();
            if let Some(colour) = self.list.get(at).and_then(|s| s.secondary.as_deref()) {
                return Some(colour.to_owned());
            }
            next = self.parent(r, at).or_else(|| self.default_of(Family::Graphic).filter(|&end| end != at));
        }
        None
    }

    /// What is said of the words of a shape whose graphic style is at `graphic` and whose paragraph style (`draw:text-style-name`) is at `paragraph`. The chain is the style and its
    /// parents. Where it ends at no common style of another name, the common style `standard` follows, and in a file without one the words of a custom shape break. The default graphic style
    /// is last, and in a file with none such words do not break. Each of the walks is at most [`MAX_CHAIN`] styles. Whether the lines run down is the shape's own style's to say
    /// ([`StyleSet::mode_of`]).
    pub(crate) fn words_of(&self, r: &mut Reader, graphic: Option<usize>, paragraph: Option<usize>) -> WordsSaid {
        let said = self.chain_of(r, graphic, false);
        // Of the paragraph style that the shape names, only what an automatic one says itself counts, and it is nearer to the words than the graphic style.
        let centred = paragraph.and_then(|at| self.list.get(at)).filter(|style| !style.common).and_then(|style| style.words.centred);
        WordsSaid { centred: centred.or(said.centred), vertical: self.mode_of(graphic), ..said }
    }

    /// Whether the lines of the words of a shape whose graphic style is at `graphic` run down the height: only the automatic style that the shape names says it, by the mode
    /// of its paragraph properties, else of its graphic properties. `None` where it says none; nothing above it says anything.
    pub(crate) fn mode_of(&self, graphic: Option<usize>) -> Option<bool> {
        let own = graphic.and_then(|at| self.list.get(at)).filter(|style| !style.common && !style.default)?;
        own.words.paragraph_mode.or(own.words.graphic_mode)
    }

    /// The alignments of a shape whose words run down, from its automatic graphic style at `graphic` and from the styles above it: the parents, `standard` and the default
    /// graphic style as [`StyleSet::words_of`] walks them. `None` for a shape whose words run across. **Walked once for a style**, whatever the number of
    /// shapes that name it.
    pub(crate) fn down_of(&self, r: &mut Reader, graphic: Option<usize>) -> Option<Down> {
        if self.mode_of(graphic) != Some(true) {
            return None;
        }
        let own = graphic.and_then(|at| self.list.get(at))?;
        Some(*own.walks.down.get_or_init(|| {
            let parent = self.place_of_parent(own).map(|(at, _)| at);
            // In a file with no style `standard`, LibreOffice passes over the default graphic style's `textarea-horizontal-align` for a style with no parent.
            let pass_over = own.parent.is_none() && self.standard().is_none();
            let above = self.chain_of(r, parent, pass_over);
            Down::of(own.words, above)
        }))
    }

    /// What the styles from `from` say, with `standard` where their chain ends at no common style of another name, and the default graphic style last, whose
    /// `draw:textarea-horizontal-align` is passed over where `pass_over`.
    fn chain_of(&self, r: &mut Reader, from: Option<usize>, pass_over: bool) -> WordsSaid {
        let (mut said, end) = self.said_up(r, from);
        if !self.ends_in_another(end) {
            match self.standard() {
                Some(standard) => said = said.over(self.said_up(r, Some(standard)).0),
                None => said.breaks = said.breaks.or(Some(true)),
            }
        }
        let last = self.default_of(Family::Graphic).and_then(|at| self.list.get(at));
        let mut last = last.map_or_else(|| WordsSaid { breaks: Some(false), ..WordsSaid::default() }, |style| style.words);
        if pass_over {
            last.place = None;
        }
        said.over(last)
    }

    /// The height that `standard` says for a shape whose chain of the style at `from` and its parents comes to it by the chain alone, so that no style sheet of the shape holds it: the chain says no
    /// height and ends at no common style of another name. `None` where the chain says one itself, does not come to `standard`, or `standard` says none.
    pub(crate) fn height_of_standard(&self, r: &mut Reader, from: Option<usize>) -> Option<Height> {
        let (own, end) = self.said_up(r, from);
        if own.height.is_some() || self.ends_in_another(end) {
            return None;
        }
        self.said_up(r, self.standard()).0.height
    }

    /// The common style `standard` where the chain of the style at `from` and its parents goes on to it for the margins of the words: where it came to no
    /// common graphic style. A chain that came to one does not, also where that one's parent is not in the file.
    pub(crate) fn standard_after(&self, r: &mut Reader, from: Option<usize>) -> Option<usize> {
        let (_, end) = self.said_up(r, from);
        let came_to_a_common_one = end.and_then(|at| self.list.get(at)).is_some_and(|style| style.common);
        if came_to_a_common_one { None } else { self.standard() }
    }

    /// Whether the last style of a chain is a common style with no parent, past which `standard` does not come.
    fn ends_in_another(&self, end: Option<usize>) -> bool {
        end.and_then(|at| self.list.get(at)).is_some_and(|style| style.common && style.parent.is_none())
    }

    /// What the style at `from` and its parents say of the words of a shape, each nearest first, and the last style of the walk. **Walked once for a style**, whatever the number of shapes that
    /// name it; a parent that is no common style is told of by the walks that read the cells.
    fn said_up(&self, r: &mut Reader, from: Option<usize>) -> (WordsSaid, Option<usize>) {
        let Some(first) = from.and_then(|at| self.list.get(at)) else { return (WordsSaid::default(), None) };
        *first.walks.words_up.get_or_init(|| {
            let (mut said, mut last, mut next) = (WordsSaid::default(), None, from);
            for _ in 0..MAX_CHAIN {
                let Some((at, style)) = next.and_then(|at| Some((at, self.list.get(at)?))) else { break };
                r.style_step();
                said = said.over(style.words);
                last = Some(at);
                next = self.place_of_parent(style).map(|(at, _)| at);
            }
            (said, last)
        })
    }

    /// The place of the parent of `style`, and whether it is an automatic style: a common style of its family first, then an automatic one of its file.
    pub(super) fn place_of_parent(&self, style: &OdfStyle) -> Option<(usize, bool)> {
        let key = (style.family, style.parent.clone()?);
        if let Some(&found) = self.common.get(&key) {
            return Some((found, false));
        }
        let auto = match style.file {
            File::Styles => &self.auto_styles,
            File::Content => &self.auto_content,
        };
        auto.get(&key).map(|&found| (found, true))
    }

    /// The style above the one at `at`, with no warning of a parent that is missing or is an automatic style ([`StyleSet::parent`] gives them).
    pub(crate) fn place_above(&self, at: usize) -> Option<usize> {
        Some(self.place_of_parent(self.get(at)?)?.0)
    }

    /// The common graphic style `standard`.
    fn standard(&self) -> Option<usize> {
        self.common.get(&(Family::Graphic, STANDARD.to_owned())).copied()
    }
}
