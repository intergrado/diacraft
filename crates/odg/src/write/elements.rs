//! A shape's element as the save writes it: the attributes it owns, its frame and transform, its outline, its layer, new shapes, groups and
//! pictures.

pub(crate) mod deletions;
pub(crate) mod drawn_frame;
pub(crate) mod face_words;
pub(super) mod frame;
pub(super) mod geometry;
pub(crate) mod groups;
pub(crate) mod hidden_text;
pub(super) mod layers;
pub(crate) mod own;
pub(super) mod picture;
pub(super) mod picture_box;
pub(crate) mod picture_words;
pub(crate) mod shapes;
pub(super) mod tables;
pub(super) mod transform;
pub(crate) mod words_padding;
