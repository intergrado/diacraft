//! Which words of a shape stay on one line, and where a line of words stands across: the attributes of a graphic style that say it, the kinds of element that
//! read them, and the three cells of the text block they are read as. The reader writes the cells, the comparison of a save tells them from a person's, and the model writer finds what a
//! read of the markup it writes would give.

mod above;
mod above_both;
mod along;
mod area;
mod block;
mod down;
mod down_block;
mod fit;
mod height;
mod holder;
mod markup_words;
mod older_program;
mod one_line;
mod place;
mod said;
mod unstated_margin;

pub(crate) use above::{WordsAbove, is_centred};
pub(crate) use above_both::AboveInBoth;
pub(crate) use along::Along;
pub(crate) use area::Area;
pub(crate) use block::{BLOCK_CELLS, Formulas, WordBlock};
pub(crate) use down::Down;
pub(crate) use down_block::{DOWN_CELLS, along_said};
pub(crate) use fit::Fit;
pub(crate) use height::Height;
pub(crate) use holder::Holder;
pub(crate) use markup_words::MarkupWords;
pub(crate) use older_program::generator_said;
pub(crate) use one_line::{is_given, is_over_the_frame, is_width_of_the_words, keeps_on_one_line};
pub(crate) use place::Place;
pub(crate) use said::{WordsSaid, is_vertical};
pub(crate) use unstated_margin::unstated_margin;
