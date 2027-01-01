//! What a document holds beside its sheet, its styles, its masters and its pages: its words, its themes, colours, fonts and properties, its other parts, and what it keeps of the file it came from.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, Passthrough, Placed, RawNode};

use super::Figures;

impl Figures {
    /// All that a document holds beside its sheet, its styles, its masters and its pages.
    pub(super) fn document_rest(&mut self, doc: &Document, pictures: &mut HashSet<usize>) {
        self.document_words(doc);
        self.document_tables(doc, pictures);
        self.document_parts(doc, pictures);
        self.document_vsdx(doc);
        self.document_kept(doc);
        self.document_records(doc, pictures);
    }

    fn document_words(&mut self, doc: &Document) {
        self.text(&doc.title);
        let p = &*doc.props;
        for t in [
            &p.subject,
            &p.creator,
            &p.last_modified_by,
            &p.keywords,
            &p.description,
            &p.category,
            &p.company,
            &p.manager,
            &p.hyperlink_base,
            &p.app_version,
            &p.created,
            &p.modified,
            &p.last_printed,
            &p.language,
        ] {
            self.opt(t.as_ref());
        }
    }

    fn document_tables(&mut self, doc: &Document, pictures: &mut HashSet<usize>) {
        for theme in doc.themes.iter() {
            self.node();
            self.text(&theme.part);
            self.media_bytes = self.media_bytes.saturating_add(theme.bytes.len() as u64);
        }
        for colour in doc.colors.iter() {
            self.node();
            self.text(&colour.rgb);
        }
        for face in doc.fonts.iter() {
            self.node();
            self.text(&face.name_u);
            self.raw(&face.raw);
            self.kept_slot(&face.ext);
        }
        for prop in &doc.props.custom {
            self.node();
            self.text(&prop.name);
            self.text(&prop.value_type);
            self.text(&prop.value);
            self.raw(&prop.raw);
        }
        self.slot(&doc.ext, |f, odf| f.odf_doc(odf, pictures));
    }

    fn document_parts(&mut self, doc: &Document, pictures: &mut HashSet<usize>) {
        for part in doc.parts.iter() {
            self.node();
            self.text(&part.name);
            self.text(&part.media_type);
            self.raw(&part.manifest);
            for rel in part.rels.iter() {
                self.node();
                for t in [&rel.source, &rel.id, &rel.kind, &rel.target] {
                    self.text(t);
                }
            }
            if pictures.insert(Arc::as_ptr(&part.bytes).cast::<u8>() as usize) {
                self.media_bytes = self.media_bytes.saturating_add(part.bytes.len() as u64);
            }
        }
    }

    fn document_vsdx(&mut self, doc: &Document) {
        if let Some(held) = &doc.vsdx {
            for rel in &held.rels {
                self.node();
                for t in [&rel.source, &rel.id, &rel.kind, &rel.target] {
                    self.text(t);
                }
            }
            for row in &held.content_types {
                self.node();
                match row {
                    diacraft_doc::ContentTypeRow::Default { extension, content_type } => {
                        self.text(extension);
                        self.text(content_type);
                    }
                    diacraft_doc::ContentTypeRow::Override { part, content_type } => {
                        self.text(part);
                        self.text(content_type);
                    }
                }
            }
            for (name, kept) in &held.props_rest {
                self.node();
                self.text(name);
                self.kept(kept);
            }
            if let Some(windows) = &held.windows {
                self.element(windows);
            }
        }
    }

    fn document_kept(&mut self, doc: &Document) {
        self.passthrough(&doc.passthrough);
        if let Some(kept) = &doc.diacraft {
            self.passthrough(&Passthrough::from_nodes(vec![Placed { after: 0, node: RawNode::Element((**kept).clone()) }]));
        }
    }
}
