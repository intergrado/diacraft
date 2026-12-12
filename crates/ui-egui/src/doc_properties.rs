//! A draft of the document's properties. Only OK sends a command.

use egui::{Context, Id, Ui};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::theme::Tokens;

const SUMMARY: [(&str, &str); 8] = [
    ("title", "Title"),
    ("subject", "Subject"),
    ("author", "Author"),
    ("manager", "Manager"),
    ("company", "Company"),
    ("category", "Category"),
    ("keywords", "Keywords"),
    ("comments", "Comments"),
];
const KINDS: [(&str, &str); 4] = [("text", "Text"), ("number", "Number"), ("date", "Date"), ("yes_no", "Yes/No")];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Property {
    name: String,
    kind: String,
    value: String,
}

#[derive(Debug)]
struct Row {
    index: Option<u64>,
    before: Option<Property>,
    value: Property,
    editable: bool,
    removed: bool,
}

#[derive(Debug)]
pub struct DocProperties {
    revision: u64,
    fields: [String; SUMMARY.len()],
    before: [String; SUMMARY.len()],
    readonly: [bool; SUMMARY.len()],
    rows: Vec<Row>,
    custom_total: u64,
    error: Option<String>,
}

impl DocProperties {
    fn new(revision: u64, read: &Value) -> Self {
        let word = |entry: &Value, key: &str| entry.get(key).and_then(Value::as_str).unwrap_or_default().to_owned();
        let fields = SUMMARY.map(|(key, _)| word(read, key));
        let readonly = SUMMARY.map(|(key, _)| read["readonly"].as_array().is_some_and(|fields| fields.iter().any(|field| field == key)));
        let rows = read
            .get("custom")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .map(|value| {
                let property = Property { name: word(value, "name"), kind: word(value, "type"), value: word(value, "value") };
                Row {
                    index: value["index"].as_u64(),
                    before: Some(property.clone()),
                    value: property,
                    editable: value["editable"].as_bool().unwrap_or(false),
                    removed: false,
                }
            })
            .collect();
        Self { revision, before: fields.clone(), fields, readonly, rows, custom_total: read["custom_total"].as_u64().unwrap_or(0), error: None }
    }

    fn params(&self) -> Value {
        let mut params = Map::new();
        for ((key, _), (field, before)) in SUMMARY.iter().zip(self.fields.iter().zip(&self.before)) {
            if field != before {
                params.insert((*key).to_owned(), json!(field));
            }
        }
        let mut custom = Vec::new();
        for row in &self.rows {
            if !row.editable {
                continue;
            }
            if row.removed {
                if let Some(index) = row.index {
                    custom.push(json!({"index":index, "remove":true}));
                }
            } else if row.before.as_ref() != Some(&row.value) {
                let mut value = json!({"name":row.value.name,"type":row.value.kind,"value":row.value.value});
                if let Some(index) = row.index {
                    value["index"] = json!(index);
                }
                custom.push(value);
            }
        }
        if !custom.is_empty() {
            params.insert("custom".into(), Value::Array(custom));
        }
        Value::Object(params)
    }
}

impl DiacraftApp {
    pub(crate) fn open_doc_properties(&mut self) {
        match self.execute("document.properties", &json!({})) {
            Ok(value) => self.ui.doc_properties = Some(DocProperties::new(self.session().revision(), &value)),
            Err(error) => self.set_notice(&error.to_string()),
        }
    }

    pub(crate) fn doc_properties_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut draft) = self.ui.doc_properties.take() else { return };
        let mut cancel = false;
        let mut apply = false;
        let modal = egui::Modal::new(Id::unique("document_properties")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.heading("Document Properties");
            let width = ctx.content_rect().width().min(560.0) - 48.0;
            ui.set_width(width.max(200.0));
            egui::ScrollArea::vertical().max_height((ctx.content_rect().height() - 150.0).max(130.0)).show(ui, |ui| {
                for (((key, label), field), readonly) in SUMMARY.iter().zip(&mut draft.fields).zip(draft.readonly) {
                    let caption = ui.label(*label);
                    let response = if *key == "comments" {
                        ui.add(egui::TextEdit::multiline(field).desired_rows(2).char_limit(8192).interactive(!readonly))
                    } else {
                        ui.add(egui::TextEdit::singleline(field).char_limit(8192).interactive(!readonly))
                    }
                    .labelled_by(caption.id);
                    self.note(format!("doc-properties.{key}"), response.rect, !readonly);
                }
                ui.separator();
                ui.label("Custom properties");
                for (index, row) in draft.rows.iter_mut().enumerate() {
                    if row.removed {
                        continue;
                    }
                    ui.push_id(index, |ui| custom_row(ui, row));
                }
                if draft.rows.len() < 256 && draft.custom_total <= 256 && ui.button("Add property").clicked() {
                    draft.rows.push(Row {
                        index: None,
                        before: None,
                        value: Property { kind: "text".to_owned(), ..Property::default() },
                        editable: true,
                        removed: false,
                    });
                }
            });
            if let Some(error) = &draft.error {
                ui.label(error);
            }
            ui.horizontal(|ui| {
                let ok = ui.button("OK");
                self.note("doc-properties.ok", ok.rect, true);
                apply = ok.clicked();
                let button = ui.button("Cancel");
                self.note("doc-properties.cancel", button.rect, true);
                cancel = button.clicked();
            });
        });
        if cancel || modal.should_close() {
            return;
        }
        if apply {
            if self.session().revision() != draft.revision {
                draft.error = Some("The drawing changed while this dialog was open. Reopen Properties to see the current values.".to_owned());
            } else {
                match self.execute("document.set_properties", &draft.params()) {
                    Ok(_) => return,
                    Err(error) => draft.error = Some(error.to_string()),
                }
            }
        }
        self.ui.doc_properties = Some(draft);
    }
}

fn custom_row(ui: &mut Ui, row: &mut Row) {
    ui.add_enabled_ui(row.editable, |ui| {
        ui.horizontal(|ui| {
            let caption = ui.label("Name");
            ui.add(egui::TextEdit::singleline(&mut row.value.name).desired_width(140.0).char_limit(255)).labelled_by(caption.id);
            ui.label("Type");
            let label = KINDS.iter().find(|(key, _)| *key == row.value.kind).map_or("Unsupported", |(_, label)| *label);
            egui::ComboBox::from_id_salt("type").selected_text(label).show_ui(ui, |ui| {
                for (key, label) in KINDS {
                    ui.selectable_value(&mut row.value.kind, key.to_owned(), label);
                }
            });
        });
        ui.horizontal(|ui| {
            let caption = ui.label("Value");
            ui.add(egui::TextEdit::singleline(&mut row.value.value).desired_width(200.0).char_limit(8192)).labelled_by(caption.id);
            row.removed |= ui.button("Remove").clicked();
        });
    });
}
