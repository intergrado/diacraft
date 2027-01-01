//! The reader's store of pictures.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::Media;

use super::LivePictures;

/// A part as a picture.
enum Image {
    /// The part gave no picture: it is not there, or past a budget.
    None,
    Loaded(Arc<Media>),
    /// Loaded once, and let go of with the master that showed it ([`MediaCache::let_go`]).
    LetGo,
    /// Loaded a second time after it was let go of: held until the read ends, so that no picture is inflated more than twice however many masters show it.
    Again(Arc<Media>),
}

/// The picture an unsupported target falls back to.
enum Fallback {
    None,
    Loaded(Arc<Media>),
    /// Let go of; the name of the part it is.
    LetGo(Arc<str>),
}

/// What the store knows of the picture a target falls back to.
pub(crate) enum KnownFallback {
    Is(Option<Arc<Media>>),
    /// The picture is the part of this name, which was let go of.
    Part(Arc<str>),
}

/// The pictures copied into the model, by the part they came from.
#[derive(Default)]
pub(crate) struct MediaCache {
    /// A part as a picture, by folded name: loaded once however many shapes show it.
    images: HashMap<String, Image>,
    /// The picture an unsupported target (an embedded object) falls back to, by the folded name of the target.
    fallbacks: HashMap<String, Fallback>,
    /// The names of the entries of the two tables that [`MediaCache::let_go`] is to let go of: those made since it was last asked.
    since: (Vec<String>, Vec<String>),
    /// Bytes of pictures copied so far, each part's once.
    pub bytes: u64,
    /// The pictures of the file that something holds, where its masters are read one at a time; a whole read holds all of its own.
    pub live: Option<LivePictures>,
}

impl MediaCache {
    /// What the part `folded` is as a picture, if that is known: a part that was let go of is to be loaded again.
    pub(crate) fn image(&self, folded: &str) -> Option<Option<Arc<Media>>> {
        match self.images.get(folded)? {
            Image::None => Some(None),
            Image::Loaded(media) | Image::Again(media) => Some(Some(Arc::clone(media))),
            Image::LetGo => None,
        }
    }

    /// The picture of `key`, if an earlier read of this file made it and somebody holds it still.
    pub(crate) fn held(&self, key: &str) -> Option<Arc<Media>> {
        self.live.as_ref()?.get(key)
    }

    /// The one picture of `key` for every read of this file: `media`, or an equal one that somebody holds.
    pub(crate) fn one_of(&self, key: impl FnOnce() -> String, media: Arc<Media>) -> Arc<Media> {
        match &self.live {
            Some(live) => live.put(key(), media),
            None => media,
        }
    }

    /// The original that the relationship `path` of DiaCraft's part leads to and the PNG part `png` stands for, if an earlier read of this file made it and somebody holds it still.
    pub(crate) fn held_original(&self, path: &str, png: &str) -> Option<Arc<Media>> {
        self.live.as_ref()?.get(&original_key(path, png))
    }

    /// The one such original for every read of this file: `media`, or an equal one that somebody holds.
    pub(crate) fn one_original(&self, path: &str, png: &str, media: Arc<Media>) -> Arc<Media> {
        self.one_of(|| original_key(path, png), media)
    }

    /// Whether the part `folded` was loaded before and let go of: its bytes are counted already.
    pub(crate) fn was_let_go(&self, folded: &str) -> bool {
        matches!(self.images.get(folded), Some(Image::LetGo))
    }

    pub(crate) fn put_image(&mut self, folded: String, media: Option<Arc<Media>>) {
        let again = self.was_let_go(&folded);
        let image = match media {
            Some(media) if again => Image::Again(media),
            Some(media) => {
                self.since.0.push(folded.clone());
                Image::Loaded(media)
            }
            // A part that was a picture is one still, though there was no room for it a second time.
            None if again => return,
            None => Image::None,
        };
        self.images.insert(folded, image);
    }

    pub(crate) fn fallback(&self, folded: &str) -> Option<KnownFallback> {
        Some(match self.fallbacks.get(folded)? {
            Fallback::None => KnownFallback::Is(None),
            Fallback::Loaded(media) => KnownFallback::Is(Some(Arc::clone(media))),
            Fallback::LetGo(part) => KnownFallback::Part(Arc::clone(part)),
        })
    }

    pub(crate) fn put_fallback(&mut self, folded: String, media: Option<Arc<Media>>) {
        let fallback = match media {
            Some(media) => {
                self.since.1.push(folded.clone());
                Fallback::Loaded(media)
            }
            None => Fallback::None,
        };
        self.fallbacks.insert(folded, fallback);
    }

    /// Lets go of the pictures loaded since this was last called, but for those that were loaded a second time.
    pub(crate) fn let_go(&mut self) {
        let (images, fallbacks) = std::mem::take(&mut self.since);
        for name in images {
            self.images.insert(name, Image::LetGo);
        }
        for name in fallbacks {
            if let Some(fallback) = self.fallbacks.get_mut(&name)
                && let Fallback::Loaded(media) = fallback
            {
                *fallback = Fallback::LetGo(Arc::clone(&media.part));
            }
        }
    }

    /// The folded names of the parts that were loaded as pictures.
    pub(crate) fn loaded(&self) -> impl Iterator<Item = &str> {
        self.images.iter().filter(|(_, image)| !matches!(image, Image::None)).map(|(name, _)| name.as_str())
    }

    /// How many entries the table of pictures has, for pricing a walk of it.
    pub(crate) fn entries(&self) -> usize {
        self.images.len()
    }
}

/// What an original is known by among the pictures of a file. The name of a part starts with `/`, so this is no part's.
fn original_key(path: &str, png: &str) -> String {
    format!("original {path} of {}", diacraft_opc::name::fold(png))
}
