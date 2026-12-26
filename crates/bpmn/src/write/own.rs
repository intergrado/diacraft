//! What is DiaCraft's own in an element of the model: its Shape Data and that of its page.

use super::model::Row;
use super::part::Place;
use super::says::Says;
use super::writer::Writer;

impl Writer<'_> {
    /// Writes the extension of the element `at`: DiaCraft's own elements, and then the kept ones. An element with neither has none.
    pub(super) fn extension(&mut self, at: Place, says: Says<'_>) {
        let kept = self.kept_content(at);
        if says.rows.is_empty() && says.page_rows.is_empty() && kept.is_empty() {
            return;
        }
        self.out.begin("bpmn:extensionElements");
        self.rows("diacraft:shapeData", says.rows);
        self.rows("diacraft:pageData", says.page_rows);
        self.kept(kept);
        self.out.end();
    }

    fn rows(&mut self, name: &'static str, rows: &[Row]) {
        if rows.is_empty() {
            return;
        }
        self.out.begin(name);
        for row in rows {
            self.row(row);
        }
        self.out.end();
    }

    fn row(&mut self, row: &Row) {
        self.out.begin("diacraft:row");
        self.out.attribute("name", &row.name);
        for (name, said) in [
            ("label", &row.label),
            ("type", &row.kind),
            ("value", &row.value),
            ("unit", &row.unit),
            ("format", &row.format),
            ("prompt", &row.prompt),
            ("sort", &row.sort),
        ] {
            self.said(name, said.as_deref());
        }
        self.said("hidden", row.is_hidden.map(word));
        self.said("ask", row.asks.map(word));
        self.said("calendar", row.calendar.as_deref());
        self.said("language", row.language.as_deref());
        self.out.end();
    }

    /// Adds an attribute of a row that says something. An empty text says that it is empty.
    fn said(&mut self, name: &'static str, said: Option<&str>) {
        if let Some(said) = said {
            self.out.attribute(name, said);
        }
    }
}

fn word(is_so: bool) -> &'static str {
    if is_so { "true" } else { "false" }
}
