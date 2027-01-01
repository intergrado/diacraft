//! The font faces of a part: the names it declares for a family, and the declarations that a save adds to its `office:font-face-decls`.

use std::collections::HashMap;

use diacraft_doc::local_name;

use super::WORDS_FACE;
use crate::write::elements::frame::Editor;
use crate::write::markup::emit::Pfx;
use crate::write::{WriteError, markup, splice};

impl Editor<'_, '_> {
    /// The name of the `style:font-face` of this part for `family`: the one it declares, else one this save adds (a face is written through a declaration in
    /// the same file's `office:font-face-decls`, added when missing).
    pub(in crate::write) fn face_name(&mut self, family: &str) -> Result<String, WriteError> {
        if self.texts.by_family.is_none() {
            let mut map: HashMap<String, String> = HashMap::new();
            map.try_reserve(self.texts.faces.len())
                .map_err(|_| WriteError::Limit { what: "memory for the font faces of a part", max: self.texts.faces.len() as u64 })?;
            for face in &self.texts.faces {
                map.entry(face.family.clone()).or_insert_with(|| face.name.clone());
            }
            self.work.order_steps = self.work.order_steps.saturating_add(self.texts.faces.len() as u64);
            self.texts.by_family = Some(map);
        }
        if let Some(name) = self.texts.by_family.as_ref().and_then(|m| m.get(family)) {
            return Ok(name.clone());
        }
        self.add_face(family)
    }

    /// The names of the part's faces, and those this save adds, as a set: made once, the first time a name is wanted.
    fn index_face_names(&mut self) -> Result<(), WriteError> {
        if self.texts.face_names.is_none() {
            let mut names: std::collections::HashSet<String> = std::collections::HashSet::new();
            names
                .try_reserve(self.texts.faces.len())
                .map_err(|_| WriteError::Limit { what: "memory for the font faces of a part", max: self.texts.faces.len() as u64 })?;
            names.extend(self.texts.faces.iter().map(|f| f.name.clone()));
            self.work.order_steps = self.work.order_steps.saturating_add(self.texts.faces.len() as u64);
            self.texts.face_names = Some(names);
        }
        Ok(())
    }

    /// The name of a declared face for a name a held style gives a face, `local` being the attribute that gives it (`font-name`, `font-name-asian` or `font-name-complex`): **the name itself while
    /// the part declares a face of it**, and when it does not, the declared face of the family the cells put the paragraph's own text in for that script, which a declaration is added for when the
    /// part has none (a table that lost a declaration wrote the name of it, which no face answers to, and LibreOffice drew the text in its fallback face). A name no cell of
    /// the paragraph stands for is the file's own and is written as it was. The look is one step.
    pub(crate) fn declared_face_of(&mut self, local: &str, name: &str) -> Result<String, WriteError> {
        if self.texts.own_faces.is_empty() {
            return Ok(name.to_owned());
        }
        self.index_face_names()?;
        if self.texts.face_names.as_ref().is_some_and(|names| names.contains(name)) {
            return Ok(name.to_owned());
        }
        let Some(family) =
            self.texts.own_faces.iter().find(|(l, _)| *l == local).map(|(_, f)| f.trim().trim_matches(|c| c == '\'' || c == '"').trim().to_owned())
        else {
            return Ok(name.to_owned());
        };
        if family.is_empty() {
            return Ok(name.to_owned());
        }
        self.face_name(&family)
    }

    /// The family that the part or the document declares for the face `name`, or `None` when neither declares one.
    pub(in crate::write) fn declared_face_family(&self, name: &str) -> Option<String> {
        if let Some(face) = self.texts.faces.iter().find(|face| face.name == name) {
            return Some(face.family.clone());
        }
        let unquoted = |value: &str| value.trim().trim_matches(|c| c == '\'' || c == '"').to_owned();
        self.doc.fonts.iter().filter_map(|face| face.ext.get().map(|data| &data.odf)).find_map(|kept| {
            let named = kept.raw.iter().find(|(key, _)| local_name(key) == "name").map(|(_, value)| value)?;
            if named != name {
                return None;
            }
            kept.raw.iter().find(|(key, _)| local_name(key) == "font-family").map(|(_, value)| unquoted(value))
        })
    }

    /// Adds the declaration of a face of `family`, named by the family itself (and a number when a face of another family has the name).
    pub(super) fn add_face(&mut self, family: &str) -> Result<String, WriteError> {
        if family.is_empty() || splice::has_bad_char(family) || family.contains('\r') {
            return Err(WriteError::Unsupported(WORDS_FACE));
        }
        // The scope the declaration is written in: that of the element that holds the declarations, of the child the save makes it before, or of `office:automatic-styles`.
        let child = self.fonts_at.as_ref().filter(|child| !child.declares);
        let auto = self.book.as_ref().and_then(|b| b.auto.as_ref()).filter(|auto| !auto.made);
        let Some(scope) = self.fonts.as_ref().map(|f| f.scope).or_else(|| child.map(|c| c.scope)).or_else(|| auto.map(|a| a.scope)) else {
            return Err(WriteError::Unsupported("a part with no office:automatic-styles to put a new style in"));
        };
        // The name: the family, or the family and a number while a face of the part has the name. The names of the faces are indexed once (a look through all of
        // them for each number tried is quadratic in the faces), and each number tried is a step, charged before the next is made.
        self.index_face_names()?;
        let mut name = family.to_owned();
        let mut number = 1u64;
        while self.texts.face_names.as_ref().is_some_and(|names| names.contains(&name)) {
            if !self.work.step() {
                self.work.check_steps()?;
            }
            number = number.saturating_add(1);
            name = format!("{family} {number}");
        }
        if let Some(names) = self.texts.face_names.as_mut() {
            names.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the font faces of a part", max: 0 })?;
            names.insert(name.clone());
        }
        for _ in 0..2 {
            self.work.charge_attribute(self.limits)?;
        }
        let pfx = Pfx::of(&mut self.scopes, scope, self.work);
        // The family between single quotes, or between double ones (written as references: the attribute's own quotes are double) when it holds a single quote.
        let quoted = if family.contains('\'') {
            format!("&quot;{}&quot;", splice::escape_value(family, b'"'))
        } else {
            format!("'{}'", splice::escape_value(family, b'"'))
        };
        let (st, svg) = (&pfx.style, &pfx.svg);
        let made = format!("<{st}:font-face{} {st}:name=\"{}\" {svg}:font-family=\"{quoted}\"/>", pfx.declare, splice::escape_value(&name, b'"'));
        self.count_style(made.len())?;
        self.texts.new_faces.push_str(&made);
        self.texts.faces_added.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the font faces of a part", max: 0 })?;
        self.texts.faces_added.push((name.clone(), family.to_owned()));
        self.texts.faces.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the font faces of a part", max: 0 })?;
        self.texts.faces.push(markup::scan::FaceDef { name: name.clone(), family: family.to_owned() });
        if let Some(map) = self.texts.by_family.as_mut() {
            map.entry(family.to_owned()).or_insert_with(|| name.clone());
        }
        Ok(name)
    }

    /// Puts the declarations of the faces this save added into `office:font-face-decls`, after the last, or makes the element when the part has none: before the first of
    /// the root's children that R30 puts after it, and before what else the save makes at that place.
    pub(crate) fn finish_faces(&mut self) {
        if self.texts.new_faces.is_empty() {
            return;
        }
        let text = std::mem::take(&mut self.texts.new_faces);
        match self.fonts.clone() {
            Some(f) if f.empty => self.splicer.replace(f.open.1.saturating_sub(2), f.open.1, format!(">{text}</{}>", f.qname)),
            Some(f) => self.splicer.insert(f.close_start, text),
            None => {
                let named =
                    |beside: &str, local: &str| beside.split_once(':').map_or_else(|| local.to_owned(), |(prefix, _)| format!("{prefix}:{local}"));
                if let Some(child) = &self.fonts_at {
                    let qname = named(&child.qname, "font-face-decls");
                    self.splicer.insert_first(child.start, format!("<{qname}>{text}</{qname}>"));
                } else if let Some(auto) = self.book.as_ref().and_then(|b| b.auto.as_ref()) {
                    let qname = named(&auto.qname, "font-face-decls");
                    self.splicer.insert(auto.open.0, format!("<{qname}>{text}</{qname}>"));
                }
            }
        }
    }
}
