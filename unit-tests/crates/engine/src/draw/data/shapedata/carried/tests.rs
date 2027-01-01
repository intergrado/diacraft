use super::*;

const PAGE: SheetRef = SheetRef::Page(1);

fn named(name: &str) -> Carried<'_> {
    Carried { name, ..Carried::default() }
}

/// The value and the unit of each field that `fields` make on a page without any.
fn values(fields: &[Carried<'_>]) -> Vec<(String, String, String)> {
    let cells = cells_of(&Document::new_blank(), &PAGE, fields.iter().copied()).unwrap();
    let values = cells.into_iter().filter(|(addr, _)| addr.cell.as_str() == "Value");
    let told = values.map(|(addr, cell)| {
        let Some(diacraft_doc::RowKey::Name(row)) = addr.row else { panic!("a row without a name") };
        let value = cell.value.map(|value| value.text().to_owned()).unwrap_or_default();
        (row.to_string(), value, cell.unit.as_deref().unwrap_or_default().to_owned())
    });
    told.collect()
}

/// What the field of the type `kind` makes of `value` in `unit`, `None` when it is passed over.
fn made(kind: &str, value: &str, unit: &str) -> Option<(String, String)> {
    let carried =
        Carried { kind: Some(kind), value: Some(value), unit: Some(unit).filter(|unit| !unit.is_empty()), format: Some("A;B"), ..named("X") };
    values(&[carried]).pop().map(|(_, value, unit)| (value, unit))
}

#[test]
fn a_value_is_read_in_the_unit_it_is_carried_in() {
    for (kind, value, unit, expected) in [
        ("number", "12.5", "", Some(("12.5", ""))),
        ("number", "25.4", "MM", Some(("1", "MM"))),
        ("number", "3", "in", Some(("3", "IN"))),
        ("number", "3", "stone", None),
        ("number", "many", "", None),
        ("duration", "1.5", "EH", Some(("1.5", "EH"))),
        ("duration", "0.3333333333333333", "h", Some(("0.3333333333333333", "EH"))),
        ("duration", "14", "week", Some(("14", "EW"))),
        ("duration", "14", "", Some(("14", "ED"))),
        ("duration", "14", "MM", Some(("14", "ED"))),
        ("duration", "36 h", "", None),
        ("currency", "12.5", "EUR", Some(("12.5000EUR", "CY"))),
        ("currency", "12.5", "XYZW", None),
        ("boolean", "true", "", Some(("1", "BOOL"))),
        ("boolean", "perhaps", "", None),
        ("date", "2026-03-04T00:00:00", "", Some(("2026-03-04T00:00:00", "DATE"))),
        ("date", "2026-02-30T00:00:00", "", None),
        ("string", "12 MM", "MM", Some(("12 MM", "STR"))),
        ("fixed_list", "A", "", Some(("A", "STR"))),
        ("fixed_list", "C", "", None),
        ("colour", "red", "", None),
    ] {
        let expected = expected.map(|(value, unit)| (value.to_owned(), unit.to_owned()));
        assert_eq!(made(kind, value, unit), expected, "{kind}: {value} {unit}");
    }
}

/// A value that is not there and one that is empty are the same for a field that is new.
#[test]
fn a_field_without_a_value_is_empty() {
    for value in [None, Some("")] {
        for (kind, held, unit) in [("number", "", ""), ("duration", "", ""), ("date", "0", ""), ("string", "", "STR")] {
            let found = values(&[Carried { kind: Some(kind), value, unit: Some("EH"), ..named("X") }]);
            assert_eq!(found, [("X".to_owned(), held.to_owned(), unit.to_owned())], "{kind} {value:?}");
        }
    }
}

/// The name of a field that is passed over stays free, and the first of two that are not has it.
#[test]
fn each_field_is_judged_by_itself() {
    let text = |name, value| Carried { value: Some(value), ..named(name) };
    let bad = Carried { calendar: Some("many"), ..text("A", "1") };
    let worse = Carried { lang_id: Some("not a tag"), ..text("A", "2") };
    let fields = [bad, worse, text("A", "3"), text("a", "4"), text("A", "5"), text("User.x", "6"), text("", "7"), text("B", "8")];
    let found: Vec<_> = values(&fields).into_iter().map(|(name, value, _)| (name, value)).collect();
    assert_eq!(found, [("A".to_owned(), "3".to_owned()), ("B".to_owned(), "8".to_owned())]);
}

#[test]
fn a_sheet_has_five_hundred_and_twelve_fields_at_the_most() {
    let names: Vec<String> = (0..600).map(|at| format!("R{at}")).collect();
    let fields: Vec<_> = names.iter().map(|name| named(name)).collect();
    let found = values(&fields);
    assert_eq!((found.len(), found.last().unwrap().0.as_str()), (512, "R511"));
}
