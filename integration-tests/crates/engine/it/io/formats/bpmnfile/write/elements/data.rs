//! The data objects and the data stores of a drawing in the file, with the categories of an element.

use std::collections::HashSet;

use super::*;

/// The id of the data element whose shape on the first page is `shape`.
fn data_id(shape: u32) -> String {
    format!("data_1_{shape}")
}

/// The name of the state of `el`, when it has one.
fn state(el: &El) -> Option<String> {
    el.child("dataState").map(name)
}

#[test]
fn v9_data_goes_into_a_task_and_comes_out_of_it() {
    let mut d = Drawing::new();
    let order = d.drop(1, "data-object", "Order\n[paid]");
    d.set(1, order, "BpmnCollection", true);
    let store = d.drop(1, "data-store", "CRM");
    let [task, next] = ["T", "U"].map(|name| d.drop(1, "task", name));
    let [input, output] = [[order, task], [task, store]].map(|ends_at| d.flow(1, "data-association", "", ends_at));
    let plain = d.flow(1, "association", "", [order, next]);
    let out = d.export();

    let reference = out.with_id(&data_id(order));
    assert_eq!((reference.local(), name(reference), state(reference)), ("dataObjectReference", "Order".to_owned(), Some("paid".to_owned())));
    let object = out.with_id(reference.attr("dataObjectRef").unwrap());
    assert_eq!((object.local(), object.attr("isCollection")), ("dataObject", Some("true")));
    let kept = out.with_id(&data_id(store));
    assert_eq!((kept.local(), name(kept)), ("dataStoreReference", "CRM".to_owned()));
    let root = out.with_id(kept.attr("dataStoreRef").unwrap());
    assert_eq!((root.local(), name(root), out.holder(root.attr("id").unwrap()).local()), ("dataStore", "CRM".to_owned(), "definitions"));

    let [input, output] = [input, output].map(|flow| format!("flow_1_{flow}"));
    let ports = [&input, &output].map(|flow| format!("{flow}_port"));
    let [comes_in, comes_out] = [&input, &output].map(|flow| out.with_id(flow));
    assert_eq!((comes_in.local(), ends(comes_in)), ("dataInputAssociation", [data_id(order), ports[0].clone()]));
    assert_eq!((comes_out.local(), ends(comes_out)), ("dataOutputAssociation", [ports[1].clone(), data_id(store)]));
    let held = out.node("T").child("ioSpecification").unwrap();
    assert_eq!(held.elements().map(El::local).collect::<Vec<_>>(), ["dataInput", "dataOutput", "inputSet", "outputSet"]);
    assert_eq!(["dataInput", "dataOutput"].map(|port| held.child(port).unwrap().attr("id").unwrap()), ports.each_ref().map(String::as_str));
    let named = [("inputSet", "dataInputRefs"), ("outputSet", "dataOutputRefs")];
    assert_eq!(named.map(|(set, name)| held.child(set).unwrap().child(name).unwrap().text()), ports);

    let plain = out.with_id(&format!("flow_1_{plain}"));
    assert_eq!((plain.local(), ends(plain)), ("association", [data_id(order), format!("activity_1_{next}")]));
    assert_eq!(plain.attr("associationDirection"), Some("None"));
    let step = format!("activity_1_{task}_di");
    assert_eq!((out.edge(&input).attr("sourceElement"), out.edge(&input).attr("targetElement")), (None, Some(step.as_str())));
    assert_eq!((out.edge(&output).attr("sourceElement"), out.edge(&output).attr("targetElement")), (Some(step.as_str()), None));
    assert_eq!((&out.answer["elements"], &out.answer["flows"]), (&json!(4), &json!(3)));
    assert_eq!(out.classes(), [""; 0]);
}

/// The state is a last line in brackets, else the row says it.
#[test]
fn e10_a_state_is_a_line_of_its_own() {
    for (text, row, wanted) in [
        ("[paid]", "", ("", Some("paid"))),
        ("Order [paid]", "", ("Order [paid]", None)),
        ("Order\n[paid]", "sent", ("Order", Some("paid"))),
        ("Order", "sent", ("Order", Some("sent"))),
    ] {
        let mut d = Drawing::new();
        let data = d.drop(1, "data-object", text);
        if !row.is_empty() {
            d.set(1, data, "BpmnState", row);
        }
        let out = d.export();
        let el = out.with_id(&data_id(data));
        assert_eq!((name(el).as_str(), state(el).as_deref()), wanted, "{text:?} {row:?}");
    }
}

/// The data that a process gets and gives is said by the process itself, and an association brings it to a step.
#[test]
fn e5_an_input_of_a_process_is_the_source_of_an_association() {
    let mut d = Drawing::new();
    let (gets, gives) = (d.drop(1, "data-object", "Order\n[new]"), d.drop(1, "data-object", "Bill"));
    d.set(1, gets, "BpmnDataRole", "Input");
    d.set(1, gives, "BpmnDataRole", "Output");
    d.set(1, gives, "BpmnCollection", true);
    let task = d.drop(1, "task", "T");
    let flow = d.flow(1, "data-association", "", [gets, task]);
    let out = d.export();
    let held = out.all("process")[0].child("ioSpecification").unwrap();
    let ports: Vec<_> = ["dataInput", "dataOutput"].map(|port| held.child(port).unwrap()).into_iter().collect();
    assert_eq!(ports.iter().map(|port| port.attr("id").unwrap()).collect::<Vec<_>>(), [data_id(gets), data_id(gives)]);
    assert_eq!(
        ports.iter().map(|port| (name(port), state(port), port.attr("isCollection"))).collect::<Vec<_>>(),
        [("Order".to_owned(), Some("new".to_owned()), None), ("Bill".to_owned(), None, Some("true"))]
    );
    assert_eq!(ends(out.with_id(&format!("flow_1_{flow}")))[0], data_id(gets));
    assert!(out.all("dataObject").is_empty());
    assert_eq!(out.classes(), [""; 0]);
}

/// BPMN draws no input of a sub-process, so that one there is a data object.
#[test]
fn an_input_in_a_sub_process_is_a_data_object() {
    let mut d = Drawing::new();
    let wide = d.drop(1, "expanded-sub-process", "X");
    let data = d.put(1, wide, "data-object", "Order");
    d.set(1, data, "BpmnDataRole", "Input");
    let out = d.export();
    assert_eq!(out.with_id(&data_id(data)).local(), "dataObjectReference");
    assert_eq!(name(out.holder(&data_id(data))), "X");
    out.assert_noted("bpmn_write_kind_changed", 1, &["Order: data input, saved as a data object"]);
}

/// Shapes that keep one word stand for one object of their process, and for one store of the file.
#[test]
fn shapes_that_keep_the_same_object_share_it() {
    let mut d = Drawing::new();
    let objects = ["Order\n[new]", "Order\n[paid]", "Order"].map(|text| d.drop(1, "data-object", text));
    let second = d.page("Second");
    d.drop(second, "task", "T");
    let stores = [d.drop(1, "data-store", "CRM"), d.drop(second, "data-store", "CRM")];
    for (page, id) in [(1, objects[0]), (1, objects[1]), (1, stores[0]), (second, stores[1])] {
        d.keep(&json!({"page": page, "id": id}), "bpmn_object_id", "one");
    }
    let out = d.export();
    let named =
        |local: &str, attribute: &str| -> Vec<String> { out.all(local).into_iter().map(|el| el.attr(attribute).unwrap().to_owned()).collect() };
    let objects = named("dataObjectReference", "dataObjectRef");
    assert!(objects[0] == objects[1] && objects[1] != objects[2], "{objects:?}");
    assert_eq!(out.all("dataObject").len(), 2);
    let stores = named("dataStoreReference", "dataStoreRef");
    assert!(stores.len() == 2 && stores[0] == stores[1], "{stores:?}");
    assert_eq!(out.all("dataStore").len(), 1);
}

/// A drawing with two references that keep the object `Order_1`, and the two.
fn sharing() -> (Drawing, [u32; 2]) {
    let mut d = Drawing::new();
    let both = ["Order\n[new]", "Order\n[paid]"].map(|text| d.drop(1, "data-object", text));
    for id in both {
        d.keep(&json!({"page": 1, "id": id}), "bpmn_object_id", "Order_1");
    }
    (d, both)
}

/// The objects of `out`, and the object that each reference names.
fn objects(out: &Out) -> [Vec<String>; 2] {
    [("dataObject", "id"), ("dataObjectReference", "dataObjectRef")]
        .map(|(local, attribute)| out.all(local).into_iter().map(|el| el.attr(attribute).unwrap().to_owned()).collect())
}

/// An object keeps its id for as long as one reference to it is there, whichever it is.
#[test]
fn an_object_keeps_its_id_when_one_of_two_references_to_it_is_deleted() {
    let (mut d, _) = sharing();
    assert_eq!(objects(&d.export()), [vec!["Order_1"], vec!["Order_1"; 2]]);
    for gone in [0, 1] {
        let (mut d, both) = sharing();
        run(&mut d.s, "shape.delete", json!({"page": 1, "ids": [both[gone]]}));
        let out = d.export();
        assert_eq!(objects(&out), [["Order_1"], ["Order_1"]], "without {gone}");
        assert_eq!(objects(&out.opened().export()), [["Order_1"], ["Order_1"]], "without {gone}");
    }
}

/// A copy in the same drawing keeps the word that says which object it is, so that it stands for the same one, which the file has once.
#[test]
fn a_pasted_copy_of_a_reference_in_the_same_drawing_shares_its_object() {
    let (mut d, [first, _]) = sharing();
    run(&mut d.s, "edit.copy", json!({"page": 1, "ids": [first]}));
    run(&mut d.s, "edit.paste", json!({"page": 1}));
    let out = d.export();
    assert_eq!(objects(&out), [vec!["Order_1"], vec!["Order_1"; 3]]);
    let references: HashSet<_> = out.all("dataObjectReference").into_iter().map(|el| el.attr("id").unwrap()).collect();
    assert_eq!(references.len(), 3, "each has an id of its own");
}

/// Data outside the pools is in the process of the first step, not of the first line, that a drawn association joins it to, else in that of the page.
#[test]
fn data_outside_the_pools_goes_to_the_first_step_it_is_joined_to() {
    let mut d = Drawing::new();
    let (shop, desk) = d.pool(1, "Shop", 16.0);
    let (_, till) = d.pool(1, "Bank", 6.0);
    let (sells, pays) = (d.put(1, desk, "task", "Sell"), d.put(1, till, "task", "Pay"));
    let [joined, alone, unseen, inside] = ["Bill", "Alone", "Unseen", "Inside"].map(|text| d.drop(1, "data-object", text));
    run(&mut d.s, "container.add_member", json!({"page": 1, "ids": [inside], "container": desk}));
    let hidden = d.flow(1, "association", "", [unseen, sells]);
    d.flow(1, "association", "", [joined, pays]);
    d.flow(1, "association", "", [joined, sells]);
    d.flow(1, "association", "", [inside, pays]);
    d.hide(1, &[hidden]);
    let out = d.export();
    let held_by = |data: u32| out.holder(&data_id(data)).attr("id").unwrap().to_owned();
    let of_shop = format!("process_1_{shop}");
    assert_eq!([joined, alone, unseen, inside].map(held_by), [of_shop.clone(), "process_1".to_owned(), "process_1".to_owned(), of_shop]);
    assert_eq!(outline(out.with_id("process_1")), "process Page-1", "the process of the page is there for its data");
}

/// What stands between the semicolons of the row is a category each, once in the file. An event, a flow and a data object name theirs, and an input of a process has none.
#[test]
fn an_element_names_the_categories_of_its_row() {
    let mut d = Drawing::new();
    let [t, u] = ["T", "U"].map(|name| d.drop(1, "task", name));
    let flow = d.flow(1, "sequence-flow", "go", [t, u]);
    let (data, store) = (d.drop(1, "data-object", "D"), d.drop(1, "data-store", "S"));
    let input = d.drop(1, "data-object", "I");
    d.set(1, input, "BpmnDataRole", "Input");
    for (id, said) in [(t, " Slow ; Paper;;Slow; "), (flow, "Paper"), (data, "Paper;Slow"), (store, "Cold"), (input, "Paper")] {
        d.say(1, id, "BpmnCategories", said);
    }
    let out = d.export();
    let names = |el: &El| -> Vec<String> {
        el.children_named("categoryValueRef").map(|said| out.with_id(said.text().trim()).attr("value").unwrap().to_owned()).collect()
    };
    assert_eq!(names(out.node("T")), ["Slow", "Paper"]);
    assert_eq!(names(out.with_id(&format!("flow_1_{flow}"))), ["Paper"]);
    assert_eq!([data, store].map(|data| names(out.with_id(&data_id(data)))), [vec!["Paper", "Slow"], vec!["Cold"]]);
    assert!(names(out.node("U")).is_empty() && names(out.with_id(&data_id(input))).is_empty());
    assert_eq!((out.all("category").len(), out.all("categoryValue").len()), (1, 3));
}
