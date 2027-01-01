//! The parts of a text that stand in an element of their own: a node an OpenDocument drawing had inside the text, and words another program hid.

use diacraft_container::xml::El;
use diacraft_doc::RawNode;

use super::Encoder;
use crate::model::CodecError;
use crate::model::vocab::el;

impl Encoder<'_> {
    /// `odf-raw`: a node an OpenDocument drawing had inside the text.
    pub(super) fn odf_raw_part(&mut self, text: &mut El, node: &RawNode) -> Result<(), CodecError> {
        let mut wrapper = self.elem(el::ODF_RAW);
        let kept = self.kept_node(node)?;
        self.add(&mut wrapper, kept)?;
        self.add(text, wrapper)
    }

    /// `hidden`: words another program hid. Never a bare text node, which would read back as shown characters.
    pub(super) fn hidden_part(&mut self, text: &mut El, words: &str) -> Result<(), CodecError> {
        let made = self.text_element(el::HIDDEN, words)?;
        self.add(text, made)
    }
}
