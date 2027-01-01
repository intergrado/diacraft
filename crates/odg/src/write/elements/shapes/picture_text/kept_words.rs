//! The words of a new frame in the images that it keeps and that held the same words as the one it shows (`words_image`): each takes them, so that no program finds the old ones. So does a kept image
//! that another program shows in the place of the picture shown.

use crate::ext::words_image::ShownWords;
use crate::write::elements::shapes::KeptMarkup;

/// Where the words go among the images that a new frame keeps, and how many of those stand before the one it shows.
#[derive(Debug, Default)]
pub(in crate::write) struct KeptWords {
    /// Each image that held the same words: whether it stands after the picture shown, and the place in that markup of its words.
    at: Vec<(bool, usize)>,
    /// How many images stand before the picture shown.
    pub before: usize,
    /// The PNG that the save writes to stand for the picture takes the words too.
    pub stand_in: bool,
    /// How many images stand after the picture shown.
    after: usize,
    /// The image that comes first for the words though another picture is shown: what the picture shown held, whether the image stands after it, and how many stand before the image on its side.
    first: Option<(ShownWords, bool, usize)>,
}

impl KeptWords {
    /// How many images take the words.
    pub(in crate::write) fn count(&self) -> usize {
        self.at.len()
    }

    /// Whether the picture shown takes the words: not where another image comes first for them and the picture shown did not hold them.
    pub(in crate::write) fn shown_takes_them(&self) -> bool {
        self.first.is_none_or(|(held, ..)| held == ShownWords::Same)
    }

    /// Which image of the frame the check of the bytes made reads, counted from 0: the one that comes first for the words, else the picture shown, which needs no number where it is the first.
    /// `stood_in` says that a PNG stands right after the picture shown.
    pub(in crate::write) fn checked(&self, stood_in: bool) -> Option<usize> {
        match self.first {
            Some((_, false, at)) => Some(at),
            Some((_, true, at)) => Some(self.before.saturating_add(1).saturating_add(usize::from(stood_in)).saturating_add(at)),
            None => Some(self.before).filter(|&before| before > 0),
        }
    }

    /// Puts `paragraphs` in each image that held the same words, in the markup `body` before the picture shown and `behind` after it.
    pub(in crate::write) fn put(&self, body: &mut String, behind: &mut String, paragraphs: &str) {
        for (after, side) in [(false, body), (true, behind)] {
            // (The places of one side are in order, so that one pass over its markup puts all of them in.)
            let mut made = String::new();
            let mut from = 0;
            for &(_, at) in self.at.iter().filter(|(of, _)| *of == after) {
                if let Some(piece) = side.get(from..at) {
                    made.push_str(piece);
                    made.push_str(paragraphs);
                    from = at;
                }
            }
            if from > 0 {
                made.push_str(side.get(from..).unwrap_or_default());
                *side = made;
            }
        }
    }
}

impl KeptMarkup {
    /// Adds the markup `text` of a kept `draw:image` before the picture shown, or after it (`after`). One that `takes` the shape's words has them put into it by [`KeptWords::put`]. `first` is of the
    /// image that comes first for the words: what the picture shown held.
    pub(in crate::write) fn push_image(&mut self, after: bool, text: &str, takes: bool, first: Option<ShownWords>) {
        let side = if after { &mut self.behind } else { &mut self.body };
        let count = if after { &mut self.picture_words.after } else { &mut self.picture_words.before };
        if let Some(held) = first {
            self.picture_words.first = Some((held, after, *count));
        }
        *count = count.saturating_add(1);
        if !takes {
            side.push_str(text);
            return;
        }
        let at = if let Some(open) = text.strip_suffix("/>") {
            let name = open.trim_start_matches('<').split(|c: char| c.is_ascii_whitespace()).next().unwrap_or_default();
            side.push_str(open);
            side.push('>');
            let at = side.len();
            side.push_str("</");
            side.push_str(name);
            side.push('>');
            at
        } else {
            let at = side.len() + text.rfind("</").unwrap_or(text.len());
            side.push_str(text);
            at
        };
        self.picture_words.at.push((after, at));
    }
}
